//! Tauri commands the web view calls. / Web görünümünün çağırdığı Tauri komutları.
//!
//! Every command is a thin wrapper around the real modules (`tarama`, `eslestirme`, `yansitma`, `depo`, `adb`) so the
//! business logic stays testable without a Tauri runtime. Errors return `crate::Hata`, which serializes as
//! `{ kod, mesaj }` for the frontend text table.
//! Her komut gerçek modüllerin (`tarama`, `eslestirme`, `yansitma`, `depo`, `adb`) ince bir sarmalayıcısıdır; böylece
//! iş mantığı Tauri çalışma zamanı olmadan test edilebilir kalır. Hatalar `crate::Hata` döner; ön yüz metin tablosu
//! için `{ kod, mesaj }` olarak serileşir.

use std::sync::Arc;

use serde::Serialize;
use tauri::ipc::{Channel, Response};
use tauri::{AppHandle, State, WebviewWindow};

use crate::adb::{self, CihazBilgisi};
use crate::akis;
use crate::depo::{Ayarlar, KameraAyar, Profil};
use crate::eslestirme::{self, QrYaniti};
use crate::kamera::{self, KameraDurumuOlayi};
use crate::tarama::{self, Cihaz, CihazDurumu};
use crate::{yansitma, Hata, Uygulama};

/// Snapshot of an active in-app mirroring session so the UI restores video dimensions when re-opening the view.
/// Etkin uygulama içi yansıtma oturumunun özeti; görünüm yeniden açıldığında video boyutunu geri yükler.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AkisOzet {
    pub etkin: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub genislik: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub yukseklik: Option<u32>,
}

/// Availability and version of one external tool (`adb` or `scrcpy`).
/// Bir dış aracın (`adb` ya da `scrcpy`) bulunurluğu ve sürümü.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AracBilgisi {
    pub bulundu: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub yol: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub surum: Option<String>,
}

/// Result of `araclari_denetle`: whether adb, scrcpy and mDNS are ready.
/// `araclari_denetle` sonucu: adb, scrcpy ve mDNS hazır mı.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AracDurumu {
    pub adb: AracBilgisi,
    pub scrcpy: AracBilgisi,
    pub mdns: bool,
}

/// Returns the adb serial of a connected, authorized device (ready, mirroring, or in webcam mode).
/// Bağlı ve yetkili bir cihazın adb serisini döndürür (hazır, yansıtılıyor ya da kamerada).
fn hazir_seri(uyg: &Uygulama, kimlik: &str) -> Result<String, Hata> {
    let cihaz = uyg.tarama.cihaz(kimlik).ok_or(Hata::CihazYok)?;
    match cihaz.durum {
        CihazDurumu::Hazir | CihazDurumu::Yansitiliyor | CihazDurumu::Kamerada => {
            cihaz.seri.ok_or(Hata::CihazHazirDegil)
        }
        CihazDurumu::Yetkisiz => Err(Hata::Yetkisiz),
        _ => Err(Hata::CihazHazirDegil),
    }
}

/// Triggers an immediate scan (adb + mDNS merge) and returns the current device list.
/// Used both on initial load and by the Refresh button so the list updates right away.
/// Hemen bir tarama (adb + mDNS birleştirmesi) yapar ve güncel cihaz listesini döndürür.
/// Hem ilk açılışta hem Yenile düğmesinde kullanılır; liste beklemeden güncellenir.
#[tauri::command]
pub async fn cihazlari_al(app: AppHandle, uyg: State<'_, Arc<Uygulama>>) -> Result<Vec<Cihaz>, Hata> {
    Ok(tarama::yenile(&app, uyg.inner()).await)
}

/// Fetches model, manufacturer, Android version, battery and screen size for the selected phone.
/// Seçili telefonun model, üretici, Android sürümü, pil ve ekran boyutunu çeker.
#[tauri::command]
pub async fn cihaz_bilgisi(uyg: State<'_, Arc<Uygulama>>, kimlik: String) -> Result<CihazBilgisi, Hata> {
    let seri = hazir_seri(uyg.inner(), &kimlik)?;
    let adb = uyg.adb()?;
    adb.bilgi(&seri).await
}

