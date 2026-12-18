//! Settings file: `~/.config/rubycast/ayarlar.json` (general settings + a profile per phone + known phones).
//! Ayarlar dosyası: `~/.config/rubycast/ayarlar.json` (genel ayarlar + telefon başına profil + bilinen telefonlar).
//!
//! Writes are atomic: write a temporary file, flush it to disk, then rename it over the old one. A crash or power cut
//! in the middle leaves either the old or the new file, never half a file.
//! Yazmalar atomiktir: geçici dosyaya yaz, diske boşalt, sonra eskisinin üzerine yeniden adlandır. Ortada bir çökme ya da
//! elektrik kesilmesi ya eski ya yeni dosyayı bırakır, asla yarım dosya bırakmaz.

use std::collections::HashMap;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::Context;
use serde::{Deserialize, Serialize};

use crate::{kilitle, Hata};

/// "Last seen" of an online phone is only written to disk this often (it changes every scan, every 2 s).
/// Çevrimiçi bir telefonun "son görülme"si diske ancak bu sıklıkla yazılır (her taramada, 2 sn'de bir değişir).
const SON_GORULME_YAZMA_ARALIGI_MS: u64 = 5 * 60 * 1000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tema {
    #[default]
    Sistem,
    Koyu,
    Acik,
}

/// General settings. / Genel ayarlar.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Ayarlar {
    pub tema: Tema,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub adb_yolu: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scrcpy_yolu: Option<String>,
    /// Connect known phones by themselves when they show up on the network.
    /// Bilinen telefonlar ağda görününce kendiliğinden bağlan.
    pub otomatik_baglan: bool,
    /// Restart scrcpy when the connection drops. / Bağlantı koparsa scrcpy'yi yeniden başlat.
    pub yeniden_baglan: bool,
}

impl Default for Ayarlar {
    fn default() -> Self {
        Self { tema: Tema::Sistem, adb_yolu: None, scrcpy_yolu: None, otomatik_baglan: true, yeniden_baglan: true }
    }
}

/// Which mode the inspector pane opens for a phone: screen mirroring or webcam.
/// Ayrıntı bölmesinin bir telefon için açtığı kip: ekran yansıtma ya da web kamerası.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CihazModu {
    #[default]
    Ekran,
    Kamera,
}

/// Modifier key (M) of the in-app shortcuts: Alt by default because most desktops swallow Super.
/// Uygulama içi kısayolların değiştirici tuşu (M): çoğu masaüstü Super'i yuttuğu için varsayılan Alt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum KisayolTusu {
    #[default]
    Alt,
    Super,
}

/// Which physical phone camera to stream (`--camera-facing=front|back`).
/// Hangi fiziksel telefon kamerasının kullanılacağı (`--camera-facing=front|back`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum KameraYonu {
    #[default]
    Front,
    Back,
}

impl KameraYonu {
    pub fn arguman(self) -> &'static str {
        match self {
            KameraYonu::Front => "front",
            KameraYonu::Back => "back",
        }
    }

    pub fn tersi(self) -> Self {
        match self {
            KameraYonu::Front => KameraYonu::Back,
            KameraYonu::Back => KameraYonu::Front,
        }
    }
}

/// Webcam mode settings saved per phone. / Telefon başına kaydedilen web kamerası ayarları.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct KameraAyar {
    pub yon: KameraYonu,
    /// `"1280x720"` | `"1920x1080"` | `"640x480"`
    pub boyut: String,
    pub fps: u32,
    pub mikrofon: bool,
    pub ekrani_kapat: bool,
}

impl Default for KameraAyar {
    fn default() -> Self {
        Self {
            yon: KameraYonu::Front,
            boyut: "1280x720".to_string(),
            fps: 30,
            mikrofon: true,
            ekrani_kapat: true,
        }
    }
}

