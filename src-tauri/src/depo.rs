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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kodek {
    /// WebKitGTK's WebCodecs VideoDecoder supports H.264 (and AV1) but not H.265, so H.264 is the default.
    /// WebKitGTK'nin WebCodecs VideoDecoder'ı H.264 (ve AV1) destekler ama H.265 desteklemez; varsayılan H.264.
    #[default]
    H264,
    H265,
    Av1,
}

impl Kodek {
    /// The value scrcpy's `--video-codec` expects. / scrcpy'nin `--video-codec` için beklediği değer.
    pub fn arguman(self) -> &'static str {
        match self {
            Kodek::H264 => "h264",
            Kodek::H265 => "h265",
            Kodek::Av1 => "av1",
        }
    }
}

/// Mirroring settings of one phone. / Bir telefonun yansıtma ayarları.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Profil {
    /// Longest side in pixels; 0 = no limit. / En uzun kenar (piksel); 0 = sınırsız.
    pub maks_boyut: u32,
    pub fps: u32,
    /// Mbit/s
    pub bit_hizi: u32,
    pub kodek: Kodek,
    pub ses: bool,
    pub ekrani_kapat: bool,
    pub uyanik_tut: bool,
    pub dokunuslar: bool,
    pub hep_ustte: bool,
    pub kayit: bool,
    /// Whether the user has dismissed the Turkish physical-keyboard layout hint for this phone.
    /// Why a stored flag instead of detection: Android does not expose the chosen UHID keyboard layout reliably over
    /// adb (`dumpsys input` always reports `<not set>`), so we keep showing the hint until the user confirms.
    /// Kullanıcının bu telefon için Türkçe fiziksel klavye düzeni ipucunu kapatıp kapatmadığı.
    /// Neden algılama yerine kayıtlı bayrak: Android seçili UHID klavye düzenini adb üzerinden güvenilir biçimde
    /// vermez (`dumpsys input` her zaman `<not set>` bildirir), bu yüzden kullanıcı onaylayana kadar ipucunu gösteririz.
    pub klavye_ayarlandi: bool,
}

impl Default for Profil {
    fn default() -> Self {
        Self {
            maks_boyut: 1920,
            fps: 60,
            bit_hizi: 8,
            kodek: Kodek::H264,
            ses: true,
            ekrani_kapat: true,
            uyanik_tut: true,
            dokunuslar: false,
            hep_ustte: false,
            kayit: false,
            klavye_ayarlandi: false,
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
