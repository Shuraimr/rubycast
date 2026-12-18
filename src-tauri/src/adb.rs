//! The single adb binary we use, and small helpers around it.
//! Kullandığımız tek adb ikilisi ve onun etrafındaki küçük yardımcılar.
//!
//! Why only ONE adb path: the adb client and the adb server must be the same version. If two different adb binaries
//! talk to the server (say /usr/bin/adb and another copy that scrcpy finds on its own PATH), the other one kills and
//! restarts the server, and every wireless connection drops. So we resolve one path (setting first, then PATH) and
//! hand exactly that path to scrcpy through the `ADB` environment variable (see yansitma.rs).
//! Neden TEK adb yolu: adb istemcisi ile adb sunucusu aynı sürüm olmalı. Sunucuyla iki farklı adb konuşursa (ör.
//! /usr/bin/adb ve scrcpy'nin kendi PATH'inde bulduğu başka bir kopya), öteki sunucuyu öldürüp yeniden başlatır ve
//! bütün kablosuz bağlantılar düşer. Bu yüzden tek bir yol çözeriz (önce ayar, sonra PATH) ve scrcpy'ye tam olarak o yolu
//! `ADB` ortam değişkeniyle veririz (bkz. yansitma.rs).
//!
//! Why there is NO `kill-server`, `reconnect`, `usb` or `tcpip` anywhere in this app: this computer may get its internet
//! through the phone's USB tethering. Killing or resetting the adb server, or switching the phone's USB mode, can cut
//! that link in the middle of the user's work. We only ever ask (devices, pair, connect, shell, push, exec-out).
//! Neden bu uygulamada HİÇBİR yerde `kill-server`, `reconnect`, `usb` ya da `tcpip` yok: bu bilgisayarın interneti
//! telefonun USB paylaşımından geliyor olabilir. adb sunucusunu öldürmek ya da sıfırlamak, telefonun USB kipini
//! değiştirmek, kullanıcının işinin ortasında bu bağlantıyı koparabilir. Biz yalnızca sorarız (devices, pair, connect,
//! shell, push, exec-out).
//!
//! Every call is an argument array (no shell, no string gluing) and has a timeout, so a hung phone never hangs the UI.
//! Her çağrı bir argüman dizisidir (kabuk yok, metin birleştirme yok) ve zaman aşımı vardır; donan bir telefon arayüzü
//! dondurmaz.

use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::process::{Output, Stdio};
use std::time::Duration;

use serde::Serialize;
use tokio::process::Command;

use crate::Hata;

/// Default timeout for an adb call. / Bir adb çağrısı için varsayılan zaman aşımı.
pub const VARSAYILAN_SURE: Duration = Duration::from_secs(10);
/// `adb pair` does a TLS handshake + key exchange over Wi-Fi, which can be slow. / `adb pair` Wi-Fi üzerinden TLS el
/// sıkışması + anahtar değişimi yapar, yavaş olabilir.
pub const ESLESTIRME_SURESI: Duration = Duration::from_secs(20);
/// `adb push` of a video over Wi-Fi easily takes minutes; 10 s would cut every real file. Still bounded.
/// Bir videonun Wi-Fi üzerinden `adb push`u kolayca dakikalar sürer; 10 sn her gerçek dosyayı keserdi. Yine de sınırlı.
const GONDERME_SURESI: Duration = Duration::from_secs(600);
/// `--version` of a tool. / Bir aracın `--version` çıktısı.
const SURUM_SURESI: Duration = Duration::from_secs(5);

/// Finds a tool: the configured path if there is one, otherwise `ad` on PATH. A configured path that does not exist
/// gives `None` on purpose instead of quietly falling back to PATH: falling back could pick a second, different adb.
/// Bir aracı bulur: ayarda yol varsa o, yoksa PATH'teki `ad`. Ayarlanmış ama var olmayan bir yol bilerek `None` verir,
/// sessizce PATH'e düşmez: düşmek ikinci, farklı bir adb seçebilirdi.
pub fn arac_bul(ayar: Option<&str>, ad: &str) -> Option<PathBuf> {
    if let Some(yol) = ayar.map(str::trim).filter(|y| !y.is_empty()) {
        let yol = match yol.strip_prefix("~/") {
            Some(geri) => dirs::home_dir()?.join(geri),
            None => PathBuf::from(yol),
        };
        return yol.is_file().then_some(yol);
    }
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).map(|klasor| klasor.join(ad)).find(|aday| aday.is_file())
}

