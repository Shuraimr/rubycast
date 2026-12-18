//! rubycast: finds Android phones on the local network (adb wireless debugging over mDNS), pairs them
//! (QR / 6-digit code / IP), connects and mirrors their screen with scrcpy.
//! rubycast: yerel ağdaki Android telefonları bulur (mDNS üzerinden adb kablosuz hata ayıklama), eşleştirir
//! (QR / 6 haneli kod / IP), bağlanır ve ekranını scrcpy ile yansıtır.
//!
//! Modules / Modüller:
//! - `adb`        the single adb binary and helpers around it / tek adb ikilisi ve yardımcıları
//! - `tarama`     mDNS + `adb devices` → one device list / mDNS + `adb devices` → tek cihaz listesi
//! - `eslestirme` QR, code and IP pairing / QR, kod ve IP ile eşleştirme
//! - `akis`       in-app scrcpy-server H.264 stream + control socket / uygulama içi scrcpy-server akışı + kontrol
//! - `kamera`     webcam mode (v4l2loopback + PipeWire mic + preview) / web kamerası kipi (v4l2loopback + mikrofon)
//! - `yansitma`   external scrcpy window fallback & audio helper / dış scrcpy penceresi ve ses yardımcısı
//! - `depo`       ~/.config/rubycast/ayarlar.json
//! - `komutlar`   the commands the web view calls / web görünümünün çağırdığı komutlar

mod adb;
mod akis;
mod depo;
mod eslestirme;
mod kamera;
mod komutlar;
mod ortam;
mod tarama;
mod yansitma;

use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};

use serde::ser::{SerializeStruct, Serializer};

/// Every error a command can return. It goes to the web view as `{ kod, mesaj }`: `kod` is a stable key the UI looks
/// up in `src/lib/metin/tr.ts` (UI text lives only there, and an English file will come later); `mesaj` is the same
/// Turkish sentence as a fallback and for the logs.
/// Bir komutun döndürebileceği bütün hatalar. Web görünümüne `{ kod, mesaj }` olarak gider: `kod` arayüzün
/// `src/lib/metin/tr.ts` içinde aradığı sabit anahtardır (arayüz metni yalnızca orada durur, ileride İngilizcesi gelecek);
/// `mesaj` aynı Türkçe cümledir, yedek olarak ve günlükler için.
#[derive(Debug, thiserror::Error)]
pub enum Hata {
    #[error("adb bulunamadı")]
    AdbYok,
    #[error("scrcpy bulunamadı")]
    ScrcpyYok,
    #[error("Telefon zamanında yanıt vermedi")]
    ZamanAsimi,
    #[error("Kod yanlış ya da süresi doldu")]
    KodYanlis,
    #[error("Telefon aynı ağda görünmüyor")]
    AgdaYok,
    #[error("Telefona bağlanılamadı")]
    Baglanamadi,
    #[error("Bu bilgisayar telefonla eşleşmemiş; önce eşleştir")]
    Eslesmemis,
    #[error("Telefonda hata ayıklama iznini onayla")]
    Yetkisiz,
    #[error("Telefonda “Eşleştirme koduyla cihaz eşleştir”e dokun")]
    EslestirmePortuYok,
    #[error("Eşleşti ama telefonun bağlantı portu bulunamadı")]
    BaglantiPortuYok,
    #[error("Cihaz bulunamadı")]
    CihazYok,
    #[error("Cihaz bağlı değil")]
    CihazHazirDegil,
    #[error("Adres geçersiz")]
    AdresGecersiz,
    #[error("Bu cihaz zaten yansıtılıyor")]
    ZatenYansitiliyor,
    #[error("Bu cihaz şu an kamera olarak kullanılıyor")]
    Kamerada,
    #[error("Sanal kamera sürücüsü bulunamadı")]
    SurucuYok,
    #[error("Dosya bulunamadı")]
    DosyaYok,
    #[error("Ekran görüntüsü alınamadı")]
    EkranGoruntusu,
    #[error("Dosya yazılamadı: {0}")]
    Dosya(String),
    #[error("Ayarlar kaydedilemedi: {0}")]
    Kayit(String),
    #[error("adb hatası: {0}")]
    Adb(String),
    #[error("scrcpy başlatılamadı: {0}")]
    Scrcpy(String),
    #[error("Beklenmeyen hata: {0}")]
    Ic(String),
}

impl Hata {
    /// Stable key for the UI text table. / Arayüz metin tablosu için sabit anahtar.
    fn kod(&self) -> &'static str {
        match self {
            Hata::AdbYok => "adbYok",
            Hata::ScrcpyYok => "scrcpyYok",
            Hata::ZamanAsimi => "zamanAsimi",
            Hata::KodYanlis => "kodYanlis",
            Hata::AgdaYok => "agdaYok",
            Hata::Baglanamadi => "baglanamadi",
            Hata::Eslesmemis => "eslesmemis",
            Hata::Yetkisiz => "yetkisiz",
            Hata::EslestirmePortuYok => "eslestirmePortuYok",
            Hata::BaglantiPortuYok => "baglantiPortuYok",
            Hata::CihazYok => "cihazYok",
            Hata::CihazHazirDegil => "cihazHazirDegil",
            Hata::AdresGecersiz => "adresGecersiz",
            Hata::ZatenYansitiliyor => "zatenYansitiliyor",
            Hata::Kamerada => "kamerada",
            Hata::SurucuYok => "surucuYok",
            Hata::DosyaYok => "dosyaYok",
            Hata::EkranGoruntusu => "ekranGoruntusu",
            Hata::Dosya(_) => "dosya",
            Hata::Kayit(_) => "kayit",
            Hata::Adb(_) => "adb",
            Hata::Scrcpy(_) => "scrcpy",
            Hata::Ic(_) => "ic",
        }
    }
}

