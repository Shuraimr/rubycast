//! Mirroring: one scrcpy process per phone. / Yansıtma: telefon başına bir scrcpy süreci.
//!
//! scrcpy opens its own window; we start/stop it, read its output (frame rate, errors) and restart it a few times when
//! the Wi-Fi connection drops.
//! scrcpy kendi penceresini açar; biz onu başlatır/durdurur, çıktısını okur (kare hızı, hatalar) ve Wi-Fi bağlantısı
//! koparsa birkaç kez yeniden başlatırız.
//!
//! Why `ADB=<path>` in scrcpy's environment: scrcpy runs adb itself. Without the variable it takes the first `adb` on
//! ITS PATH (the Nix package even puts its own adb there), and a second adb version restarts the adb server, which
//! drops every wireless connection. With the variable it uses exactly the adb that adb.rs resolved.
//! Neden scrcpy'nin ortamında `ADB=<yol>`: scrcpy adb'yi kendisi çalıştırır. Değişken olmadan KENDİ PATH'indeki ilk
//! `adb`yi alır (Nix paketi oraya kendi adb'sini bile koyar) ve ikinci bir adb sürümü adb sunucusunu yeniden başlatır,
//! bu da bütün kablosuz bağlantıları düşürür. Değişkenle tam olarak adb.rs'nin çözdüğü adb'yi kullanır.

use std::collections::{HashMap, HashSet};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};
use tokio::process::Command;
use tokio::sync::{mpsc, watch};

use crate::adb::{self, Adb};
use crate::depo::Profil;
use crate::tarama::CihazDurumu;
use crate::{kilitle, Hata, Uygulama};

/// How many times a dropped mirror is restarted. / Kopan bir yansıtma kaç kez yeniden başlatılır.
const EN_FAZLA_DENEME: u32 = 5;
/// A run shorter than this that ends with an error is a start-up problem (bad codec, …), not a dropped connection:
/// retrying it would only repeat the same error five times.
/// Bundan kısa sürüp hatayla biten bir çalışma bağlantı kopması değil, başlangıç sorunudur (desteklenmeyen kodek, …):
/// yeniden denemek aynı hatayı beş kez tekrarlamaktan başka işe yaramaz.
const KISA_CALISMA: Duration = Duration::from_secs(5);
/// scrcpy's exit code for "device disconnected". / scrcpy'nin "cihaz bağlantısı koptu" çıkış kodu.
const SCRCPY_KOPTU: i32 = 2;

#[derive(Default)]
pub struct Yansitma {
    /// ID → stop signal of its running session. / Kimlik → çalışan oturumunun durdurma sinyali.
    oturumlar: Mutex<HashMap<String, watch::Sender<bool>>>,
}

impl Yansitma {
    /// IDs being mirrored right now. / Şu an yansıtılan kimlikler.
    pub fn etkinler(&self) -> HashSet<String> {
        kilitle(&self.oturumlar).keys().cloned().collect()
    }

    pub fn durdur(&self, kimlik: &str) -> bool {
        match kilitle(&self.oturumlar).get(kimlik) {
            Some(sinyal) => {
                let _ = sinyal.send(true);
                true
            }
            None => false,
        }
    }