/// Runs `yol args…` briefly and returns its combined output (for `--version` style checks).
/// `yol args…` komutunu kısa süreliğine çalıştırır, birleşik çıktısını döndürür (`--version` türü denetimler için).
pub async fn arac_ciktisi(yol: &Path, args: &[&str]) -> Option<String> {
    let cocuk = Command::new(yol)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .ok()?;
    let cikti = tokio::time::timeout(SURUM_SURESI, cocuk.wait_with_output()).await.ok()?.ok()?;
    let mut metin = String::from_utf8_lossy(&cikti.stdout).into_owned();
    metin.push_str(&String::from_utf8_lossy(&cikti.stderr));
    Some(metin)
}

/// Is this adb serial a Wi-Fi connection? `192.168.1.42:37115` (adb connect) or
/// `adb-XXXX-yyyy._adb-tls-connect._tcp` (adb's own mDNS auto-connect). Anything else is USB.
/// Bu adb serisi bir Wi-Fi bağlantısı mı? `192.168.1.42:37115` (adb connect) ya da
/// `adb-XXXX-yyyy._adb-tls-connect._tcp` (adb'nin kendi mDNS otomatik bağlantısı). Gerisi USB'dir.
pub fn wifi_serisi_mi(seri: &str) -> bool {
    seri.parse::<SocketAddr>().is_ok() || seri.contains("._adb-tls-connect._tcp")
}

/// One line of `adb devices -l`. / `adb devices -l` çıktısının bir satırı.
#[derive(Debug, Clone)]
pub struct AdbCihazi {
    pub seri: String,
    /// device / unauthorized / offline / …
    pub durum: String,
    pub model: Option<String>,
    #[allow(dead_code)]
    pub transport: Option<String>,
    pub wifi: bool,
}

/// What the side panel shows about a phone. / Yan panelin bir telefon hakkında gösterdikleri.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CihazBilgisi {
    pub model: Option<String>,
    pub uretici: Option<String>,
    pub android: Option<String>,
    pub pil: Option<u8>,
    pub sarj_oluyor: Option<bool>,
    pub genislik: Option<u32>,
    pub yukseklik: Option<u32>,
}

/// Combined output of one adb call. / Bir adb çağrısının birleşik çıktısı.
struct Cikti {
    basarili: bool,
    metin: String,
}

#[derive(Debug, Clone)]
pub struct Adb {
    yol: PathBuf,
}

impl Adb {
    pub fn coz(ayar: Option<&str>) -> Option<Self> {
        arac_bul(ayar, "adb").map(|yol| Self { yol })
    }

    pub fn yol(&self) -> &Path {
        &self.yol
    }

    /// Runs adb with an argument array and a timeout. `kill_on_drop`: when the timeout drops the future, the child
    /// process is killed too, so no stuck adb clients pile up.
    /// adb'yi bir argüman dizisi ve zaman aşımıyla çalıştırır. `kill_on_drop`: zaman aşımı geleceği düşürünce alt süreç
    /// de öldürülür; takılı adb istemcileri birikmez.
    async fn ham(&self, args: &[&str], sure: Duration) -> Result<Output, Hata> {
        let cocuk = Command::new(&self.yol)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .map_err(|e| if e.kind() == std::io::ErrorKind::NotFound { Hata::AdbYok } else { Hata::Adb(e.to_string()) })?;
        match tokio::time::timeout(sure, cocuk.wait_with_output()).await {
            Ok(Ok(cikti)) => Ok(cikti),
            Ok(Err(e)) => Err(Hata::Adb(e.to_string())),
            Err(_) => Err(Hata::ZamanAsimi),
        }
    }