/// Mirroring and camera settings of one phone. Unknown fields from older versions (bitHizi, kodek, dokunuslar,
/// hepUstte, kayit) are silently ignored by serde so existing `ayarlar.json` files stay valid.
/// Bir telefonun yansıtma ve kamera ayarları. Eski sürümlerden kalan alanlar (bitHizi, kodek, dokunuslar,
/// hepUstte, kayit) serde tarafından sessizce yok sayılır; mevcut `ayarlar.json` dosyaları bozulmaz.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Profil {
    #[serde(rename = "mod")]
    pub cihaz_modu: CihazModu,
    /// Longest side in pixels; 0 = no limit. / En uzun kenar (piksel); 0 = sınırsız.
    pub maks_boyut: u32,
    pub fps: u32,
    pub ses: bool,
    pub ekrani_kapat: bool,
    pub uyanik_tut: bool,
    /// Whether the user has dismissed the Turkish physical-keyboard layout hint for this phone.
    /// Why a stored flag instead of detection: Android does not expose the chosen UHID keyboard layout reliably over
    /// adb (`dumpsys input` always reports `<not set>`), so we keep showing the hint until the user confirms.
    /// Kullanıcının bu telefon için Türkçe fiziksel klavye düzeni ipucunu kapatıp kapatmadığı.
    /// Neden algılama yerine kayıtlı bayrak: Android seçili UHID klavye düzenini adb üzerinden güvenilir biçimde
    /// vermez (`dumpsys input` her zaman `<not set>` bildirir), bu yüzden kullanıcı onaylayana kadar ipucunu gösteririz.
    pub klavye_ayarlandi: bool,
    /// M+key shortcuts (back, home, recents, volume) while the mirror view has focus. Default on.
    /// Yansıtma görünümü odaktayken M+tuş kısayolları (geri, ana ekran, son uygulamalar, ses). Varsayılan açık.
    pub klavye_kisayollari: bool,
    /// Modifier (M) of those shortcuts. / Bu kısayolların değiştiricisi (M).
    pub kisayol_tusu: KisayolTusu,
    pub kamera: KameraAyar,
}

impl Profil {
    /// Automatic video bitrate (Mbit/s): <= 1080 px -> 8 Mbit/s, above (including 0 = unlimited) -> 16 Mbit/s.
    /// Otomatik video bit hızı (Mbit/s): <= 1080 px -> 8 Mbit/s, üstü (0 = sınırsız dahil) -> 16 Mbit/s.
    pub fn otomatik_bit_hizi_mbps(&self) -> u32 {
        if self.maks_boyut > 0 && self.maks_boyut <= 1080 { 8 } else { 16 }
    }
}

impl Default for Profil {
    fn default() -> Self {
        Self {
            cihaz_modu: CihazModu::Ekran,
            maks_boyut: 1920,
            fps: 60,
            ses: true,
            ekrani_kapat: false,
            uyanik_tut: true,
            klavye_ayarlandi: false,
            klavye_kisayollari: true,
            kisayol_tusu: KisayolTusu::Alt,
            kamera: KameraAyar::default(),
        }
    }
}

/// A Wi-Fi phone we have been connected to before ("Recently used").
/// Daha önce bağlandığımız bir Wi-Fi telefonu ("Son kullanılanlar").
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BilinenCihaz {
    pub kimlik: String,
    pub ad: String,
    #[serde(default)]
    pub son_adres: Option<String>,
    /// Unix milliseconds / Unix milisaniye
    #[serde(default)]
    pub son_gorulme: u64,
}

/// The whole file. / Dosyanın tamamı.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Icerik {
    ayarlar: Ayarlar,
    profiller: HashMap<String, Profil>,
    bilinenler: Vec<BilinenCihaz>,
}

pub struct Depo {
    yol: PathBuf,
    icerik: Mutex<Icerik>,
    /// When the known-phones list was last written (ms). / Bilinen telefonlar listesinin en son yazıldığı an (ms).
    son_yazma: Mutex<u64>,
}

impl Depo {
    pub fn yukle() -> Self {
        let yol = dirs::config_dir().unwrap_or_else(|| PathBuf::from(".")).join("rubycast").join("ayarlar.json");
        let icerik = match std::fs::read_to_string(&yol) {
            Ok(metin) => serde_json::from_str(&metin).unwrap_or_else(|e| {
                // Keep a broken file aside instead of overwriting it with defaults at the next save: the user's
                // profiles can still be fixed by hand.
                // Bozuk dosyayı bir sonraki kayıtta varsayılanlarla ezmek yerine kenara koy: kullanıcının profilleri
                // elle hâlâ kurtarılabilir.
                eprintln!("[depo] ayarlar.json okunamadı ({e}); ayarlar.json.bozuk olarak saklandı");
                let _ = std::fs::rename(&yol, yol.with_extension("json.bozuk"));
                Icerik::default()
            }),
            Err(_) => Icerik::default(),
        };
        Self { yol, icerik: Mutex::new(icerik), son_yazma: Mutex::new(0) }
    }