    /// Stops every session; true if there was any. / Bütün oturumları durdurur; varsa true.
    pub fn hepsini_durdur(&self) -> bool {
        let oturumlar = kilitle(&self.oturumlar);
        for sinyal in oturumlar.values() {
            let _ = sinyal.send(true);
        }
        !oturumlar.is_empty()
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct YansitmaDurumu {
    kimlik: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    fps: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    yeniden_deneme: Option<u32>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct YansitmaBitti {
    kimlik: String,
    /// scrcpy's exit code (None: killed by us or could not start). / scrcpy'nin çıkış kodu (None: bizce öldürüldü ya da
    /// başlayamadı).
    kod: Option<i32>,
    /// The last error line scrcpy printed. / scrcpy'nin yazdığı son hata satırı.
    hata: Option<String>,
    /// The recording file, if recording was on. / Kayıt açıksa kayıt dosyası.
    kayit: Option<String>,
}

/// Everything one mirroring session needs. / Bir yansıtma oturumunun ihtiyaç duyduğu her şey.
struct Oturum {
    kimlik: String,
    ad: String,
    seri: String,
    profil: Profil,
    adb: Adb,
    scrcpy: PathBuf,
    /// Window height in logical pixels, from the monitor rubycast is on; None = let scrcpy decide.
    /// Mantıksal piksel cinsinden pencere yüksekliği, rubycast'in durduğu ekrandan; None = scrcpy karar versin.
    pencere_yuksekligi: Option<u32>,
}

/// Payload of the `"kayit-durum"` event emitted when a companion recording starts or finishes.
/// Eşlik eden kayıt başladığında veya bittiğinde gönderilen `"kayit-durum"` olayının yükü.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KayitDurumu {
    pub kimlik: String,
    pub etkin: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub baslangic_ms: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dosya: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hata: Option<String>,
}

/// Stop handle for a companion audio-only scrcpy process (`--no-video --no-window --no-control`).
/// Eşlik eden yalnız-ses scrcpy sürecinin (`--no-video --no-window --no-control`) durdurma tutamacı.
pub struct YardimciSurec {
    durdur: watch::Sender<bool>,
}

impl YardimciSurec {
    pub fn durdur(&self) {
        let _ = self.durdur.send(true);
    }
}

/// Starts scrcpy's built-in audio player alongside our in-app video stream (with `ADB=<single adb>`).
/// Uygulama içi video akışımızın yanında scrcpy'nin kendi ses oynatıcısını başlatır (`ADB=<tek adb>` ile).
pub fn ses_baslat(seri: String, adb: Adb, scrcpy: PathBuf) -> YardimciSurec {
    let (durdur_tx, mut durdur_rx) = watch::channel(false);
    tauri::async_runtime::spawn(async move {
        let mut cocuk = match Command::new(&scrcpy)
            .args(["-s", &seri, "--no-video", "--no-window", "--no-control"])
            .env("ADB", adb.yol())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
        {
            Ok(c) => c,
            Err(e) => {
                eprintln!("[ses] scrcpy ses süreci başlatılamadı: {e}");
                return;
            }
        };
        if let Some(akis) = cocuk.stderr.take() {
            tauri::async_runtime::spawn(async move {
                let mut satirlar = BufReader::new(akis).lines();
                while let Ok(Some(s)) = satirlar.next_line().await {
                    let s = s.trim();
                    if !s.is_empty() {
                        eprintln!("[ses] {s}");
                    }
                }
            });
        }
        tokio::select! {
            _ = cocuk.wait() => {}
            _ = durdur_rx.changed() => {
                let _ = cocuk.kill().await;
                let _ = cocuk.wait().await;
            }
        }
    });
    YardimciSurec { durdur: durdur_tx }
}

/// Stop handle for a companion headless recording process (`--no-window --no-playback --no-control --record`).
/// Eşlik eden penceresiz kayıt sürecinin (`--no-window --no-playback --no-control --record`) durdurma tutamacı.
pub struct KayitTutamaci {
    pub baslangic_ms: u64,
    durdur: watch::Sender<bool>,
}

impl KayitTutamaci {
    pub fn durdur(&self) {
        let _ = self.durdur.send(true);
    }

    /// True once the recording background task has exited. / Kayıt arka plan görevi bittiğinde true.
    pub fn bitti_mi(&self) -> bool {
        self.durdur.is_closed()
    }
}

/// Starts a headless scrcpy recorder writing to `~/Videolar/rubycast/rubycast-<phone time>.mp4`.
/// Stops gracefully via `SIGINT` so FFmpeg flushes the MP4 moov atom instead of leaving a corrupt file.
/// `~/Videolar/rubycast/rubycast-<telefon saati>.mp4` yoluna yazan penceresiz bir scrcpy kaydı başlatır.
/// Bozuk dosya kalmaması için FFmpeg'in MP4 sonbilgisini yazabilmesi adına `SIGINT` ile temizce durdurulur.
pub async fn kayit_baslat(
    app: AppHandle,
    kimlik: String,
    seri: String,
    adb: Adb,
    scrcpy: PathBuf,
) -> Result<KayitTutamaci, Hata> {
    let klasor = adb::video_klasoru();
    std::fs::create_dir_all(&klasor).map_err(|e| Hata::Dosya(e.to_string()))?;
    let damga = adb.zaman_damgasi(&seri).await;
    let dosya = adb::bos_dosya_adi(&klasor, &format!("rubycast-{damga}"), "mp4");
    let dosya_str = dosya.to_string_lossy().into_owned();

    let mut cocuk = Command::new(&scrcpy)
        .args(["-s", &seri, "--no-window", "--no-playback", "--no-control", "--record", &dosya_str])
        .env("ADB", adb.yol())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|e| if e.kind() == std::io::ErrorKind::NotFound { Hata::ScrcpyYok } else { Hata::Scrcpy(e.to_string()) })?;

    let baslangic_ms = crate::depo::simdi_ms();
    let (durdur_tx, mut durdur_rx) = watch::channel(false);
    let _ = app.emit(
        "kayit-durum",
        KayitDurumu {
            kimlik: kimlik.clone(),
            etkin: true,
            baslangic_ms: Some(baslangic_ms),
            dosya: None,
            hata: None,
        },
    );

    tauri::async_runtime::spawn(async move {
        let (tx, mut rx) = mpsc::unbounded_channel::<String>();
        if let Some(akis) = cocuk.stdout.take() {
            satirlari_aktar(akis, tx.clone());
        }
        if let Some(akis) = cocuk.stderr.take() {
            satirlari_aktar(akis, tx.clone());
        }
        drop(tx);

        let mut son_hata: Option<String> = None;
        let mut akis_acik = true;
        let durduruldu = loop {
            tokio::select! {
                satir = rx.recv(), if akis_acik => match satir {
                    Some(s) => {
                        let s = s.trim();
                        if let Some(h) = s.strip_prefix("ERROR:") {
                            son_hata = Some(h.trim().to_string());
                        }
                        if !s.is_empty() {
                            eprintln!("[kayit] {s}");
                        }
                    }
                    None => akis_acik = false,
                },
                _ = cocuk.wait() => break false,
                _ = durdur_rx.changed() => {
                    // Send SIGINT so scrcpy finalizes the MP4 container cleanly; fall back to SIGKILL after 3 s.
                    // scrcpy'nin MP4 kabını temizce kapatması için SIGINT gönder; 3 sn içinde çıkmazsa SIGKILL.
                    if let Some(pid) = cocuk.id() {
                        let _ = Command::new("kill")
                            .args(["-INT", &pid.to_string()])
                            .stdin(Stdio::null())
                            .stdout(Stdio::null())
                            .stderr(Stdio::null())
                            .status()
                            .await;
                    }
                    if tokio::time::timeout(Duration::from_secs(3), cocuk.wait()).await.is_err() {
                        let _ = cocuk.kill().await;
                        let _ = cocuk.wait().await;
                    }
                    break true;
                }
            }
        };

        let kaydedilen = dosya.is_file().then(|| dosya.display().to_string());
        let hata = if durduruldu || kaydedilen.is_some() { None } else { son_hata };
        let _ = app.emit(
            "kayit-durum",
            KayitDurumu { kimlik, etkin: false, baslangic_ms: None, dosya: kaydedilen, hata },
        );
    });

    Ok(KayitTutamaci { baslangic_ms, durdur: durdur_tx })
}

/// Starts mirroring a ready phone in an external scrcpy window (fallback option).
/// Hazır bir telefonu dış scrcpy penceresinde yansıtmaya başlar (yedek seçenek).
pub fn baslat(app: AppHandle, uyg: Arc<Uygulama>, kimlik: String) -> Result<(), Hata> {
    let cihaz = uyg.tarama.cihaz(&kimlik).ok_or(Hata::CihazYok)?;
    // If the embedded stream was running, stop it first so we can hand off cleanly to the external window.
    // Uygulama içi akış sürüyorsa önce onu durdur ki dış pencereye temizce geçilebilsin.
    uyg.akis.durdur(&kimlik);
    let seri = match cihaz.durum {
        CihazDurumu::Hazir | CihazDurumu::Yansitiliyor => cihaz.seri.clone().ok_or(Hata::CihazHazirDegil)?,
        CihazDurumu::Yetkisiz => return Err(Hata::Yetkisiz),
        _ => return Err(Hata::CihazHazirDegil),
    };
    let adb = uyg.adb()?;
    let scrcpy = uyg.scrcpy_yolu()?;
    let profil = uyg.depo.profil(&kimlik);

    let (sinyal, durdur) = watch::channel(false);
    {
        let mut oturumlar = kilitle(&uyg.yansitma.oturumlar);
        if oturumlar.contains_key(&kimlik) {
            return Err(Hata::ZatenYansitiliyor);
        }
        oturumlar.insert(kimlik.clone(), sinyal);
    }
    uyg.tarama.uyandir();
    let pencere_yuksekligi = pencere_yuksekligi(&app);
    let oturum = Oturum { kimlik, ad: cihaz.ad, seri, profil, adb, scrcpy, pencere_yuksekligi };
    tauri::async_runtime::spawn(calis(app, uyg, oturum, durdur));
    Ok(())
}

/// The life of a session: run scrcpy, restart it on dropped connections, report the end.
/// Bir oturumun ömrü: scrcpy'yi çalıştır, bağlantı koparsa yeniden başlat, bitişi bildir.
async fn calis(app: AppHandle, uyg: Arc<Uygulama>, o: Oturum, mut durdur: watch::Receiver<bool>) {
    let mut deneme: u32 = 0;
    // Set at the top of every round; `loop` runs at least once, so it is always set after it.
    // Her turun başında atanır; `loop` en az bir kez döner, bu yüzden sonrasında hep atanmıştır.
    let mut kayit: Option<PathBuf>;
    let (kod, hata) = loop {
        kayit = if o.profil.kayit { Some(kayit_yolu(&o).await) } else { None };
        let baslangic = Instant::now();
        let (kod, hata, durduruldu) = match bir_kez_calistir(&app, &o, kayit.as_ref(), &mut durdur).await {
            Ok(sonuc) => sonuc,
            Err(e) => break (None, Some(e.to_string())),
        };
        // Closed by the user (window closed = exit code 0) or stopped by us: done.
        // Kullanıcı kapattı (pencere kapandı = çıkış kodu 0) ya da biz durdurduk: bitti.
        if durduruldu || kod == Some(0) {
            break (kod, hata);
        }
        let koptu = kod == Some(SCRCPY_KOPTU) || baslangic.elapsed() > KISA_CALISMA;
        if !uyg.depo.ayarlar().yeniden_baglan || !koptu || deneme >= EN_FAZLA_DENEME {
            break (kod, hata);
        }
        deneme += 1;
        let _ = app.emit("yansitma-durum", YansitmaDurumu { kimlik: o.kimlik.clone(), fps: None, yeniden_deneme: Some(deneme) });
        // Growing pause: 1, 2, 4, 8, 16 s; gives the Wi-Fi time to come back. / Artan bekleme: Wi-Fi'ın geri gelmesine zaman.
        let bekleme = Duration::from_secs(1 << (deneme - 1));
        tokio::select! {
            _ = tokio::time::sleep(bekleme) => {}
            _ = durdur.changed() => break (kod, hata),
        }
        // `adb connect` again for an "ip:port" serial (adb's own mDNS reconnects the other kind). NOT `adb reconnect`:
        // that would reset every connection, see adb.rs.
        // "ip:port" serisi için yeniden `adb connect` (öteki türü adb'nin kendi mDNS'i yeniden bağlar). `adb reconnect`
        // DEĞİL: o bütün bağlantıları sıfırlar, bkz. adb.rs.
        if let Ok(adres) = o.seri.parse::<SocketAddr>() {
            let _ = o.adb.baglan(&adres.ip().to_string(), adres.port()).await;
        }
    };

    kilitle(&uyg.yansitma.oturumlar).remove(&o.kimlik);
    let bitti = YansitmaBitti { kimlik: o.kimlik.clone(), kod, hata, kayit: kayit.map(|y| y.display().to_string()) };
    let _ = app.emit("yansitma-bitti", bitti);
    uyg.tarama.uyandir();
}

/// Runs scrcpy once until it exits or we stop it. Returns (exit code, last error line, stopped by us).
/// scrcpy'yi çıkana ya da biz durdurana kadar bir kez çalıştırır. (çıkış kodu, son hata satırı, bizce durduruldu mu) döner.
async fn bir_kez_calistir(
    app: &AppHandle,
    o: &Oturum,
    kayit: Option<&PathBuf>,
    durdur: &mut watch::Receiver<bool>,
) -> Result<(Option<i32>, Option<String>, bool), Hata> {
    let mut cocuk = Command::new(&o.scrcpy)
        .args(argumanlar(o, kayit))
        .env("ADB", o.adb.yol())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|e| if e.kind() == std::io::ErrorKind::NotFound { Hata::ScrcpyYok } else { Hata::Scrcpy(e.to_string()) })?;