    async fn calistir(&self, args: &[&str], sure: Duration) -> Result<Cikti, Hata> {
        let cikti = self.ham(args, sure).await?;
        // adb prints some results on stdout and some on stderr depending on the version, so we read both.
        // adb sürüme göre bazı sonuçları stdout'a, bazılarını stderr'e yazar; ikisini de okuruz.
        let mut metin = String::from_utf8_lossy(&cikti.stdout).into_owned();
        metin.push_str(&String::from_utf8_lossy(&cikti.stderr));
        Ok(Cikti { basarili: cikti.status.success(), metin })
    }

    /// `adb -s <seri> shell <args…>`. The arguments are fixed words/numbers from our own code, never user text.
    /// `adb -s <seri> shell <args…>`. Argümanlar kendi kodumuzdan gelen sabit sözcük/sayılardır, asla kullanıcı metni değil.
    async fn kabuk(&self, seri: &str, args: &[&str]) -> Result<String, Hata> {
        let mut tum = vec!["-s", seri, "shell"];
        tum.extend_from_slice(args);
        let cikti = self.calistir(&tum, VARSAYILAN_SURE).await?;
        Ok(cikti.metin)
    }

    /// `adb devices -l`
    pub async fn cihazlar(&self) -> Result<Vec<AdbCihazi>, Hata> {
        let cikti = self.calistir(&["devices", "-l"], VARSAYILAN_SURE).await?;
        Ok(cihazlari_ayristir(&cikti.metin))
    }

    /// `adb pair ip:port kod`
    pub async fn eslestir(&self, ip: &str, port: u16, kod: &str) -> Result<(), Hata> {
        let hedef = format!("{ip}:{port}");
        let cikti = self.calistir(&["pair", &hedef, kod], ESLESTIRME_SURESI).await?;
        if cikti.metin.contains("Successfully paired") {
            return Ok(());
        }
        let kucuk = cikti.metin.to_lowercase();
        if ["unable to start", "connection refused", "no route", "timed out", "unreachable"].iter().any(|s| kucuk.contains(s)) {
            Err(Hata::AgdaYok)
        } else {
            Err(Hata::KodYanlis)
        }
    }

    /// `adb connect ip:port`
    pub async fn baglan(&self, ip: &str, port: u16) -> Result<(), Hata> {
        let hedef = format!("{ip}:{port}");
        let cikti = self.calistir(&["connect", &hedef], VARSAYILAN_SURE).await?;
        let kucuk = cikti.metin.to_lowercase();
        // "connected to X" and "already connected to X" mean success; "failed to connect to" / "cannot connect to" do not
        // contain "connected to".
        // "connected to X" ve "already connected to X" başarıdır; "failed to connect to" / "cannot connect to"
        // "connected to" içermez.
        if kucuk.contains("connected to") {
            Ok(())
        } else if kucuk.contains("authenticate") {
            Err(Hata::Eslesmemis)
        } else if ["connection refused", "no route", "timed out", "unreachable"].iter().any(|s| kucuk.contains(s)) {
            Err(Hata::AgdaYok)
        } else {
            Err(Hata::Baglanamadi)
        }
    }

    /// Model, maker, Android version, battery and screen size. The five questions run at the same time.
    /// Model, üretici, Android sürümü, pil ve ekran boyutu. Beş soru aynı anda sorulur.
    pub async fn bilgi(&self, seri: &str) -> Result<CihazBilgisi, Hata> {
        let (model, uretici, surum, pil, boyut) = tokio::join!(
            self.kabuk(seri, &["getprop", "ro.product.model"]),
            self.kabuk(seri, &["getprop", "ro.product.manufacturer"]),
            self.kabuk(seri, &["getprop", "ro.build.version.release"]),
            self.kabuk(seri, &["dumpsys", "battery"]),
            self.kabuk(seri, &["wm", "size"]),
        );
        // If even the model question failed, the phone is gone: report that instead of an empty card.
        // Model sorusu bile başarısızsa telefon gitmiştir: boş kart yerine bunu bildir.
        let model = model?;
        let dolu = |m: String| Some(m.trim().to_string()).filter(|m| !m.is_empty());
        let (pil, sarj_oluyor) = pil.map(|m| pil_ayristir(&m)).unwrap_or((None, None));
        let (genislik, yukseklik) = match boyut.ok().and_then(|m| boyut_ayristir(&m)) {
            Some((g, y)) => (Some(g), Some(y)),
            None => (None, None),
        };
        Ok(CihazBilgisi {
            model: dolu(model),
            uretici: uretici.ok().and_then(dolu),
            android: surum.ok().and_then(dolu),
            pil,
            sarj_oluyor,
            genislik,
            yukseklik,
        })
    }