/// Loads a device's saved mirroring profile (or defaults if never customized).
/// Bir cihazın kayıtlı yansıtma profilini (hiç özelleştirilmediyse varsayılanları) yükler.
#[tauri::command]
pub fn profil_al(uyg: State<'_, Arc<Uygulama>>, kimlik: String) -> Profil {
    uyg.depo.profil(&kimlik)
}

/// Saves a device's mirroring profile immediately to `~/.config/rubycast/ayarlar.json`.
/// Bir cihazın yansıtma profilini anında `~/.config/rubycast/ayarlar.json` içine kaydeder.
#[tauri::command]
pub fn profil_kaydet(uyg: State<'_, Arc<Uygulama>>, kimlik: String, profil: Profil) -> Result<(), Hata> {
    uyg.depo.profil_kaydet(&kimlik, profil.clone())?;
    // A running in-app session picks up audio / screen-off changes right away.
    // Çalışan bir uygulama içi oturum ses / ekranı kapat değişikliklerini hemen uygular.
    uyg.akis.profil_degisti(&kimlik, &profil);
    Ok(())
}

/// Loads global application settings. / Genel uygulama ayarlarını yükler.
#[tauri::command]
pub fn ayarlar_al(uyg: State<'_, Arc<Uygulama>>) -> Ayarlar {
    uyg.depo.ayarlar()
}

/// Saves global application settings. Empty path strings are normalized to `None` so PATH lookup works again,
/// and the scanner is woken up in case the adb path or auto-connect setting changed.
/// Genel uygulama ayarlarını kaydeder. Boş yol metinleri `None`a çevrilir (PATH araması yeniden çalışsın diye)
/// ve adb yolu ya da otomatik bağlanma değiştiyse tarayıcı uyandırılır.
#[tauri::command]
pub fn ayarlar_kaydet(uyg: State<'_, Arc<Uygulama>>, mut ayarlar: Ayarlar) -> Result<(), Hata> {
    ayarlar.adb_yolu = ayarlar.adb_yolu.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    ayarlar.scrcpy_yolu = ayarlar.scrcpy_yolu.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    uyg.depo.ayarlar_kaydet(ayarlar)?;
    uyg.tarama.uyandir();
    Ok(())
}

/// Starts or renews a QR pairing session and returns the SVG + expiry timestamp.
/// Bir QR eşleştirme oturumu başlatır (ya da yeniler) ve SVG ile bitiş zamanını döndürür.
#[tauri::command]
pub fn qr_baslat(app: AppHandle, uyg: State<'_, Arc<Uygulama>>) -> Result<QrYaniti, Hata> {
    eslestirme::qr_baslat(&app, uyg.inner())
}

/// Cancels the active QR pairing session when the card closes or switches tabs.
/// Kart kapanınca ya da sekme değişince etkin QR eşleştirme oturumunu iptal eder.
#[tauri::command]
pub fn qr_durdur(uyg: State<'_, Arc<Uygulama>>) {
    eslestirme::qr_durdur(uyg.inner());
}

/// Pairs a phone using the 6-digit code shown on its screen, then connects to it. Returns the device ID.
/// Telefonun ekranındaki 6 haneli kodla eşleştirir, ardından bağlanır. Cihaz kimliğini döndürür.
#[tauri::command]
pub async fn eslestir_kod(uyg: State<'_, Arc<Uygulama>>, kimlik: String, kod: String) -> Result<String, Hata> {
    eslestirme::eslestir_kod(uyg.inner(), &kimlik, &kod).await
}

/// Connects manually to an `ip:port` or `ip` (defaults to port 5555). Returns the device ID.
/// Bir `ip:port` ya da `ip` adresine (varsayılan port 5555) elle bağlanır. Cihaz kimliğini döndürür.
#[tauri::command]
pub async fn elle_baglan(uyg: State<'_, Arc<Uygulama>>, adres: String) -> Result<String, Hata> {
    eslestirme::elle_baglan(uyg.inner(), &adres).await
}