    // Both output streams feed one channel, so a single loop can watch output, exit and the stop signal together.
    // İki çıktı akışı tek bir kanala akar; tek bir döngü çıktıyı, çıkışı ve durdurma sinyalini birlikte izleyebilir.
    let (gonderen, mut alici) = mpsc::unbounded_channel::<String>();
    if let Some(akis) = cocuk.stdout.take() {
        satirlari_aktar(akis, gonderen.clone());
    }
    if let Some(akis) = cocuk.stderr.take() {
        satirlari_aktar(akis, gonderen.clone());
    }
    drop(gonderen);

    let mut izleyici = Izleyici::default();
    let mut akis_acik = true;
    let mut durduruldu = false;
    let cikis = loop {
        tokio::select! {
            satir = alici.recv(), if akis_acik => match satir {
                Some(satir) => izleyici.isle(app, &o.kimlik, &satir),
                None => akis_acik = false,
            },
            cikis = cocuk.wait() => break cikis,
            _ = durdur.changed() => {
                durduruldu = true;
                let _ = cocuk.kill().await;
                break cocuk.wait().await;
            }
        }
    };
    // Lines can still be in the channel after the exit; the last error line is usually among them.
    // Çıkıştan sonra kanalda hâlâ satır olabilir; son hata satırı çoğunlukla onların arasındadır.
    while let Ok(Some(satir)) = tokio::time::timeout(Duration::from_millis(300), alici.recv()).await {
        izleyici.isle(app, &o.kimlik, &satir);
    }
    let kod = cikis.ok().and_then(|d| d.code());
    Ok((kod, izleyici.son_hata.or(izleyici.son_satir), durduruldu))
}