    /// `adb -s <seri> shell input keyevent <kod>` (4 back, 3 home, 187 recents, 24/25 volume, 26 power).
    /// `adb -s <seri> shell input keyevent <kod>` (4 geri, 3 ana ekran, 187 son uygulamalar, 24/25 ses, 26 güç).
    pub async fn tus(&self, seri: &str, kod: u32) -> Result<(), Hata> {
        let kod = kod.to_string();
        self.kabuk(seri, &["input", "keyevent", &kod]).await.map(|_| ())
    }

    /// Opens Android's Physical Keyboard settings (`am start -a android.settings.HARD_KEYBOARD_SETTINGS`).
    /// Why: scrcpy starts with `--keyboard=uhid`, so the phone registers the PC keyboard as a physical keyboard named
    /// "scrcpy" and assumes US English (Turkish ğ/ş/ı type `[ ; '` instead). Choosing Turkish Q/F once here makes the
    /// phone remember it. We also scan stdout/stderr for `Error:`/`Exception` because `am start` can exit with code 0
    /// even when the intent fails to resolve.
    /// Telefonda Android'in Fiziksel klavye ayarlarını açar (`am start -a android.settings.HARD_KEYBOARD_SETTINGS`).
    /// Neden: scrcpy `--keyboard=uhid` ile başladığından telefon bilgisayar klavyesini "scrcpy" adlı fiziksel bir
    /// klavye olarak görür ve ABD İngilizcesi varsayar (Türkçe ğ/ş/ı yerine `[ ; '` çıkar). Burada bir kez Türkçe Q/F
    /// seçilince telefon bunu hatırlar. `am start` intent çözülemese bile 0 çıkış kodu dönebildiği için çıktıda
    /// `Error:`/`Exception` da ararız.
    pub async fn klavye_ayari_ac(&self, seri: &str) -> Result<(), Hata> {
        let cikti = self
            .calistir(
                &["-s", seri, "shell", "am", "start", "-a", "android.settings.HARD_KEYBOARD_SETTINGS"],
                VARSAYILAN_SURE,
            )
            .await?;
        let hata_var = !cikti.basarili
            || cikti.metin.lines().any(|satir| {
                let s = satir.trim_start();
                s.starts_with("Error:") || s.starts_with("Error type") || s.contains("Exception")
            });
        if hata_var {
            let ozet = son_satir(&cikti.metin);
            Err(Hata::Adb(if ozet.is_empty() { "am start".to_string() } else { ozet }))
        } else {
            Ok(())
        }
    }

    /// Screenshot as PNG bytes (`exec-out` passes binary data untouched, `shell` would mangle line endings) saved to
    /// XDG Pictures/rubycast (on a Turkish system that is ~/Resimler/rubycast). Returns the file path.
    /// PNG baytları olarak ekran görüntüsü (`exec-out` ikili veriyi bozmadan geçirir, `shell` satır sonlarını bozardı);
    /// XDG Pictures/rubycast altına kaydedilir (Türkçe sistemde ~/Resimler/rubycast). Dosya yolunu döndürür.
    pub async fn ekran_goruntusu(&self, seri: &str) -> Result<PathBuf, Hata> {
        let cikti = self.ham(&["-s", seri, "exec-out", "screencap", "-p"], VARSAYILAN_SURE).await?;
        if !cikti.status.success() || !cikti.stdout.starts_with(b"\x89PNG") {
            return Err(Hata::EkranGoruntusu);
        }
        let klasor = resim_klasoru();
        std::fs::create_dir_all(&klasor).map_err(|e| Hata::Dosya(e.to_string()))?;
        let damga = self.zaman_damgasi(seri).await;
        let yol = bos_dosya_adi(&klasor, &format!("rubycast-{damga}"), "png");
        std::fs::write(&yol, &cikti.stdout).map_err(|e| Hata::Dosya(e.to_string()))?;
        Ok(yol)
    }