/// Reconnects to a known phone (from "Recently used" or when automatic connect is disabled).
/// Bilinen bir telefona yeniden bağlanır ("Son kullanılanlar"dan ya da otomatik bağlanma kapalıyken).
#[tauri::command]
pub async fn baglan(uyg: State<'_, Arc<Uygulama>>, kimlik: String) -> Result<(), Hata> {
    eslestirme::baglan(uyg.inner(), &kimlik).await
}

/// Starts in-app mirroring (or re-attaches a fresh video channel to an already-running background session).
/// Uygulama içi yansıtmayı başlatır (ya da arka planda süren bir oturuma yeni bir video kanalı bağlar).
#[tauri::command]
pub async fn akis_baslat(
    app: AppHandle,
    uyg: State<'_, Arc<Uygulama>>,
    kimlik: String,
    kanal: Channel<Response>,
) -> Result<(), Hata> {
    akis::baslat(app, uyg.inner().clone(), kimlik, kanal).await
}

/// Detaches the webview video channel while keeping the mirroring session alive in the background.
/// Yansıtma oturumunu arka planda sürdürerek web görünümü video kanalını ayırır.
#[tauri::command]
pub fn akis_kanali_ayir(uyg: State<'_, Arc<Uygulama>>, kimlik: String) {
    uyg.akis.kanali_ayir(&kimlik);
}

/// Returns current active state and video dimensions for an active in-app session.
/// Etkin bir uygulama içi oturumun durumunu ve video boyutunu döndürür.
#[tauri::command]
pub fn akis_durumu_al(uyg: State<'_, Arc<Uygulama>>, kimlik: String) -> AkisOzet {
    let boyut = uyg.akis.ekran_boyutu(&kimlik);
    AkisOzet {
        etkin: uyg.akis.etkin_mi(&kimlik),
        genislik: boyut.map(|(g, _)| g),
        yukseklik: boyut.map(|(_, y)| y),
    }
}

/// Sends a pointer touch event (`INJECT_TOUCH_EVENT`, type 2) in video pixel coordinates over the control socket.
/// Kontrol soketi üzerinden video piksel koordinatlarında dokunma olayı (`INJECT_TOUCH_EVENT`, tür 2) gönderir.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn dokunma_gonder(
    uyg: State<'_, Arc<Uygulama>>,
    kimlik: String,
    eylem: u8,
    x: i32,
    y: i32,
    basinc: u16,
    eylem_dugme: u32,
    dugmeler: u32,
) -> Result<(), Hata> {
    let (g, yk) = uyg.akis.ekran_boyutu(&kimlik).ok_or(Hata::CihazHazirDegil)?;
    let mesaj = akis::kodla_dokunma(
        eylem,
        x,
        y,
        g.min(u16::MAX as u32) as u16,
        yk.min(u16::MAX as u32) as u16,
        basinc,
        eylem_dugme,
        dugmeler,
    );
    uyg.akis.kontrol_gonder(&kimlik, mesaj)
}

/// Sends a scroll event (`INJECT_SCROLL_EVENT`, type 3) over the control socket.
/// Kontrol soketi üzerinden kaydırma olayı (`INJECT_SCROLL_EVENT`, tür 3) gönderir.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn kaydirma_gonder(
    uyg: State<'_, Arc<Uygulama>>,
    kimlik: String,
    x: i32,
    y: i32,
    hscroll: f32,
    vscroll: f32,
    dugmeler: u32,
) -> Result<(), Hata> {
    let (g, yk) = uyg.akis.ekran_boyutu(&kimlik).ok_or(Hata::CihazHazirDegil)?;
    let mesaj = akis::kodla_kaydirma(
        x,
        y,
        g.min(u16::MAX as u32) as u16,
        yk.min(u16::MAX as u32) as u16,
        hscroll,
        vscroll,
        dugmeler,
    );
    uyg.akis.kontrol_gonder(&kimlik, mesaj)
}