fn satirlari_aktar<R: AsyncRead + Unpin + Send + 'static>(akis: R, gonderen: mpsc::UnboundedSender<String>) {
    tauri::async_runtime::spawn(async move {
        let mut satirlar = BufReader::new(akis).lines();
        while let Ok(Some(satir)) = satirlar.next_line().await {
            if gonderen.send(satir).is_err() {
                break;
            }
        }
    });
}

/// Watches scrcpy's output lines. / scrcpy'nin çıktı satırlarını izler.
#[derive(Default)]
struct Izleyici {
    son_hata: Option<String>,
    son_satir: Option<String>,
}

impl Izleyici {
    fn isle(&mut self, app: &AppHandle, kimlik: &str, satir: &str) {
        let satir = satir.trim();
        if satir.is_empty() {
            return;
        }
        if let Some(fps) = fps_ayristir(satir) {
            let _ = app.emit("yansitma-durum", YansitmaDurumu { kimlik: kimlik.to_string(), fps: Some(fps), yeniden_deneme: None });
            return;
        }
        if let Some(hata) = satir.strip_prefix("ERROR:") {
            self.son_hata = Some(hata.trim().to_string());
        }
        self.son_satir = Some(satir.to_string());
    }
}

/// `--print-fps` prints lines like `INFO: 60 fps`. / `--print-fps`, `INFO: 60 fps` gibi satırlar yazar.
fn fps_ayristir(satir: &str) -> Option<u32> {
    let mut onceki: Option<&str> = None;
    for parca in satir.split_whitespace() {
        if parca == "fps" {
            return onceki?.parse().ok();
        }
        onceki = Some(parca);
    }
    None
}