    /// `adb -s <seri> push <yerel> <uzak>` — used to upload `scrcpy-server` to `/data/local/tmp/scrcpy-server.jar`.
    /// `adb -s <seri> push <yerel> <uzak>` — `scrcpy-server` dosyasını `/data/local/tmp/scrcpy-server.jar`'a gönderir.
    pub async fn sunucu_yukle(&self, seri: &str, yerel: &Path, uzak: &str) -> Result<(), Hata> {
        if !yerel.is_file() {
            return Err(Hata::Scrcpy(format!("scrcpy-server bulunamadı: {}", yerel.display())));
        }
        let yerel_metin = yerel.to_str().ok_or(Hata::DosyaYok)?;
        let cikti = self
            .calistir(&["-s", seri, "push", yerel_metin, uzak], Duration::from_secs(20))
            .await?;
        if cikti.basarili {
            Ok(())
        } else {
            Err(Hata::Adb(son_satir(&cikti.metin)))
        }
    }

    /// Sets up an `adb forward` tunnel from a local TCP port to an abstract Unix socket on the phone.
    /// Forward (not reverse) works reliably over both USB and Wi-Fi without opening ports on the PC.
    /// Yerel bir TCP portundan telefondaki soyut Unix soketine `adb forward` tüneli kurar.
    /// Forward (reverse değil), bilgisayarda port açmadan hem USB hem Wi-Fi üzerinde güvenilir çalışır.
    pub async fn forward_ekle(&self, seri: &str, port: u16, soket_adi: &str) -> Result<(), Hata> {
        let yerel = format!("tcp:{port}");
        let uzak = format!("localabstract:{soket_adi}");
        let cikti = self.calistir(&["-s", seri, "forward", &yerel, &uzak], VARSAYILAN_SURE).await?;
        if cikti.basarili {
            Ok(())
        } else {
            Err(Hata::Adb(son_satir(&cikti.metin)))
        }
    }

    /// Removes ONLY our own `adb forward` rule (`--remove tcp:<port>`, NEVER `--remove-all` so other tools'
    /// tunnels stay untouched).
    /// YALNIZCA kendi `adb forward` kuralımızı siler (`--remove tcp:<port>`, ASLA `--remove-all` değil; başka
    /// araçların tünellerine dokunmayız).
    pub async fn forward_sil(&self, seri: &str, port: u16) -> Result<(), Hata> {
        let yerel = format!("tcp:{port}");
        let _ = self.calistir(&["-s", seri, "forward", "--remove", &yerel], Duration::from_secs(5)).await?;
        Ok(())
    }

    /// Synchronous best-effort removal of our forward rule, used during app exit when the async runtime is shutting down.
    /// Uygulama kapanırken (async çalışma zamanı kapanırken) forward kuralımızı eşzamanlı olarak siler.
    pub fn forward_sil_senkron(&self, seri: &str, port: u16) {
        let yerel = format!("tcp:{port}");
        let _ = std::process::Command::new(&self.yol)
            .args(["-s", seri, "forward", "--remove", &yerel])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }

    /// Toggles Android's "Show taps" developer setting live while mirroring (`settings put system show_touches 1/0`).
    /// Yansıtma sürerken Android'in "Dokunuşları göster" geliştirici ayarını canlı olarak açıp kapatır.
    pub async fn dokunuslari_ayarla(&self, seri: &str, acik: bool) -> Result<(), Hata> {
        let deger = if acik { "1" } else { "0" };
        self.kabuk(seri, &["settings", "put", "system", "show_touches", deger]).await.map(|_| ())
    }