impl serde::Serialize for Hata {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut yapi = s.serialize_struct("Hata", 2)?;
        yapi.serialize_field("kod", self.kod())?;
        yapi.serialize_field("mesaj", &self.to_string())?;
        yapi.end()
    }
}

/// Locks a std mutex and ignores poisoning: a panic in one task must not freeze the whole app.
/// Never hold the guard across an `.await` (it is not `Send`, and it would block other threads).
/// Bir std kilidini alır, zehirlenmeyi yok sayar: bir görevdeki panik bütün uygulamayı dondurmamalı.
/// Kilidi asla bir `.await` boyunca tutma (`Send` değildir, ayrıca diğer iş parçacıklarını bekletir).
pub(crate) fn kilitle<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Shared app state, one instance behind an `Arc` (Tauri state + background tasks).
/// Paylaşılan uygulama durumu; tek örnek, bir `Arc` arkasında (Tauri durumu + arka plan görevleri).
pub struct Uygulama {
    pub depo: depo::Depo,
    pub tarama: tarama::Tarama,
    pub eslestirme: eslestirme::Eslestirme,
    pub akis: akis::Akis,
    pub kamera: kamera::Kamera,
    pub yansitma: yansitma::Yansitma,
}

impl Uygulama {
    /// The one adb we use, resolved fresh from the settings each time (the user may change the path while running).
    /// Kullandığımız tek adb; her seferinde ayarlardan yeniden çözülür (kullanıcı yolu çalışırken değiştirebilir).
    pub fn adb(&self) -> Result<adb::Adb, Hata> {
        let ayarlar = self.depo.ayarlar();
        adb::Adb::coz(ayarlar.adb_yolu.as_deref()).ok_or(Hata::AdbYok)
    }

    pub fn scrcpy_yolu(&self) -> Result<PathBuf, Hata> {
        let ayarlar = self.depo.ayarlar();
        adb::arac_bul(ayarlar.scrcpy_yolu.as_deref(), "scrcpy").ok_or(Hata::ScrcpyYok)
    }
}

pub fn run() {
    let uygulama = Arc::new(Uygulama {
        depo: depo::Depo::yukle(),
        tarama: tarama::Tarama::default(),
        eslestirme: eslestirme::Eslestirme::default(),
        akis: akis::Akis::default(),
        kamera: kamera::Kamera::default(),
        yansitma: yansitma::Yansitma::default(),
    });
    let kurulum = uygulama.clone();
    let kapanis = uygulama.clone();

    tauri::Builder::default()
        .manage(uygulama)
        .setup(move |app| {
            tarama::baslat(app.handle().clone(), kurulum);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            komutlar::cihazlari_al,
            komutlar::cihaz_bilgisi,
            komutlar::profil_al,
            komutlar::profil_kaydet,
            komutlar::ayarlar_al,
            komutlar::ayarlar_kaydet,
            komutlar::qr_baslat,
            komutlar::qr_durdur,
            komutlar::eslestir_kod,
            komutlar::elle_baglan,
            komutlar::baglan,
            komutlar::akis_baslat,
            komutlar::akis_kanali_ayir,
            komutlar::akis_durumu_al,
            komutlar::dokunma_gonder,
            komutlar::kaydirma_gonder,
            komutlar::akis_tus_gonder,
            komutlar::geri_veya_ekran_ac,
            komutlar::klavye_raporu_gonder,
            komutlar::tam_ekran_ayarla,
            komutlar::yansit,
            komutlar::yansitmayi_durdur,
            komutlar::ekran_goruntusu,
            komutlar::klavye_ayari_ac,
            komutlar::araclari_denetle,
            komutlar::kamera_surucu_denetle,
            komutlar::kamera_baslat,
            komutlar::kamera_durdur,
            komutlar::kamera_durumu_al,
            komutlar::kamera_onizleme_bagla,
            komutlar::kamera_onizleme_ayir,
            komutlar::kamera_cevir,
            komutlar::kamera_fener_ayarla,
            komutlar::kamera_mikrofon_ayarla,
            komutlar::kamera_yakinlastir,
        ])
        .build(tauri::generate_context!())
        .expect("rubycast başlatılamadı")
        .run(move |_app, olay| {
            if let tauri::RunEvent::Exit = olay {
                // Stop every in-app mirror, webcam, virtual mic and external scrcpy window before exit.
                // Çıkmadan önce bütün uygulama içi yansıtma, kamera, sanal mikrofon ve dış scrcpy pencerelerini kapat.
                let akis_vardi = kapanis.akis.hepsini_durdur();
                let kamera_vardi = kapanis.kamera.hepsini_durdur();
                let dis_vardi = kapanis.yansitma.hepsini_durdur();
                if akis_vardi || kamera_vardi || dis_vardi {
                    std::thread::sleep(std::time::Duration::from_millis(500));
                }
                kapanis.akis.cikis_forward_temizle();
                kapanis.kamera.cikis_temizle();
                kapanis.depo.kaydet();
            }
        });
}