/// Sends a key down/up (`INJECT_KEYCODE`, type 0) over the control socket.
/// Kontrol soketi üzerinden tuş basma/bırakma (`INJECT_KEYCODE`, tür 0) gönderir.
#[tauri::command]
pub fn akis_tus_gonder(
    uyg: State<'_, Arc<Uygulama>>,
    kimlik: String,
    eylem: u8,
    tus_kodu: u32,
) -> Result<(), Hata> {
    uyg.akis.kontrol_gonder(&kimlik, akis::kodla_tus(eylem, tus_kodu, 0, 0))
}

/// Sends `BACK_OR_SCREEN_ON` (type 4) over the control socket (right-click & Back toolbar button).
/// Kontrol soketi üzerinden `BACK_OR_SCREEN_ON` (tür 4) gönderir (sağ tık ve Geri araç düğmesi).
#[tauri::command]
pub fn geri_veya_ekran_ac(uyg: State<'_, Arc<Uygulama>>, kimlik: String, eylem: u8) -> Result<(), Hata> {
    uyg.akis.kontrol_gonder(&kimlik, akis::kodla_geri_veya_ekran_ac(eylem))
}

/// Sends an 8-byte USB HID keyboard report (`UHID_INPUT`, type 13) over the control socket.
/// Kontrol soketi üzerinden 8 baytlık USB HID klavye raporu (`UHID_INPUT`, tür 13) gönderir.
#[tauri::command]
pub fn klavye_raporu_gonder(
    uyg: State<'_, Arc<Uygulama>>,
    kimlik: String,
    rapor: Vec<u8>,
) -> Result<(), Hata> {
    if rapor.len() != 8 {
        return Err(Hata::Ic("HID klavye raporu 8 bayt olmalıdır".to_string()));
    }
    uyg.akis.kontrol_gonder(&kimlik, akis::kodla_uhid_girdi(akis::UHID_KLAVYE_ID, &rapor))
}

/// Toggles Tauri window fullscreen mode without requiring extra frontend capability permissions.
/// Ek ön yüz yetki izinleri gerektirmeden Tauri penceresinin tam ekran kipini açıp kapatır.
#[tauri::command]
pub fn tam_ekran_ayarla(pencere: WebviewWindow, acik: bool) -> Result<(), Hata> {
    pencere.set_fullscreen(acik).map_err(|e| Hata::Ic(e.to_string()))
}

/// Starts mirroring a ready phone in an external scrcpy window (fallback when WebCodecs fails).
/// Hazır bir telefonu dış scrcpy penceresinde yansıtmaya başlar (WebCodecs başarısız olursa yedek).
#[tauri::command]
pub fn yansit(app: AppHandle, uyg: State<'_, Arc<Uygulama>>, kimlik: String) -> Result<(), Hata> {
    yansitma::baslat(app, uyg.inner().clone(), kimlik)
}

/// Stops any active mirroring session (in-app or external scrcpy) for a phone.
/// Bir telefonun etkin yansıtma oturumunu (uygulama içi veya dış scrcpy) durdurur.
#[tauri::command]
pub fn yansitmayi_durdur(uyg: State<'_, Arc<Uygulama>>, kimlik: String) {
    uyg.akis.durdur(&kimlik);
    uyg.yansitma.durdur(&kimlik);
}

/// Captures a PNG screenshot to `~/Resimler/rubycast/` (XDG Pictures/rubycast) and returns the saved path.
/// PNG ekran görüntüsü alıp `~/Resimler/rubycast/` (XDG Pictures/rubycast) altına kaydeder ve yolunu döndürür.
#[tauri::command]
pub async fn ekran_goruntusu(uyg: State<'_, Arc<Uygulama>>, kimlik: String) -> Result<String, Hata> {
    let seri = hazir_seri(uyg.inner(), &kimlik)?;
    let adb = uyg.adb()?;
    let yol = adb.ekran_goruntusu(&seri).await?;
    Ok(yol.display().to_string())
}