    /// `adb -s <seri> push <yol> /sdcard/Download/`
    pub async fn dosya_gonder(&self, seri: &str, yol: &Path) -> Result<(), Hata> {
        if !yol.is_file() {
            return Err(Hata::DosyaYok);
        }
        let yol_metni = yol.to_str().ok_or(Hata::DosyaYok)?;
        let cikti = self.calistir(&["-s", seri, "push", yol_metni, "/sdcard/Download/"], GONDERME_SURESI).await?;
        if cikti.basarili {
            Ok(())
        } else {
            Err(Hata::Adb(son_satir(&cikti.metin)))
        }
    }

    /// A file-name friendly timestamp. Asked from the PHONE (`date`), because without an extra crate we cannot read
    /// this computer's time zone; the phone's local time is what the user expects to see. Falls back to UTC.
    /// Dosya adına uygun zaman damgası. TELEFONA sorulur (`date`), çünkü ek paket olmadan bu bilgisayarın saat dilimini
    /// okuyamayız; kullanıcının görmeyi beklediği telefonun yerel saatidir. Olmazsa UTC'ye düşer.
    pub async fn zaman_damgasi(&self, seri: &str) -> String {
        if let Ok(metin) = self.kabuk(seri, &["date", "+%Y-%m-%d_%H-%M-%S"]).await {
            let metin = metin.trim();
            if metin.len() == 19 && metin.chars().all(|c| c.is_ascii_digit() || c == '-' || c == '_') {
                return metin.to_string();
            }
        }
        crate::depo::utc_damgasi()
    }
}

/// Parses `adb devices -l`. / `adb devices -l` çıktısını ayrıştırır.
///
/// ```text
/// List of devices attached
/// 192.168.1.42:37115     device product:husky model:Pixel_8 device:husky transport_id:3
/// 8f3a2c1d               unauthorized usb:1-1 transport_id:2
/// ```
pub fn cihazlari_ayristir(metin: &str) -> Vec<AdbCihazi> {
    metin
        .lines()
        .map(str::trim)
        // Skip the header, "* daemon started" notes and "adb server version … doesn't match" warnings.
        // Başlığı, "* daemon started" notlarını ve "adb server version … doesn't match" uyarılarını atla.
        .filter(|s| !s.is_empty() && !s.starts_with("List of devices") && !s.starts_with('*') && !s.starts_with("adb "))
        .filter_map(|satir| {
            let mut parcalar = satir.split_whitespace();
            let seri = parcalar.next()?.to_string();
            let durum = parcalar.next()?.to_string();
            let mut model = None;
            let mut transport = None;
            for parca in parcalar {
                if let Some(m) = parca.strip_prefix("model:") {
                    model = Some(m.replace('_', " "));
                } else if let Some(t) = parca.strip_prefix("transport_id:") {
                    transport = Some(t.to_string());
                }
            }
            let wifi = wifi_serisi_mi(&seri);
            Some(AdbCihazi { seri, durum, model, transport, wifi })
        })
        .collect()
}

/// `dumpsys battery` → (level, charging). Status 2 = charging (BatteryManager.BATTERY_STATUS_CHARGING).
/// `dumpsys battery` → (seviye, şarj oluyor mu). Durum 2 = şarj oluyor (BatteryManager.BATTERY_STATUS_CHARGING).
fn pil_ayristir(metin: &str) -> (Option<u8>, Option<bool>) {
    let mut seviye = None;
    let mut durum = None;
    let mut guc_var = false;
    for satir in metin.lines() {
        let Some((anahtar, deger)) = satir.split_once(':') else { continue };
        let (anahtar, deger) = (anahtar.trim(), deger.trim());
        match anahtar {
            "level" => seviye = deger.parse::<u8>().ok(),
            "status" => durum = deger.parse::<u8>().ok(),
            "AC powered" | "USB powered" | "Wireless powered" | "Dock powered" => guc_var |= deger == "true",
            _ => {}
        }
    }
    let sarj = match durum {
        Some(d) => Some(d == 2),
        None if seviye.is_some() => Some(guc_var),
        None => None,
    };
    (seviye, sarj)
}