    fn yaz(&self, icerik: &Icerik) -> Result<(), Hata> {
        self.atomik_yaz(icerik).map_err(|e| Hata::Kayit(format!("{e:#}")))
    }

    fn atomik_yaz(&self, icerik: &Icerik) -> anyhow::Result<()> {
        let klasor = self.yol.parent().context("ayar klasörü yok")?;
        std::fs::create_dir_all(klasor).with_context(|| format!("{} oluşturulamadı", klasor.display()))?;
        let metin = serde_json::to_string_pretty(icerik)?;
        let gecici = self.yol.with_extension("json.tmp");
        {
            let mut dosya = std::fs::File::create(&gecici).with_context(|| format!("{} yazılamadı", gecici.display()))?;
            dosya.write_all(metin.as_bytes())?;
            // Flush to disk BEFORE the rename, otherwise a power cut could leave an empty file under the real name.
            // Yeniden adlandırmadan ÖNCE diske boşalt; yoksa elektrik kesilince gerçek adın altında boş dosya kalabilir.
            dosya.sync_all()?;
        }
        std::fs::rename(&gecici, &self.yol).with_context(|| format!("{} yazılamadı", self.yol.display()))?;
        Ok(())
    }

    /// Writes the current state (on exit: the in-memory "last seen" times). / Şu anki durumu yazar (çıkışta: bellekteki
    /// "son görülme" zamanları).
    pub fn kaydet(&self) {
        let icerik = kilitle(&self.icerik);
        if let Err(e) = self.yaz(&icerik) {
            eprintln!("[depo] {e}");
        }
    }

    pub fn ayarlar(&self) -> Ayarlar {
        kilitle(&self.icerik).ayarlar.clone()
    }

    pub fn ayarlar_kaydet(&self, ayarlar: Ayarlar) -> Result<(), Hata> {
        let mut icerik = kilitle(&self.icerik);
        icerik.ayarlar = ayarlar;
        self.yaz(&icerik)
    }

    pub fn profil(&self, kimlik: &str) -> Profil {
        kilitle(&self.icerik).profiller.get(kimlik).cloned().unwrap_or_default()
    }

    pub fn profil_kaydet(&self, kimlik: &str, profil: Profil) -> Result<(), Hata> {
        let mut icerik = kilitle(&self.icerik);
        icerik.profiller.insert(kimlik.to_string(), profil);
        self.yaz(&icerik)
    }

    pub fn bilinenler(&self) -> Vec<BilinenCihaz> {
        kilitle(&self.icerik).bilinenler.clone()
    }

    /// Records a Wi-Fi phone that is connected right now. "Last seen" is always updated in memory, but the file is only
    /// written when something new is learned (new phone, name, address) or every few minutes: the scan runs every 2 s
    /// and writing the disk that often would be pointless wear.
    /// Şu an bağlı bir Wi-Fi telefonunu kaydeder. "Son görülme" bellekte hep güncellenir, ama dosya yalnızca yeni bir
    /// şey öğrenilince (yeni telefon, ad, adres) ya da birkaç dakikada bir yazılır: tarama 2 sn'de bir döner ve diske
    /// bu sıklıkla yazmak boşuna aşınma olurdu.
    pub fn bilinen_guncelle(&self, kimlik: &str, ad: &str, adres: Option<&str>) {
        let simdi = simdi_ms();
        let mut kilit = kilitle(&self.icerik);
        let icerik = &mut *kilit;
        let yeni_bilgi = match icerik.bilinenler.iter().position(|b| b.kimlik == kimlik) {
            Some(n) => {
                let b = &mut icerik.bilinenler[n];
                let degisti = b.ad != ad || (adres.is_some() && b.son_adres.as_deref() != adres);
                b.ad = ad.to_string();
                if let Some(adres) = adres {
                    b.son_adres = Some(adres.to_string());
                }
                b.son_gorulme = simdi;
                degisti
            }
            None => {
                icerik.bilinenler.push(BilinenCihaz {
                    kimlik: kimlik.to_string(),
                    ad: ad.to_string(),
                    son_adres: adres.map(str::to_string),
                    son_gorulme: simdi,
                });
                true
            }
        };
        let mut son_yazma = kilitle(&self.son_yazma);
        if yeni_bilgi || simdi.saturating_sub(*son_yazma) > SON_GORULME_YAZMA_ARALIGI_MS {
            *son_yazma = simdi;
            if let Err(e) = self.yaz(icerik) {
                eprintln!("[depo] {e}");
            }
        }
    }
}