/// Checks `/sys/class/video4linux/*/name` for a `rubycast` virtual camera device and returns `/dev/videoN`.
/// `/sys/class/video4linux/*/name` içinde `rubycast` sanal kamera aygıtını arar ve `/dev/videoN` döner.
#[tauri::command]
pub fn kamera_surucu_denetle() -> Option<String> {
    kamera::surucu_denetle()
}

/// Starts webcam streaming for a ready phone into the `rubycast` v4l2loopback device and streams preview frames.
/// Hazır bir telefon için `rubycast` v4l2loopback aygıtına kamera akışını başlatır ve önizleme karelerini aktarır.
#[tauri::command]
pub async fn kamera_baslat(
    app: AppHandle,
    uyg: State<'_, Arc<Uygulama>>,
    kimlik: String,
    ayar: KameraAyar,
    kanal: Channel<Response>,
) -> Result<(), Hata> {
    kamera::baslat(app, uyg.inner().clone(), kimlik, ayar, kanal).await
}

/// Stops an active webcam session and unloads its virtual microphone modules.
/// Etkin bir web kamerası oturumunu durdurur ve sanal mikrofon modüllerini kaldırır.
#[tauri::command]
pub fn kamera_durdur(uyg: State<'_, Arc<Uygulama>>, kimlik: String) {
    uyg.kamera.durdur(&kimlik);
}

/// Returns the latest webcam status snapshot for a device, if active.
/// Etkinse bir cihazın son kamera durumu özetini döndürür.
#[tauri::command]
pub fn kamera_durumu_al(uyg: State<'_, Arc<Uygulama>>, kimlik: String) -> Option<KameraDurumuOlayi> {
    uyg.kamera.durum(&kimlik)
}

/// Re-attaches a fresh preview channel when the user re-selects an active webcam phone.
/// Kullanıcı kamerası açık bir telefonu yeniden seçtiğinde yeni önizleme kanalını bağlar.
#[tauri::command]
pub fn kamera_onizleme_bagla(uyg: State<'_, Arc<Uygulama>>, kimlik: String, kanal: Channel<Response>) {
    uyg.kamera.onizleme_bagla(&kimlik, kanal);
}

/// Detaches the preview channel while keeping the webcam stream running.
/// Kamera akışını sürdürerek önizleme kanalını ayırır.
#[tauri::command]
pub fn kamera_onizleme_ayir(uyg: State<'_, Arc<Uygulama>>, kimlik: String) {
    uyg.kamera.onizleme_ayir(&kimlik);
}

/// Flips between the phone's front and back camera while keeping the virtual camera alive.
/// Sanal kamerayı kapatmadan telefonun ön ve arka kamerası arasında geçiş yapar.
#[tauri::command]
pub fn kamera_cevir(app: AppHandle, uyg: State<'_, Arc<Uygulama>>, kimlik: String) -> Result<(), Hata> {
    uyg.kamera.cevir(&app, &kimlik)
}

/// Turns the phone camera torch on or off. / Telefon kamera fenerini açar veya kapatır.
#[tauri::command]
pub fn kamera_fener_ayarla(
    app: AppHandle,
    uyg: State<'_, Arc<Uygulama>>,
    kimlik: String,
    acik: bool,
) -> Result<(), Hata> {
    uyg.kamera.fener_ayarla(&app, &kimlik, acik)
}

/// Mutes or unmutes the virtual microphone (instant via `pactl`, or enables it mid-call).
/// Sanal mikrofonu susturur veya açar (`pactl` ile anında, ya da görüşmede açar).
#[tauri::command]
pub async fn kamera_mikrofon_ayarla(
    app: AppHandle,
    uyg: State<'_, Arc<Uygulama>>,
    kimlik: String,
    acik: bool,
) -> Result<(), Hata> {
    uyg.kamera.mikrofon_ayarla(&app, &kimlik, acik).await
}