/// `wm size` → (width, height). An "Override size" (set by the user/developer options) wins over the physical one.
/// `wm size` → (genişlik, yükseklik). "Override size" (kullanıcı/geliştirici seçenekleri) fiziksel olana üstün gelir.
fn boyut_ayristir(metin: &str) -> Option<(u32, u32)> {
    let mut fiziksel = None;
    let mut degistirilmis = None;
    for satir in metin.lines() {
        let Some((anahtar, deger)) = satir.split_once(':') else { continue };
        let olcu = deger
            .trim()
            .split_once('x')
            .and_then(|(g, y)| Some((g.trim().parse::<u32>().ok()?, y.trim().parse::<u32>().ok()?)));
        if anahtar.contains("Override") {
            degistirilmis = olcu;
        } else if anahtar.contains("Physical") {
            fiziksel = olcu;
        }
    }
    degistirilmis.or(fiziksel)
}

fn son_satir(metin: &str) -> String {
    metin.lines().map(str::trim).filter(|s| !s.is_empty()).next_back().unwrap_or("").to_string()
}

/// XDG Pictures/rubycast (on a Turkish system ~/Resimler/rubycast); without XDG dirs ~/Resimler/rubycast.
/// XDG Pictures/rubycast (Türkçe sistemde ~/Resimler/rubycast); XDG klasörleri yoksa ~/Resimler/rubycast.
pub fn resim_klasoru() -> PathBuf {
    dirs::picture_dir()
        .or_else(|| dirs::home_dir().map(|ev| ev.join("Resimler")))
        .unwrap_or_else(std::env::temp_dir)
        .join("rubycast")
}

/// XDG Videos/rubycast (on a Turkish system ~/Videolar/rubycast) for scrcpy recordings.
/// scrcpy kayıtları için XDG Videos/rubycast (Türkçe sistemde ~/Videolar/rubycast).
pub fn video_klasoru() -> PathBuf {
    dirs::video_dir()
        .or_else(|| dirs::home_dir().map(|ev| ev.join("Videolar")))
        .unwrap_or_else(std::env::temp_dir)
        .join("rubycast")
}

/// Resolves the `scrcpy-server` JAR file that matches our `scrcpy` binary:
/// 1. `SCRCPY_SERVER_PATH` environment variable (same override scrcpy itself honors),
/// 2. `<canonical scrcpy>/../share/scrcpy/scrcpy-server` (follows symlinks, essential on Nix),
/// 3. `<raw scrcpy>/../share/scrcpy/scrcpy-server`,
/// 4. standard Linux locations (`/usr/share/scrcpy/scrcpy-server`, `/usr/local/share/scrcpy/scrcpy-server`).
///
/// `scrcpy` ikilimizle eşleşen `scrcpy-server` dosyasını çözer:
/// 1. `SCRCPY_SERVER_PATH` ortam değişkeni (scrcpy'nin kendisinin de kullandığı geçersiz kılma),
/// 2. `<çözülmüş scrcpy>/../share/scrcpy/scrcpy-server` (symlink'leri izler, Nix'te şart),
/// 3. `<ham scrcpy>/../share/scrcpy/scrcpy-server`,
/// 4. standart Linux konumları (`/usr/share/scrcpy/scrcpy-server`, `/usr/local/share/scrcpy/scrcpy-server`).
pub fn scrcpy_sunucu_bul(scrcpy_yolu: &Path) -> Option<PathBuf> {
    if let Some(ortam) = std::env::var_os("SCRCPY_SERVER_PATH") {
        let yol = PathBuf::from(ortam);
        if yol.is_file() {
            return Some(yol);
        }
    }
    if let Ok(gercek) = std::fs::canonicalize(scrcpy_yolu) {
        if let Some(aday) = gercek.parent().and_then(Path::parent).map(|k| k.join("share/scrcpy/scrcpy-server")) {
            if aday.is_file() {
                return Some(aday);
            }
        }
    }
    if let Some(aday) = scrcpy_yolu.parent().and_then(Path::parent).map(|k| k.join("share/scrcpy/scrcpy-server")) {
        if aday.is_file() {
            return Some(aday);
        }
    }
    for sabit in ["/usr/share/scrcpy/scrcpy-server", "/usr/local/share/scrcpy/scrcpy-server"] {
        let aday = PathBuf::from(sabit);
        if aday.is_file() {
            return Some(aday);
        }
    }
    None
}