/// Unix time in milliseconds (what JavaScript's `Date` expects). / Milisaniye cinsinden Unix zamanı (JavaScript `Date`
/// bunu bekler).
pub fn simdi_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// `YYYY-MM-DD_HH-MM-SS` in UTC, a fallback for file names when the phone cannot tell its time.
/// Days → civil date with Howard Hinnant's well-known algorithm (no date crate needed for this one line).
/// UTC olarak `YYYY-MM-DD_HH-MM-SS`; telefon saatini söyleyemezse dosya adları için yedek.
/// Gün → takvim tarihi, Howard Hinnant'ın bilinen algoritmasıyla (bu tek satır için tarih paketi gerekmez).
pub fn utc_damgasi() -> String {
    let saniye = simdi_ms() / 1000;
    let gun = (saniye / 86_400) as i64;
    let kalan = saniye % 86_400;
    let z = gun + 719_468;
    let devir = z.div_euclid(146_097);
    let devir_gunu = z.rem_euclid(146_097);
    let devir_yili = (devir_gunu - devir_gunu / 1_460 + devir_gunu / 36_524 - devir_gunu / 146_096) / 365;
    let yil_gunu = devir_gunu - (365 * devir_yili + devir_yili / 4 - devir_yili / 100);
    let ay_kaydirma = (5 * yil_gunu + 2) / 153;
    let gun_no = yil_gunu - (153 * ay_kaydirma + 2) / 5 + 1;
    let ay = if ay_kaydirma < 10 { ay_kaydirma + 3 } else { ay_kaydirma - 9 };
    let yil = devir_yili + devir * 400 + i64::from(ay <= 2);
    format!("{yil:04}-{ay:02}-{gun_no:02}_{:02}-{:02}-{:02}", kalan / 3600, kalan % 3600 / 60, kalan % 60)
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn eski_profil_alanlari_yok_sayilir() {
        // Old settings files contain removed fields (bitHizi, kodek, dokunuslar, hepUstte, kayit);
        // deserializing must succeed and keep surviving fields plus defaults for new camera fields.
        // Eski ayar dosyaları kaldırılan alanları içerir; okuma başarılı olmalı, kalan alanları korumalı
        // ve yeni kamera alanlarına varsayılanları atamalı.
        let eski_json = r#"{
            "maksBoyut": 1024,
            "fps": 30,
            "bitHizi": 4,
            "kodek": "h265",
            "ses": false,
            "ekraniKapat": false,
            "uyanikTut": true,
            "dokunuslar": true,
            "hepUstte": true,
            "kayit": true,
            "klavyeAyarlandi": true
        }"#;
        let profil: Profil = serde_json::from_str(eski_json).expect("eski profil okunamadı");
        assert_eq!(profil.maks_boyut, 1024);
        assert_eq!(profil.fps, 30);
        assert!(!profil.ses);
        assert!(!profil.ekrani_kapat);
        assert!(profil.uyanik_tut);
        assert!(profil.klavye_ayarlandi);
        assert_eq!(profil.cihaz_modu, CihazModu::Ekran);
        // Older files have no shortcut field: it must default to on. / Eski dosyada alan yok: varsayılan açık olmalı.
        assert!(profil.klavye_kisayollari);
        assert_eq!(profil.kisayol_tusu, KisayolTusu::Alt);
        assert_eq!(profil.kamera, KameraAyar::default());
        assert_eq!(profil.otomatik_bit_hizi_mbps(), 8);

        // Fresh profiles keep the phone screen on (like plain `scrcpy`); the old file above stored its own value.
        // Yeni profillerde telefon ekranı açık kalır (düz `scrcpy` gibi); yukarıdaki eski dosya kendi değerini taşıdı.
        assert!(!Profil::default().ekrani_kapat);
        // Camera mode still turns the screen off by default (approved v1 design): a webcam phone needs no lit screen.
        // Kamera kipi ekranı varsayılan olarak yine kapatır (onaylı v1 tasarımı): kamera olan telefonun ekranı yanmasın.
        assert!(KameraAyar::default().ekrani_kapat);

        let yuksek = Profil { maks_boyut: 1920, ..Profil::default() };
        assert_eq!(yuksek.otomatik_bit_hizi_mbps(), 16);
        let sinirsiz = Profil { maks_boyut: 0, ..Profil::default() };
        assert_eq!(sinirsiz.otomatik_bit_hizi_mbps(), 16);
    }
}