/// Sets the camera zoom level (`1.0..=10.0`). / Kamera yakınlaştırma oranını (`1.0..=10.0`) ayarlar.
#[tauri::command]
pub fn kamera_yakinlastir(
    app: AppHandle,
    uyg: State<'_, Arc<Uygulama>>,
    kimlik: String,
    oran: f32,
) -> Result<(), Hata> {
    uyg.kamera.yakinlastir(&app, &kimlik, oran)
}

/// Opens Android's Physical Keyboard settings so the user can pick Turkish Q/F for our UHID keyboard ("rubycast").
/// Uses `OPEN_HARD_KEYBOARD_SETTINGS` (control message 15) when our in-app stream is active, falling back to
/// `am start` when mirroring externally.
/// Kullanıcının UHID klavyemiz ("rubycast") için Türkçe Q/F seçebilmesi amacıyla Android'in Fiziksel klavye
/// ayarlarını açar. Uygulama içi akışımız etkinken `OPEN_HARD_KEYBOARD_SETTINGS` (kontrol mesajı 15) kullanır;
/// dış yansıtmada `am start`'a düşer.
#[tauri::command]
pub async fn klavye_ayari_ac(uyg: State<'_, Arc<Uygulama>>, kimlik: String) -> Result<(), Hata> {
    if uyg.akis.etkin_mi(&kimlik) {
        return uyg.akis.kontrol_gonder(&kimlik, akis::kodla_klavye_ayari_ac());
    }
    let seri = hazir_seri(uyg.inner(), &kimlik)?;
    let adb = uyg.adb()?;
    adb.klavye_ayari_ac(&seri).await
}

/// Checks whether `adb` and `scrcpy` can be resolved (settings first, then PATH) and reads their versions.
/// `adb` ve `scrcpy`nin bulunup bulunmadığını (önce ayar, sonra PATH) denetler ve sürümlerini okur.
#[tauri::command]
pub async fn araclari_denetle(uyg: State<'_, Arc<Uygulama>>) -> Result<AracDurumu, Hata> {
    let ayarlar = uyg.depo.ayarlar();
    let adb_yolu = adb::arac_bul(ayarlar.adb_yolu.as_deref(), "adb");
    let scrcpy_yolu = adb::arac_bul(ayarlar.scrcpy_yolu.as_deref(), "scrcpy");

    let (adb_cikti, scrcpy_cikti) = tokio::join!(
        async {
            match &adb_yolu {
                Some(yol) => adb::arac_ciktisi(yol, &["--version"]).await,
                None => None,
            }
        },
        async {
            match &scrcpy_yolu {
                Some(yol) => adb::arac_ciktisi(yol, &["--version"]).await,
                None => None,
            }
        },
    );

    let adb_bilgi = AracBilgisi {
        bulundu: adb_yolu.is_some(),
        yol: adb_yolu.map(|y| y.display().to_string()),
        surum: adb_cikti.and_then(|m| ilk_satir_surumu(&m)),
    };
    let scrcpy_bilgi = AracBilgisi {
        bulundu: scrcpy_yolu.is_some(),
        yol: scrcpy_yolu.map(|y| y.display().to_string()),
        surum: scrcpy_cikti.and_then(|m| ilk_satir_surumu(&m)),
    };

    Ok(AracDurumu { adb: adb_bilgi, scrcpy: scrcpy_bilgi, mdns: uyg.tarama.mdns_calisiyor() })
}

/// Extracts a clean first-line version string (e.g. strips trailing `<https://…>` from `scrcpy --version`).
/// Temiz bir ilk satır sürüm metni çıkarır (ör. `scrcpy --version` sonundaki `<https://…>` kısmını atar).
fn ilk_satir_surumu(metin: &str) -> Option<String> {
    let satir = metin.lines().map(str::trim).find(|s| !s.is_empty())?;
    let temiz = satir.split('<').next().unwrap_or(satir).trim();
    (!temiz.is_empty()).then(|| temiz.to_string())
}