/// Extracts the exact version number passed to `com.genymobile.scrcpy.Server` from `scrcpy --version`'s first line
/// (e.g. `scrcpy 5.0.1 <https://github.com/Genymobile/scrcpy>` -> `5.0.1`).
/// The server refuses to start unless this string matches its compiled-in version exactly.
///
/// `scrcpy --version` çıktısının ilk satırından `com.genymobile.scrcpy.Server`'a verilen tam sürüm numarasını
/// çıkarır (ör. `scrcpy 5.0.1 <https://github.com/Genymobile/scrcpy>` -> `5.0.1`).
/// Sunucu, bu dizgi kendi derlenmiş sürümüyle birebir eşleşmezse başlamayı reddeder.
pub fn scrcpy_surumu_ayristir(cikti: &str) -> Option<String> {
    let satir = cikti.lines().map(str::trim).find(|s| !s.is_empty())?;
    let mut parcalar = satir.split_whitespace();
    let ilk = parcalar.next()?;
    let aday = if ilk.eq_ignore_ascii_case("scrcpy") { parcalar.next()? } else { ilk };
    let temiz = aday.split('<').next().unwrap_or(aday).trim();
    (!temiz.is_empty() && temiz.chars().next().is_some_and(|c| c.is_ascii_digit())).then(|| temiz.to_string())
}

/// `klasor/ad.uzanti`, or `ad-2`, `ad-3`… if that already exists (two screenshots in the same second).
/// `klasor/ad.uzanti`; varsa `ad-2`, `ad-3`… (aynı saniyede iki ekran görüntüsü).
pub fn bos_dosya_adi(klasor: &Path, ad: &str, uzanti: &str) -> PathBuf {
    let mut yol = klasor.join(format!("{ad}.{uzanti}"));
    let mut n = 2;
    while yol.exists() {
        yol = klasor.join(format!("{ad}-{n}.{uzanti}"));
        n += 1;
    }
    yol
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn cihaz_listesi() {
        let metin = "List of devices attached\n\
            192.168.1.42:37115     device product:husky model:Pixel_8 device:husky transport_id:3\n\
            adb-38291FDH-AbCdEf._adb-tls-connect._tcp device product:a54 model:SM_A546B transport_id:4\n\
            8f3a2c1d               unauthorized usb:1-1 transport_id:2\n\n";
        let l = cihazlari_ayristir(metin);
        assert_eq!(l.len(), 3);
        assert!(l[0].wifi && l[1].wifi && !l[2].wifi);
        assert_eq!(l[0].model.as_deref(), Some("Pixel 8"));
        assert_eq!(l[2].durum, "unauthorized");
    }

    #[test]
    fn pil_ve_boyut() {
        let pil = "Current Battery Service state:\n  AC powered: false\n  USB powered: true\n  status: 2\n  level: 78\n";
        assert_eq!(pil_ayristir(pil), (Some(78), Some(true)));
        assert_eq!(boyut_ayristir("Physical size: 1080x2400\nOverride size: 720x1600"), Some((720, 1600)));
        assert_eq!(boyut_ayristir("Physical size: 1080x2400"), Some((1080, 2400)));
    }

    #[test]
    fn scrcpy_surum_satiri() {
        assert_eq!(
            scrcpy_surumu_ayristir("scrcpy 5.0.1 <https://github.com/Genymobile/scrcpy>\n\nDependencies:\n"),
            Some("5.0.1".to_string())
        );
        assert_eq!(scrcpy_surumu_ayristir("scrcpy 3.1\n"), Some("3.1".to_string()));
        assert_eq!(scrcpy_surumu_ayristir(""), None);
    }
}