/// 80% of the usable height of the monitor rubycast's window is on. Without it scrcpy opens the window at the
/// phone's own resolution (e.g. 1080×2400), which on Wayland is taller than the screen.
/// rubycast penceresinin durduğu ekranın kullanılabilir yüksekliğinin %80'i. Bu olmadan scrcpy pencereyi telefonun
/// kendi çözünürlüğünde açar (ör. 1080×2400); Wayland'de bu ekrandan uzun olur.
fn pencere_yuksekligi(app: &AppHandle) -> Option<u32> {
    let pencere = app.get_webview_window("main")?;
    let ekran = pencere.current_monitor().ok()??;
    let alan = ekran.work_area().size.to_logical::<f64>(ekran.scale_factor());
    let yukseklik = (alan.height * 0.8).round() as u32;
    (yukseklik >= 300).then_some(yukseklik)
}

/// scrcpy's arguments from the phone's profile (an argument array, never a shell line).
/// Telefonun profilinden scrcpy argümanları (bir argüman dizisi, asla bir kabuk satırı değil).
fn argumanlar(o: &Oturum, kayit: Option<&PathBuf>) -> Vec<String> {
    let p = &o.profil;
    let mut a: Vec<String> = vec!["-s".into(), o.seri.clone(), "--window-title".into(), format!("{} · rubycast", o.ad)];
    if p.maks_boyut > 0 {
        a.extend(["--max-size".into(), p.maks_boyut.to_string()]);
    }
    a.extend([
        "--max-fps".into(),
        p.fps.to_string(),
        "--video-bit-rate".into(),
        format!("{}M", p.bit_hizi),
        "--video-codec".into(),
        p.kodek.arguman().into(),
    ]);
    if let Some(y) = o.pencere_yuksekligi {
        a.extend(["--window-height".into(), y.to_string()]);
    }
    // Simulate a physical keyboard (UHID). The default "sdk" mode injects text through Android's key map, which has
    // no keys for ç, ğ, ı, ö, ş, ü, so Turkish letters were dropped. With UHID the phone receives real key presses
    // and its own keyboard layout (set once to Turkish Q in the phone's physical keyboard settings) produces them.
    // Fiziksel klavye taklidi (UHID). Varsayılan "sdk" kipi metni Android'in tuş haritasıyla gönderir; orada ç, ğ, ı,
    // ö, ş, ü için tuş yok, bu yüzden Türkçe harfler düşüyordu. UHID'de telefon gerçek tuş basışları alır ve kendi
    // klavye düzeni (telefonun fiziksel klavye ayarlarında bir kez Türkçe Q seçilir) bu harfleri üretir.
    a.push("--keyboard=uhid".into());
    let bayraklar = [
        (!p.ses, "--no-audio"),
        (p.ekrani_kapat, "--turn-screen-off"),
        (p.uyanik_tut, "--stay-awake"),
        (p.dokunuslar, "--show-touches"),
        (p.hep_ustte, "--always-on-top"),
    ];
    a.extend(bayraklar.iter().filter(|(acik, _)| *acik).map(|(_, bayrak)| bayrak.to_string()));
    if let Some(yol) = kayit {
        a.extend(["--record".into(), yol.to_string_lossy().into_owned()]);
    }
    a.push("--print-fps".into());
    a
}

/// XDG Videos/rubycast/rubycast-<phone time>.mp4 / XDG Videos/rubycast/rubycast-<telefon saati>.mp4
async fn kayit_yolu(o: &Oturum) -> PathBuf {
    let klasor = adb::video_klasoru();
    if let Err(e) = std::fs::create_dir_all(&klasor) {
        eprintln!("[yansitma] {} oluşturulamadı: {e}", klasor.display());
    }
    let damga = o.adb.zaman_damgasi(&o.seri).await;
    adb::bos_dosya_adi(&klasor, &format!("rubycast-{damga}"), "mp4")
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn fps_satiri() {
        assert_eq!(fps_ayristir("INFO: 60 fps"), Some(60));
        assert_eq!(fps_ayristir("INFO: 59 fps (+2 frames skipped)"), Some(59));
        assert_eq!(fps_ayristir("INFO: Renderer: opengl"), None);
    }
}
