//! Webcam mode: turns an Android 12+ phone into a Linux V4L2 camera ("rubycast") and virtual PipeWire/PulseAudio
//! microphone ("rubycast mikrofon") using `scrcpy --video-source=camera --v4l2-sink=<device>`.
//!
//! Web kamerası kipi: `scrcpy --video-source=camera --v4l2-sink=<aygıt>` kullanarak Android 12+ bir telefonu
//! Linux V4L2 kamerasına ("rubycast") ve sanal PipeWire/PulseAudio mikrofonuna ("rubycast mikrofon") dönüştürür.
//!
//! Why scrcpy CLI with restart for flip/torch/zoom instead of raw scrcpy-server:
//! - scrcpy itself decodes H.264 and writes directly to v4l2loopback (`--v4l2-sink`), avoiding a second decoder.
//! - scrcpy 5 exposes live camera torch/zoom control messages only inside its own SDL window (`input_manager.c`),
//!   not over a headless IPC interface; passing `--camera-torch` / `--camera-zoom=<n>` and restarting scrcpy keeps
//!   the v4l2loopback device open (last frame stays visible to Zoom/Discord/OBS) and supports exact zoom ratios.
//!
//! Neden ham scrcpy-server yerine çevir/fener/yakınlaştırma için scrcpy CLI yeniden başlatması:
//! - scrcpy H.264'ü kendisi çözüp doğrudan v4l2loopback'e (`--v4l2-sink`) yazar; ikinci bir çözücüye gerek kalmaz.
//! - scrcpy 5 canlı fener/yakınlaştırma kontrol mesajlarını yalnızca kendi SDL penceresi içinde (`input_manager.c`)
//!   tetikler, penceresiz bir IPC arayüzü sunmaz; `--camera-torch` / `--camera-zoom=<n>` ile scrcpy'yi yeniden
//!   başlatmak v4l2loopback aygıtını açık tutar (Zoom/Discord/OBS son kareyi görür) ve tam yakınlaştırma oranı verir.

use std::collections::{HashMap, HashSet};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::ipc::{Channel, InvokeResponseBody, Response};
use tauri::{AppHandle, Emitter};
use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};
use tokio::sync::mpsc;
use v4l::buffer::Type;
use v4l::io::mmap::Stream as MmapStream;
use v4l::io::traits::CaptureStream;
use v4l::video::Capture;
use v4l::Device;

use crate::adb::{self, Adb};
use crate::depo::{KameraAyar, KameraYonu};
use crate::tarama::CihazDurumu;
use crate::{kilitle, Hata, Uygulama};

/// Maximum reconnection attempts when the phone drops mid-call (2 s pause between attempts).
/// Görüşme sırasında telefon koparsa en fazla yeniden bağlanma denemesi (denemeler arası 2 sn).
pub const KAMERA_MAKS_DENEME: u32 = 5;
const YENIDEN_DENEME_ARALIGI: Duration = Duration::from_secs(2);
/// If scrcpy exits with an error sooner than this on the very first try, treat it as a startup error.
/// İlk denemede scrcpy bundan kısa sürede hatayla çıkarsa başlangıç hatası say.
const KISA_CALISMA: Duration = Duration::from_secs(3);
/// scrcpy's exit code for "device disconnected". / scrcpy'nin "cihaz bağlantısı koptu" çıkış kodu.
const SCRCPY_KOPTU: i32 = 2;
/// Target preview frame width (px) and minimum interval (~10 fps).
/// Hedef önizleme kare genişliği (px) ve en küçük aralık (~10 fps).
pub const ONIZLEME_GENISLIK: u32 = 368;
const ONIZLEME_ARALIK: Duration = Duration::from_millis(100);

/// Wait after a deliberate restart before scrcpy is started again. / Bilinçli yeniden başlatmadan sonra bekleme.
const KAMERA_BIRAKMA_SURESI: Duration = Duration::from_millis(2500);
/// Error text used when the phone camera is still held by another session.
/// Telefon kamerası hâlâ başka bir oturumdayken kullanılan hata metni.
const KAMERA_MESGUL: &str = "Telefon kamerası hâlâ önceki oturumda açık";
const MIK_SINK_ADI: &str = "rubycast_mik";
const MIK_KAYNAK_ADI: &str = "rubycast_mikrofon";

/// Payload of the `"kamera-durumu"` event emitted to the webview.
/// Web görünümüne gönderilen `"kamera-durumu"` olayının yükü.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KameraDurumuOlayi {
    pub kimlik: String,
    /// `"basliyor"` | `"acik"` | `"koptu"` | `"kapali"` | `"hata"`
    pub durum: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deneme: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maks_deneme: Option<u32>,
    pub ozet: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hata: Option<String>,
    pub onizleme_yok: bool,
    pub yon: KameraYonu,
    pub fener: bool,
    pub mikrofon: bool,
    pub yakinlastirma: f32,
}

/// Live parameters for a running webcam session (can be updated by quick controls).
/// Çalışan bir web kamerası oturumunun canlı ayarları (hızlı denetimlerle güncellenebilir).
#[derive(Debug, Clone, PartialEq)]
pub struct CanliAyar {
    pub yon: KameraYonu,
    pub boyut: String,
    pub fps: u32,
    /// Whether scrcpy was launched with `--audio-source=mic`. / scrcpy `--audio-source=mic` ile mi açıldı.
    pub mikrofon_acik: bool,
    /// Whether the virtual mic is currently unmuted (UI toggle state). / Sanal mikrofon şu an açık mı (arayüz durumu).
    pub mikrofon_etkin: bool,
    pub ekrani_kapat: bool,
    pub fener: bool,
    pub yakinlastirma: f32,
}

impl From<&KameraAyar> for CanliAyar {
    fn from(a: &KameraAyar) -> Self {
        Self {
            yon: a.yon,
            boyut: a.boyut.clone(),
            fps: a.fps,
            mikrofon_acik: a.mikrofon,
            mikrofon_etkin: a.mikrofon,
            ekrani_kapat: a.ekrani_kapat,
            fener: false,
            yakinlastirma: 1.0,
        }
    }
}

enum OturumKomutu {
    YenidenBaslat,
    Durdur,
}

struct KameraTutamaci {
    komut_tx: mpsc::UnboundedSender<OturumKomutu>,
    ayar: Mutex<CanliAyar>,
    son_durum: Mutex<KameraDurumuOlayi>,
    onizleme_kanali: Mutex<Option<Channel<Response>>>,
    onizleme_durdur: Arc<AtomicBool>,
    pactl_yolu: Option<PathBuf>,
    pactl_moduller: Mutex<Vec<u32>>,
}

impl KameraTutamaci {
    fn durum_yayinla(&self, app: &AppHandle, durum: KameraDurumuOlayi) {
        *kilitle(&self.son_durum) = durum.clone();
        let _ = app.emit("kamera-durumu", durum);
    }

    fn onizleme_yok_bildir(&self, app: &AppHandle) {
        let mut durum = kilitle(&self.son_durum);
        if !durum.onizleme_yok {
            durum.onizleme_yok = true;
            let kopya = durum.clone();
            drop(durum);
            let _ = app.emit("kamera-durumu", kopya);
        }
    }

    fn onizleme_gonder(&self, paket: Vec<u8>) {
        let kanal = kilitle(&self.onizleme_kanali).clone();
        if let Some(k) = kanal {
            let _ = k.send(Response::new(InvokeResponseBody::Raw(paket)));
        }
    }

    fn modulleri_temizle_senkron(&self) {
        let moduller: Vec<u32> = std::mem::take(&mut *kilitle(&self.pactl_moduller));
        if moduller.is_empty() {
            return;
        }
        if let Some(pactl) = &self.pactl_yolu {
            mikrofon_kaldir_senkron(pactl, &moduller);
        }
    }
}

/// Manages active webcam sessions (one per device ID; v4l2loopback typically has one `rubycast` sink).
/// Etkin web kamerası oturumlarını yönetir (cihaz kimliği başına bir tane; genelde tek `rubycast` çıkışı vardır).
#[derive(Default)]
pub struct Kamera {
    oturumlar: Mutex<HashMap<String, Arc<KameraTutamaci>>>,
}

impl Kamera {
    /// Device IDs currently streaming as a webcam. / Şu an web kamerası olarak akan cihaz kimlikleri.
    pub fn etkinler(&self) -> HashSet<String> {
        kilitle(&self.oturumlar).keys().cloned().collect()
    }

    /// Current status snapshot for one device, if active. / Etkinse bir cihazın güncel kamera durumu özeti.
    pub fn durum(&self, kimlik: &str) -> Option<KameraDurumuOlayi> {
        kilitle(&self.oturumlar).get(kimlik).map(|t| kilitle(&t.son_durum).clone())
    }

    /// Attaches a fresh webview preview channel to an active webcam session.
    /// Etkin bir web kamerası oturumuna yeni bir web görünümü önizleme kanalı bağlar.
    pub fn onizleme_bagla(&self, kimlik: &str, kanal: Channel<Response>) {
        if let Some(t) = kilitle(&self.oturumlar).get(kimlik).cloned() {
            *kilitle(&t.onizleme_kanali) = Some(kanal);
        }
    }

    /// Detaches the preview channel when switching to another phone in the list (camera keeps running).
    /// Listede başka telefona geçildiğinde önizleme kanalını ayırır (kamera akmaya devam eder).
    pub fn onizleme_ayir(&self, kimlik: &str) {
        if let Some(t) = kilitle(&self.oturumlar).get(kimlik).cloned() {
            *kilitle(&t.onizleme_kanali) = None;
        }
    }

    /// Flips between front and back camera (restarts scrcpy while keeping v4l2loopback open).
    /// Ön ve arka kamera arasında geçer (v4l2loopback açık kalırken scrcpy'yi yeniden başlatır).
    pub fn cevir(&self, app: &AppHandle, kimlik: &str) -> Result<(), Hata> {
        let t = self.tutamac(kimlik)?;
        let (yeni_yon, yeni_fener) = {
            let mut a = kilitle(&t.ayar);
            a.yon = a.yon.tersi();
            // Front camera usually has no LED torch, so turn torch off when switching to front.
            // Ön kamerada genelde flaş yoktur; ön kameraya geçerken feneri kapat.
            if a.yon == KameraYonu::Front {
                a.fener = false;
            }
            (a.yon, a.fener)
        };
        self.durum_alanlarini_guncelle(app, &t, |d| {
            d.yon = yeni_yon;
            d.fener = yeni_fener;
        });
        let _ = t.komut_tx.send(OturumKomutu::YenidenBaslat);
        Ok(())
    }

    /// Toggles the phone camera torch (`--camera-torch`). / Telefon kamera fenerini açıp kapatır.
    pub fn fener_ayarla(&self, app: &AppHandle, kimlik: &str, acik: bool) -> Result<(), Hata> {
        let t = self.tutamac(kimlik)?;
        {
            let mut a = kilitle(&t.ayar);
            if a.fener == acik {
                return Ok(());
            }
            a.fener = acik;
        }
        self.durum_alanlarini_guncelle(app, &t, |d| {
            d.fener = acik;
        });
        let _ = t.komut_tx.send(OturumKomutu::YenidenBaslat);
        Ok(())
    }

    /// Updates zoom ratio (`1.0..=10.0`) and restarts scrcpy with `--camera-zoom`.
    /// Yakınlaştırma oranını (`1.0..=10.0`) günceller ve scrcpy'yi `--camera-zoom` ile yeniden başlatır.
    pub fn yakinlastir(&self, app: &AppHandle, kimlik: &str, oran: f32) -> Result<(), Hata> {
        let t = self.tutamac(kimlik)?;
        let temiz = (oran.clamp(1.0, 10.0) * 10.0).round() / 10.0;
        {
            let mut a = kilitle(&t.ayar);
            if (a.yakinlastirma - temiz).abs() < 0.05 {
                return Ok(());
            }
            a.yakinlastirma = temiz;
        }
        self.durum_alanlarini_guncelle(app, &t, |d| {
            d.yakinlastirma = temiz;
        });
        let _ = t.komut_tx.send(OturumKomutu::YenidenBaslat);
        Ok(())
    }

    /// Mutes/unmutes the virtual microphone live via `pactl` (instant, no video interruption); if the session
    /// was started with microphone disabled and the user turns it on mid-call, loads the modules and restarts scrcpy.
    /// Sanal mikrofonu `pactl` ile canlı olarak susturup açar (anında, görüntü kesilmez); oturum mikrofonsuz
    /// başlatıldıysa ve kullanıcı görüşmede açarsa modülleri yükleyip scrcpy'yi yeniden başlatır.
    pub async fn mikrofon_ayarla(&self, app: &AppHandle, kimlik: &str, acik: bool) -> Result<(), Hata> {
        let t = self.tutamac(kimlik)?;
        let yeniden_baslat_gerekli = {
            let mut a = kilitle(&t.ayar);
            a.mikrofon_etkin = acik;
            if acik && !a.mikrofon_acik {
                a.mikrofon_acik = true;
                true
            } else {
                false
            }
        };

        if yeniden_baslat_gerekli {
            if let Some(pactl) = &t.pactl_yolu {
                let yeni_moduller = mikrofon_kur(pactl).await;
                kilitle(&t.pactl_moduller).extend(yeni_moduller);
            }
            let _ = t.komut_tx.send(OturumKomutu::YenidenBaslat);
        } else if let Some(pactl) = &t.pactl_yolu {
            mikrofon_sustur(pactl, !acik).await;
        }

        self.durum_alanlarini_guncelle(app, &t, |d| {
            d.mikrofon = acik;
        });
        Ok(())
    }

    /// Stops one active webcam session. / Etkin bir web kamerası oturumunu durdurur.
    pub fn durdur(&self, kimlik: &str) -> bool {
        match kilitle(&self.oturumlar).get(kimlik).cloned() {
            Some(t) => {
                t.onizleme_durdur.store(true, Ordering::Relaxed);
                let _ = t.komut_tx.send(OturumKomutu::Durdur);
                true
            }
            None => false,
        }
    }

    /// Stops every active webcam session; returns `true` if any was running.
    /// Bütün etkin web kamerası oturumlarını durdurur; çalışan varsa `true` döner.
    pub fn hepsini_durdur(&self) -> bool {
        let liste: Vec<Arc<KameraTutamaci>> = kilitle(&self.oturumlar).values().cloned().collect();
        for t in &liste {
            t.onizleme_durdur.store(true, Ordering::Relaxed);
            let _ = t.komut_tx.send(OturumKomutu::Durdur);
        }
        !liste.is_empty()
    }

    /// Synchronous best-effort cleanup of virtual PipeWire/PulseAudio microphone modules before app exit.
    /// Uygulama kapanmadan önce sanal PipeWire/PulseAudio mikrofon modüllerinin eşzamanlı son temizliği.
    pub fn cikis_temizle(&self) {
        let liste: Vec<Arc<KameraTutamaci>> = kilitle(&self.oturumlar).values().cloned().collect();
        for t in liste {
            t.onizleme_durdur.store(true, Ordering::Relaxed);
            t.modulleri_temizle_senkron();
        }
    }

    fn tutamac(&self, kimlik: &str) -> Result<Arc<KameraTutamaci>, Hata> {
        kilitle(&self.oturumlar).get(kimlik).cloned().ok_or(Hata::CihazHazirDegil)
    }

    fn durum_alanlarini_guncelle<F: FnOnce(&mut KameraDurumuOlayi)>(&self, app: &AppHandle, t: &KameraTutamaci, f: F) {
        let guncel = {
            let mut d = kilitle(&t.son_durum);
            f(&mut d);
            d.clone()
        };
        let _ = app.emit("kamera-durumu", guncel);
    }
}

/// Checks `/sys/class/video4linux/*/name` for a v4l2loopback device labeled with `"rubycast"` and returns `/dev/videoN`.
/// `/sys/class/video4linux/*/name` içinde `"rubycast"` geçen bir v4l2loopback aygıtı arar ve `/dev/videoN` döner.
pub fn surucu_denetle() -> Option<String> {
    v4l2_aygit_bul(Path::new("/sys/class/video4linux"), true)
}

/// Matches a V4L2 device's sysfs `name` file against `"rubycast"` (case-insensitive).
/// Bir V4L2 aygıtının sysfs `name` dosyasını `"rubycast"` ile eşleştirir (büyük/küçük harf duyarsız).
pub fn v4l2_adi_eslesir_mi(ad: &str) -> bool {
    ad.trim().to_ascii_lowercase().contains("rubycast")
}

/// Scans `sysfs_kok` (normally `/sys/class/video4linux`) for the first entry whose `name` matches `rubycast`.
/// Split out with `dev_kontrol` so unit tests can verify matching against a temporary directory.
/// `sysfs_kok` (normalde `/sys/class/video4linux`) altında `name` dosyası `rubycast` içeren ilk girdiyi bulur.
/// Birim testlerinin geçici klasörle doğrulayabilmesi için `dev_kontrol` parametresiyle ayrıldı.
fn v4l2_aygit_bul(sysfs_kok: &Path, dev_kontrol: bool) -> Option<String> {
    let mut girdiler: Vec<String> = std::fs::read_dir(sysfs_kok)
        .ok()?
        .filter_map(|e| e.ok())
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    // Sort by numeric suffix (`video2` before `video10`) for deterministic selection.
    // Kararlı seçim için sayısal eke göre sırala (`video2`, `video10`'dan önce).
    girdiler.sort_by_key(|ad| {
        let num = ad.strip_prefix("video").and_then(|s| s.parse::<u32>().ok()).unwrap_or(u32::MAX);
        (num, ad.clone())
    });

    for ad in girdiler {
        let isim_yolu = sysfs_kok.join(&ad).join("name");
        let Ok(icerik) = std::fs::read_to_string(isim_yolu) else { continue };
        if v4l2_adi_eslesir_mi(&icerik) {
            let aygit = format!("/dev/{ad}");
            if !dev_kontrol || Path::new(&aygit).exists() {
                return Some(aygit);
            }
        }
    }
    None
}

/// Formats `"1280x720"` + `30` -> `"1280×720 · 30 fps"`.
/// `"1280x720"` + `30` -> `"1280×720 · 30 fps"` biçimine çevirir.
pub fn kamera_ozet_metni(boyut: &str, fps: u32) -> String {
    let guzel = boyut.replace('x', "×");
    format!("{guzel} · {fps} fps")
}

/// Builds the argument array for `scrcpy` camera streaming into a V4L2 loopback sink (no shell).
/// Note: we use `--no-window --no-video-playback` (NOT `--no-playback`) because `--no-playback` also disables
/// audio playback, which would silence `--audio-source=mic` into `PULSE_SINK=rubycast_mik`.
///
/// Bir V4L2 loopback çıkışına kamera akışı için `scrcpy` argüman dizisini üretir (kabuk yok).
/// Not: `--no-playback` yerine `--no-window --no-video-playback` kullanılır; çünkü `--no-playback` ses çalmayı da
/// kapatır ve `--audio-source=mic`'in `PULSE_SINK=rubycast_mik`'e akmasını engeller.
pub fn scrcpy_argumanlari(seri: &str, aygit: &str, ayar: &CanliAyar) -> Vec<String> {
    let mut args: Vec<String> = vec![
        "-s".into(),
        seri.into(),
        "--video-source=camera".into(),
        format!("--camera-facing={}", ayar.yon.arguman()),
        format!("--camera-size={}", ayar.boyut),
        format!("--camera-fps={}", ayar.fps),
        format!("--v4l2-sink={aygit}"),
        "--no-window".into(),
        "--no-video-playback".into(),
    ];
    if ayar.mikrofon_acik {
        args.push("--audio-source=mic".into());
    } else {
        args.push("--no-audio".into());
    }
    // No `--turn-screen-off` here: with `--video-source=camera` scrcpy 5.0.1's server crashes on it
    // ("Unexpected message type: 10", tested on a Redmi Note 14). The screen is put to sleep with an adb key
    // event after start instead (`baslangic_sonrasi`); the camera keeps streaming with the screen off.
    // Burada `--turn-screen-off` yok: `--video-source=camera` ile scrcpy 5.0.1 sunucusu bununla çöküyor
    // ("Unexpected message type: 10", Redmi Note 14'te denendi). Ekran başlangıçtan sonra adb tuş olayıyla
    // uyutulur (`baslangic_sonrasi`); ekran kapalıyken de kamera akmayı sürdürür.
    if ayar.fener {
        args.push("--camera-torch".into());
    }
    if ayar.yakinlastirma > 1.05 {
        args.push(format!("--camera-zoom={:.1}", ayar.yakinlastirma.clamp(1.0, 10.0)));
    }
    args
}

/// Starts a webcam session for a ready phone and streams low-fps preview frames to `kanal`.
/// Hazır bir telefon için web kamerası oturumu başlatır ve düşük fps önizleme karelerini `kanal`'a aktarır.
pub async fn baslat(
    app: AppHandle,
    uyg: Arc<Uygulama>,
    kimlik: String,
    ayar: KameraAyar,
    kanal: Channel<Response>,
) -> Result<(), Hata> {
    if uyg.kamera.etkinler().contains(&kimlik) {
        uyg.kamera.onizleme_bagla(&kimlik, kanal);
        return Ok(());
    }

    let aygit = surucu_denetle().ok_or(Hata::SurucuYok)?;
    let cihaz = uyg.tarama.cihaz(&kimlik).ok_or(Hata::CihazYok)?;
    let seri = match cihaz.durum {
        CihazDurumu::Hazir => cihaz.seri.clone().ok_or(Hata::CihazHazirDegil)?,
        CihazDurumu::Yansitiliyor => return Err(Hata::ZatenYansitiliyor),
        CihazDurumu::Kamerada => return Err(Hata::Kamerada),
        CihazDurumu::Yetkisiz => return Err(Hata::Yetkisiz),
        _ => return Err(Hata::CihazHazirDegil),
    };
    let adb = uyg.adb()?;
    let scrcpy = uyg.scrcpy_yolu()?;
    let pactl_yolu = adb::arac_bul(None, "pactl");

    let canli = CanliAyar::from(&ayar);
    let ozet = kamera_ozet_metni(&canli.boyut, canli.fps);
    let ilk_durum = KameraDurumuOlayi {
        kimlik: kimlik.clone(),
        durum: "basliyor",
        deneme: None,
        maks_deneme: None,
        ozet,
        hata: None,
        onizleme_yok: false,
        yon: canli.yon,
        fener: canli.fener,
        mikrofon: canli.mikrofon_etkin,
        yakinlastirma: canli.yakinlastirma,
    };

    let (komut_tx, komut_rx) = mpsc::unbounded_channel();
    let tutamac = Arc::new(KameraTutamaci {
        komut_tx,
        ayar: Mutex::new(canli),
        son_durum: Mutex::new(ilk_durum.clone()),
        onizleme_kanali: Mutex::new(Some(kanal)),
        onizleme_durdur: Arc::new(AtomicBool::new(false)),
        pactl_yolu: pactl_yolu.clone(),
        pactl_moduller: Mutex::new(Vec::new()),
    });

    {
        let mut oturumlar = kilitle(&uyg.kamera.oturumlar);
        if oturumlar.contains_key(&kimlik) {
            return Err(Hata::Kamerada);
        }
        oturumlar.insert(kimlik.clone(), tutamac.clone());
    }
    tutamac.durum_yayinla(&app, ilk_durum);
    uyg.tarama.uyandir();

    // Load virtual PipeWire/PulseAudio microphone before starting scrcpy so `PULSE_SINK=rubycast_mik` exists.
    // `PULSE_SINK=rubycast_mik` hazır olsun diye scrcpy başlamadan önce sanal mikrofon modüllerini yükle.
    if ayar.mikrofon {
        if let Some(pactl) = &pactl_yolu {
            let moduller = mikrofon_kur(pactl).await;
            *kilitle(&tutamac.pactl_moduller) = moduller;
        }
    }

    tauri::async_runtime::spawn(oturum_dongusu(app, uyg, kimlik, seri, aygit, adb, scrcpy, tutamac, komut_rx));
    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn oturum_dongusu(
    app: AppHandle,
    uyg: Arc<Uygulama>,
    kimlik: String,
    seri: String,
    aygit: String,
    adb: Adb,
    scrcpy: PathBuf,
    tutamac: Arc<KameraTutamaci>,
    mut komut_rx: mpsc::UnboundedReceiver<OturumKomutu>,
) {
    // Spawn the low-fps v4l2 preview reader thread (retries opening `/dev/videoN` once scrcpy starts writing).
    // Düşük fps v4l2 önizleme okuyucu iş parçacığını başlat (scrcpy yazmaya başlayınca `/dev/videoN`'yi açar).
    let onizleme_app = app.clone();
    let onizleme_aygit = aygit.clone();
    let onizleme_tutamac = tutamac.clone();
    let _ = std::thread::Builder::new().name("kamera-onizleme".into()).spawn(move || {
        onizleme_dongusu(onizleme_app, onizleme_aygit, onizleme_tutamac);
    });

    let mut deneme: u32 = 0;
    let mut ilk_baglanti_oldu = false;

    let son_hata: Option<String> = loop {
        // Exit immediately if the user stopped the camera while `mikrofon_kur` was awaiting.
        // `mikrofon_kur` beklenirken kullanıcı durdurduysa hemen çık.
        if matches!(komut_rx.try_recv(), Ok(OturumKomutu::Durdur)) {
            break None;
        }
        let anlik_ayar = kilitle(&tutamac.ayar).clone();
        let ozet = kamera_ozet_metni(&anlik_ayar.boyut, anlik_ayar.fps);
        let baslangic = Instant::now();

        let (sonuc, kod, hata) =
            bir_kez_kamera(&app, &kimlik, &seri, &aygit, &adb, &scrcpy, &anlik_ayar, &tutamac, &mut komut_rx).await;

        match sonuc {
            CalismaSonucu::Durduruldu => break None,
            CalismaSonucu::YenidenBaslat => {
                // Deliberate restart (flip / torch / zoom / mic): keep virtual camera & mic alive, no retry counter.
                // Bilinçli yeniden başlatma (çevir / fener / yakınlaştırma / mikrofon): sanal kamera ve mikrofon açık kalır.
                // Give the phone-side server time to release the camera (measured: 1–2 s).
                // Telefondaki sunucuya kamerayı bırakması için zaman tanı (ölçüldü: 1–2 sn).
                tokio::time::sleep(KAMERA_BIRAKMA_SURESI).await;
                deneme = 0;
                continue;
            }
            CalismaSonucu::Cikti => {}
        }

        // A busy camera is retryable even on the very first start (the user stopped and started again quickly).
        // Kamera meşgulse ilk başlatmada bile yeniden denenir (kullanıcı durdurup hemen yeniden başlattı).
        let mesgul = hata.as_deref() == Some(KAMERA_MESGUL);
        let koptu =
            mesgul || ilk_baglanti_oldu || kod == Some(SCRCPY_KOPTU) || baslangic.elapsed() > KISA_CALISMA;
        if baslangic.elapsed() > KISA_CALISMA {
            ilk_baglanti_oldu = true;
            deneme = 0;
        }
        if !koptu || deneme >= KAMERA_MAKS_DENEME {
            break hata.or_else(|| Some("Kamera akışı sona erdi".to_string()));
        }

        deneme += 1;
        let mevcut_onizleme_yok = kilitle(&tutamac.son_durum).onizleme_yok;
        tutamac.durum_yayinla(
            &app,
            KameraDurumuOlayi {
                kimlik: kimlik.clone(),
                durum: "koptu",
                deneme: Some(deneme),
                maks_deneme: Some(KAMERA_MAKS_DENEME),
                ozet,
                hata: hata.clone(),
                onizleme_yok: mevcut_onizleme_yok,
                yon: anlik_ayar.yon,
                fener: anlik_ayar.fener,
                mikrofon: anlik_ayar.mikrofon_etkin,
                yakinlastirma: anlik_ayar.yakinlastirma,
            },
        );

        // Fixed 2-second wait between reconnection attempts while keeping the virtual camera alive.
        // Sanal kamera açık kalırken yeniden bağlanma denemeleri arasında 2 saniye bekle.
        let bekle = tokio::select! {
            _ = tokio::time::sleep(YENIDEN_DENEME_ARALIGI) => None,
            cmd = komut_rx.recv() => cmd,
        };
        match bekle {
            Some(OturumKomutu::Durdur) => break None,
            Some(OturumKomutu::YenidenBaslat) => {
                deneme = 0;
                continue;
            }
            None => {}
        }

        // For a Wi-Fi `ip:port` serial, nudge `adb connect` (NEVER `adb reconnect`).
        // Wi-Fi `ip:port` serisi için `adb connect` dene (ASLA `adb reconnect` değil).
        if let Ok(adres) = seri.parse::<SocketAddr>() {
            let _ = adb.baglan(&adres.ip().to_string(), adres.port()).await;
        }
    };

    tutamac.onizleme_durdur.store(true, Ordering::Relaxed);
    tutamac.modulleri_temizle_senkron();
    kilitle(&uyg.kamera.oturumlar).remove(&kimlik);

    let son_ayar = kilitle(&tutamac.ayar).clone();
    let ozet = kamera_ozet_metni(&son_ayar.boyut, son_ayar.fps);
    tutamac.durum_yayinla(
        &app,
        KameraDurumuOlayi {
            kimlik: kimlik.clone(),
            durum: if son_hata.is_some() { "hata" } else { "kapali" },
            deneme: None,
            maks_deneme: None,
            ozet,
            hata: son_hata,
            onizleme_yok: false,
            yon: son_ayar.yon,
            fener: false,
            mikrofon: son_ayar.mikrofon_etkin,
            yakinlastirma: 1.0,
        },
    );
    uyg.tarama.uyandir();
}

enum CalismaSonucu {
    Durduruldu,
    YenidenBaslat,
    Cikti,
}

#[allow(clippy::too_many_arguments)]
async fn bir_kez_kamera(
    app: &AppHandle,
    kimlik: &str,
    seri: &str,
    aygit: &str,
    adb: &Adb,
    scrcpy: &Path,
    ayar: &CanliAyar,
    tutamac: &Arc<KameraTutamaci>,
    komut_rx: &mut mpsc::UnboundedReceiver<OturumKomutu>,
) -> (CalismaSonucu, Option<i32>, Option<String>) {
    let args = scrcpy_argumanlari(seri, aygit, ayar);
    let mut cmd = crate::ortam::komut(scrcpy);
    cmd.args(&args)
        .env("ADB", adb.yol())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    if ayar.mikrofon_acik {
        cmd.env("PULSE_SINK", MIK_SINK_ADI);
    }

    // Listen for new playback streams *before* scrcpy starts, so its microphone stream is moved the moment it
    // appears (see `baslangic_sonrasi`).
    // Yeni çalma akışlarını scrcpy başlamadan *önce* dinlemeye başla; mikrofon akışı belirdiği anda taşınsın
    // (bkz. `baslangic_sonrasi`).
    let abone = match (&tutamac.pactl_yolu, ayar.mikrofon_acik) {
        (Some(pactl), true) => crate::ortam::komut(pactl)
            .arg("subscribe")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .spawn()
            .ok(),
        _ => None,
    };

    let mut cocuk = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            let mesaj = if e.kind() == std::io::ErrorKind::NotFound {
                "scrcpy bulunamadı".to_string()
            } else {
                e.to_string()
            };
            return (CalismaSonucu::Cikti, None, Some(mesaj));
        }
    };

    tauri::async_runtime::spawn(baslangic_sonrasi(
        adb.yol().to_path_buf(),
        seri.to_string(),
        cocuk.id(),
        ayar.ekrani_kapat,
        if ayar.mikrofon_acik { tutamac.pactl_yolu.clone() } else { None },
        abone,
    ));

    let (satir_tx, mut satir_rx) = mpsc::unbounded_channel::<String>();
    if let Some(akis) = cocuk.stdout.take() {
        satirlari_aktar(akis, satir_tx.clone());
    }
    if let Some(akis) = cocuk.stderr.take() {
        satirlari_aktar(akis, satir_tx.clone());
    }
    drop(satir_tx);

    let mut son_hata: Option<String> = None;
    let mut son_satir: Option<String> = None;
    let mut kamera_mesgul = false;
    let mut akis_acik = true;
    let mut acik_bildirildi = false;
    let acik_zamanlayici = tokio::time::sleep(Duration::from_millis(900));
    tokio::pin!(acik_zamanlayici);

    let ozet = kamera_ozet_metni(&ayar.boyut, ayar.fps);

    let (sonuc, cikis) = loop {
        tokio::select! {
            _ = &mut acik_zamanlayici, if !acik_bildirildi => {
                acik_bildirildi = true;
                let onizleme_yok = kilitle(&tutamac.son_durum).onizleme_yok;
                tutamac.durum_yayinla(
                    app,
                    KameraDurumuOlayi {
                        kimlik: kimlik.to_string(),
                        durum: "acik",
                        deneme: None,
                        maks_deneme: None,
                        ozet: ozet.clone(),
                        hata: None,
                        onizleme_yok,
                        yon: ayar.yon,
                        fener: ayar.fener,
                        mikrofon: ayar.mikrofon_etkin,
                        yakinlastirma: ayar.yakinlastirma,
                    },
                );
            }
            satir = satir_rx.recv(), if akis_acik => match satir {
                Some(s) => {
                    let t = s.trim();
                    if !t.is_empty() {
                        eprintln!("[kamera] {t}");
                        if kamera_mesgul_mu(t) {
                            kamera_mesgul = true;
                        }
                        if let Some(h) = t.strip_prefix("ERROR:") {
                            son_hata = Some(h.trim().to_string());
                        }
                        if !acik_bildirildi && (t.contains("v4l2") || t.contains("Texture:") || t.contains("Camera")) {
                            acik_bildirildi = true;
                            let onizleme_yok = kilitle(&tutamac.son_durum).onizleme_yok;
                            tutamac.durum_yayinla(
                                app,
                                KameraDurumuOlayi {
                                    kimlik: kimlik.to_string(),
                                    durum: "acik",
                                    deneme: None,
                                    maks_deneme: None,
                                    ozet: ozet.clone(),
                                    hata: None,
                                    onizleme_yok,
                                    yon: ayar.yon,
                                    fener: ayar.fener,
                                    mikrofon: ayar.mikrofon_etkin,
                                    yakinlastirma: ayar.yakinlastirma,
                                },
                            );
                        }
                        son_satir = Some(t.to_string());
                    }
                }
                None => akis_acik = false,
            },
            cikis = cocuk.wait() => break (CalismaSonucu::Cikti, cikis.ok()),
            komut = komut_rx.recv() => match komut {
                Some(OturumKomutu::YenidenBaslat) => {
                    let _ = cocuk.kill().await;
                    let _ = cocuk.wait().await;
                    break (CalismaSonucu::YenidenBaslat, None);
                }
                Some(OturumKomutu::Durdur) | None => {
                    let _ = cocuk.kill().await;
                    let _ = cocuk.wait().await;
                    break (CalismaSonucu::Durduruldu, None);
                }
            }
        }
    };

    while let Ok(Some(s)) = tokio::time::timeout(Duration::from_millis(200), satir_rx.recv()).await {
        let t = s.trim();
        if kamera_mesgul_mu(t) {
            kamera_mesgul = true;
        }
        if let Some(h) = t.strip_prefix("ERROR:") {
            son_hata = Some(h.trim().to_string());
        }
        if !t.is_empty() {
            son_satir = Some(t.to_string());
        }
    }

    let kod = cikis.and_then(|c| c.code());
    if kamera_mesgul {
        return (sonuc, kod, Some(KAMERA_MESGUL.to_string()));
    }
    (sonuc, kod, son_hata.or(son_satir))
}

/// Runs right after scrcpy starts: routes its microphone stream into the virtual sink and puts the phone
/// screen to sleep.
/// Why move the stream: PipeWire's stream-restore remembers where the "scrcpy" app played last time and
/// ignores `PULSE_SINK` (tested: the phone microphone came out of the speakers). Moving the stream found by
/// its process id always works.
/// Why `pactl subscribe` instead of polling: until the move, the phone microphone plays on the speakers, the
/// microphone hears them and it howls (reported by the user with 500 ms polling). The subscription reacts
/// within milliseconds of the stream appearing.
/// Why a key event: `--turn-screen-off` crashes the camera server (see `scrcpy_argumanlari`).
///
/// scrcpy başladıktan hemen sonra çalışır: mikrofon akışını sanal çıkışa yönlendirir ve telefon ekranını uyutur.
/// Akış neden taşınıyor: PipeWire'ın stream-restore'u "scrcpy" uygulamasının son çaldığı yeri hatırlıyor ve
/// `PULSE_SINK`'i yok sayıyor (denendi: telefon mikrofonu hoparlörden çıktı). Süreç kimliğiyle bulunan akışı
/// taşımak her zaman çalışır.
/// Neden yoklama değil `pactl subscribe`: taşınana dek telefon mikrofonu hoparlörden çalar, mikrofon bunu duyar
/// ve geri besleme ötüşü olur (500 ms yoklamayla kullanıcı yaşadı). Abonelik akış belirdikten milisaniyeler
/// sonra tepki verir.
/// Neden tuş olayı: `--turn-screen-off` kamera sunucusunu çökertiyor (bkz. `scrcpy_argumanlari`).
async fn baslangic_sonrasi(
    adb: PathBuf,
    seri: String,
    pid: Option<u32>,
    ekrani_kapat: bool,
    pactl: Option<PathBuf>,
    abone: Option<tokio::process::Child>,
) {
    if let (Some(pactl), Some(pid)) = (pactl, pid) {
        ses_akisini_tasi(&pactl, pid, abone).await;
    }
    if ekrani_kapat {
        tokio::time::sleep(Duration::from_secs(1)).await;
        let _ = adb::arac_ciktisi(&adb, &["-s", &seri, "shell", "input", "keyevent", "KEYCODE_SLEEP"]).await;
    }
}

/// Waits (max 15 s) for scrcpy's playback stream and moves it into the virtual sink.
/// scrcpy'nin çalma akışını bekler (en çok 15 sn) ve sanal çıkışa taşır.
async fn ses_akisini_tasi(pactl: &Path, pid: u32, abone: Option<tokio::process::Child>) {
    let tasi = |id: u64| async move {
        let _ = crate::ortam::komut(pactl)
            .args(["move-sink-input", &id.to_string(), MIK_SINK_ADI])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .await;
    };
    let son = Instant::now() + Duration::from_secs(15);

    if let Some(mut abone) = abone {
        if let Some(cikti) = abone.stdout.take() {
            let mut satirlar = BufReader::new(cikti).lines();
            // The stream may already exist before the first event is read. / Akış ilk olay okunmadan var olabilir.
            if let Some(id) = scrcpy_ses_akisi(pactl, pid).await {
                tasi(id).await;
                return;
            }
            while let Ok(Ok(Some(satir))) = tokio::time::timeout_at(son.into(), satirlar.next_line()).await {
                if yeni_akis_olayi(&satir).is_some() {
                    if let Some(id) = scrcpy_ses_akisi(pactl, pid).await {
                        tasi(id).await;
                        return;
                    }
                }
            }
            return;
        }
    }

    // Fallback when `pactl subscribe` could not start: poll quickly. / `pactl subscribe` açılamazsa hızlı yokla.
    while Instant::now() < son {
        tokio::time::sleep(Duration::from_millis(100)).await;
        if let Some(id) = scrcpy_ses_akisi(pactl, pid).await {
            tasi(id).await;
            return;
        }
    }
}

/// Index from a `pactl subscribe` line announcing a new playback stream:
/// `Event 'new' on sink-input #68453` → `Some(68453)`.
/// Yeni bir çalma akışını bildiren `pactl subscribe` satırındaki numara.
pub fn yeni_akis_olayi(satir: &str) -> Option<u64> {
    satir.trim().strip_prefix("Event 'new' on sink-input #")?.parse().ok()
}

/// Index of the sink input (playback stream) that belongs to process `pid`, from `pactl -f json`.
/// The stream itself carries no process id (SDL's PipeWire backend), but its client does, so both lists are read.
/// `pid` sürecine ait çalma akışının (sink input) numarası, `pactl -f json` çıktısından.
/// Akışın kendisi süreç kimliği taşımıyor (SDL'in PipeWire arka ucu), istemcisi taşıyor; bu yüzden iki liste okunur.
async fn scrcpy_ses_akisi(pactl: &Path, pid: u32) -> Option<u64> {
    let akislar = pactl_json(pactl, "sink-inputs").await?;
    let istemciler = pactl_json(pactl, "clients").await?;
    ses_akisi_bul(&akislar, &istemciler, pid)
}

/// `pactl -f json list <nesne>` output as text. / `pactl -f json list <nesne>` çıktısı metin olarak.
async fn pactl_json(pactl: &Path, nesne: &str) -> Option<String> {
    let cikti = crate::ortam::komut(pactl).args(["-f", "json", "list", nesne]).stderr(Stdio::null()).output().await.ok()?;
    Some(String::from_utf8_lossy(&cikti.stdout).into_owned())
}

/// Pure part of `scrcpy_ses_akisi`, kept separate so it can be unit-tested: finds the client whose
/// `application.process.id` is `pid`, then the stream whose `client` is that client.
/// `scrcpy_ses_akisi`'nin saf kısmı, birim testi yazılabilsin diye ayrı: `application.process.id`'si `pid` olan
/// istemciyi, sonra `client` alanı o istemci olan akışı bulur.
pub fn ses_akisi_bul(akislar_json: &str, istemciler_json: &str, pid: u32) -> Option<u64> {
    let akislar: serde_json::Value = serde_json::from_str(akislar_json).ok()?;
    let istemciler: serde_json::Value = serde_json::from_str(istemciler_json).ok()?;
    let pid = pid.to_string();
    let bizimkiler: Vec<u64> = istemciler
        .as_array()?
        .iter()
        .filter(|c| c["properties"]["application.process.id"].as_str() == Some(pid.as_str()))
        .filter_map(|c| c["index"].as_u64())
        .collect();
    akislar
        .as_array()?
        .iter()
        .find(|a| a["client"].as_u64().is_some_and(|c| bizimkiler.contains(&c)))?["index"]
        .as_u64()
}

/// True when scrcpy's output says the phone camera is still held by another (usually our previous) session.
/// The phone-side server releases the camera 1–2 s after the client stops, so this is worth retrying.
/// scrcpy çıktısı telefon kamerasının hâlâ başka (genelde bizim bir önceki) oturumda açık olduğunu söylüyorsa
/// doğru. Telefondaki sunucu kamerayı istemci durduktan 1–2 sn sonra bırakır; yeniden denemeye değer.
pub fn kamera_mesgul_mu(satir: &str) -> bool {
    satir.contains("CAMERA_IN_USE") || satir.contains("limit for number of open cameras")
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

// --- PipeWire / PulseAudio virtual microphone helpers (argument arrays only, never a shell) ---
// --- PipeWire / PulseAudio sanal mikrofon yardımcıları (yalnızca argüman dizisi, kabuk yok) ---

async fn pactl_load_module(pactl: &Path, args: &[&str]) -> Option<u32> {
    let cikti = crate::ortam::komut(pactl)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .output()
        .await
        .ok()?;
    if !cikti.status.success() {
        let err = String::from_utf8_lossy(&cikti.stderr);
        eprintln!("[kamera/pactl] modül yüklenemedi: {}", err.trim());
        return None;
    }
    String::from_utf8_lossy(&cikti.stdout).trim().parse::<u32>().ok()
}

async fn mikrofon_kur(pactl: &Path) -> Vec<u32> {
    let mut moduller = Vec::new();
    let sink_args = [
        "load-module",
        "module-null-sink",
        "sink_name=rubycast_mik",
        "sink_properties=device.description=rubycast-ic",
    ];
    if let Some(sink_id) = pactl_load_module(pactl, &sink_args).await {
        moduller.push(sink_id);
        let source_args = [
            "load-module",
            "module-remap-source",
            "master=rubycast_mik.monitor",
            "source_name=rubycast_mikrofon",
            r#"source_properties=device.description="rubycast mikrofon""#,
        ];
        if let Some(source_id) = pactl_load_module(pactl, &source_args).await {
            moduller.push(source_id);
        }
    }
    moduller
}

async fn mikrofon_sustur(pactl: &Path, sustur: bool) {
    let deger = if sustur { "1" } else { "0" };
    let _ = crate::ortam::komut(pactl)
        .args(["set-source-mute", MIK_KAYNAK_ADI, deger])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .status()
        .await;
    let _ = crate::ortam::komut(pactl)
        .args(["set-sink-mute", MIK_SINK_ADI, deger])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .status()
        .await;
}

fn mikrofon_kaldir_senkron(pactl: &Path, moduller: &[u32]) {
    // Unload in reverse order (remap-source first, then null-sink).
    // Ters sırada kaldır (önce remap-source, sonra null-sink).
    for id in moduller.iter().rev() {
        let _ = crate::ortam::komut_std(pactl)
            .args(["unload-module", &id.to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}

// --- V4L2 loopback preview reader & YUV/RGB -> RGBA downscaler ---
// --- V4L2 loopback önizleme okuyucu ve YUV/RGB -> RGBA küçültücü ---

/// Reads frames from `/dev/videoN` as a non-exclusive V4L2 capture client at ~10 fps, downscales to 368 px wide,
/// and sends `[width BE u32, height BE u32, RGBA bytes…]` to the webview channel. On any open/read/format error it
/// marks preview unavailable without affecting the active webcam stream.
///
/// `/dev/videoN`'yi ~10 fps ile okuyucu olarak açar, 368 px genişliğe küçültür ve `[genişlik BE u32, yükseklik BE u32,
/// RGBA baytları…]` paketini web görünümü kanalına gönderir. Açma/okuma/biçim hatasında kamerayı bozmadan önizleme
/// yok durumunu bildirir.
fn onizleme_dongusu(app: AppHandle, aygit: String, tutamac: Arc<KameraTutamaci>) {
    let mut ardisik_hata: u32 = 0;

    while !tutamac.onizleme_durdur.load(Ordering::Relaxed) {
        // Wait for v4l2loopback (`exclusive_caps=1`) to expose capture format once scrcpy starts writing.
        // scrcpy yazmaya başlayınca v4l2loopback (`exclusive_caps=1`) yakalama biçimini açana dek bekle.
        std::thread::sleep(Duration::from_millis(350));
        if tutamac.onizleme_durdur.load(Ordering::Relaxed) {
            break;
        }

        let dev = match Device::with_path(&aygit) {
            Ok(d) => {
                // The v4l crate opens the device without O_CLOEXEC, so every program started while the preview
                // is open (scrcpy on flip/torch/zoom, adb, the mirroring scrcpy) inherited `/dev/video10` and
                // kept it busy: the next camera session could not write to it ("Device or resource busy").
                // v4l paketi aygıtı O_CLOEXEC olmadan açıyor; önizleme açıkken başlatılan her program (çevir/fener/
                // yakınlaştırmada scrcpy, adb, yansıtma scrcpy'si) `/dev/video10`'u devralıp meşgul tutuyordu:
                // sonraki kamera oturumu ona yazamıyordu ("Device or resource busy").
                // SAFETY: `fd` is a valid descriptor owned by `d` for this call. / `fd`, `d`'nin geçerli tanıtıcısı.
                unsafe {
                    libc::fcntl(d.handle().fd(), libc::F_SETFD, libc::FD_CLOEXEC);
                }
                d
            }
            Err(_) => {
                ardisik_hata += 1;
                if ardisik_hata >= 15 {
                    tutamac.onizleme_yok_bildir(&app);
                    return;
                }
                continue;
            }
        };

        let fmt = match dev.format() {
            Ok(f) if f.width > 0 && f.height > 0 => f,
            _ => {
                ardisik_hata += 1;
                if ardisik_hata >= 15 {
                    tutamac.onizleme_yok_bildir(&app);
                    return;
                }
                continue;
            }
        };

        let mut akis = match MmapStream::with_buffers(&dev, Type::VideoCapture, 4) {
            Ok(s) => s,
            Err(_) => {
                ardisik_hata += 1;
                if ardisik_hata >= 15 {
                    tutamac.onizleme_yok_bildir(&app);
                    return;
                }
                continue;
            }
        };

        ardisik_hata = 0;
        let mut son_gonderim: Option<Instant> = None;
        let mut desteklenmeyen_bicim = false;

        while !tutamac.onizleme_durdur.load(Ordering::Relaxed) {
            let Ok((veri, _meta)) = akis.next() else {
                break;
            };
            if son_gonderim.is_some_and(|t| t.elapsed() < ONIZLEME_ARALIK) {
                continue;
            }
            son_gonderim = Some(Instant::now());

            match kare_donustur_rgba(fmt.fourcc.repr, veri, fmt.width, fmt.height, ONIZLEME_GENISLIK) {
                Some((w, h, rgba)) => {
                    let paket = ipc_onizleme_paketi(w, h, &rgba);
                    tutamac.onizleme_gonder(paket);
                }
                None => {
                    desteklenmeyen_bicim = true;
                    break;
                }
            }
        }

        if desteklenmeyen_bicim {
            tutamac.onizleme_yok_bildir(&app);
            return;
        }
    }
}

/// Builds the binary preview IPC packet: `[width BE u32, height BE u32, RGBA pixels…]`.
/// İkili önizleme IPC paketini oluşturur: `[genişlik BE u32, yükseklik BE u32, RGBA pikselleri…]`.
pub fn ipc_onizleme_paketi(genislik: u32, yukseklik: u32, rgba: &[u8]) -> Vec<u8> {
    let mut b = Vec::with_capacity(8 + rgba.len());
    b.extend_from_slice(&genislik.to_be_bytes());
    b.extend_from_slice(&yukseklik.to_be_bytes());
    b.extend_from_slice(rgba);
    b
}

/// Converts a V4L2 frame (`YUYV`, `YU12`/`I420`, `YV12`, `NV12`, `RGB3`, `BGR3`) to a downscaled RGBA buffer.
/// Bir V4L2 karesini (`YUYV`, `YU12`/`I420`, `YV12`, `NV12`, `RGB3`, `BGR3`) küçültülmüş RGBA tamponuna çevirir.
pub fn kare_donustur_rgba(
    fourcc: [u8; 4],
    veri: &[u8],
    src_w: u32,
    src_h: u32,
    maks_w: u32,
) -> Option<(u32, u32, Vec<u8>)> {
    match &fourcc {
        b"YUYV" => yuyv_to_rgba_kucult(veri, src_w, src_h, maks_w),
        b"YU12" | b"I420" => i420_to_rgba_kucult(veri, src_w, src_h, maks_w, false),
        b"YV12" => i420_to_rgba_kucult(veri, src_w, src_h, maks_w, true),
        b"NV12" => nv12_to_rgba_kucult(veri, src_w, src_h, maks_w),
        b"RGB3" => rgb24_to_rgba_kucult(veri, src_w, src_h, maks_w, false),
        b"BGR3" => rgb24_to_rgba_kucult(veri, src_w, src_h, maks_w, true),
        _ => None,
    }
}

fn hedef_boyut(src_w: u32, src_h: u32, maks_w: u32) -> Option<(u32, u32)> {
    if src_w == 0 || src_h == 0 || maks_w == 0 {
        return None;
    }
    let dst_w = src_w.min(maks_w);
    let dst_h = ((u64::from(src_h) * u64::from(dst_w)) / u64::from(src_w)).max(1) as u32;
    Some((dst_w, dst_h))
}

#[inline]
fn yuv_to_rgb(y: u8, u: u8, v: u8) -> (u8, u8, u8) {
    let c = i32::from(y) - 16;
    let d = i32::from(u) - 128;
    let e = i32::from(v) - 128;
    let r = (298 * c + 409 * e + 128) >> 8;
    let g = (298 * c - 100 * d - 208 * e + 128) >> 8;
    let b = (298 * c + 516 * d + 128) >> 8;
    (r.clamp(0, 255) as u8, g.clamp(0, 255) as u8, b.clamp(0, 255) as u8)
}

/// Converts packed `YUYV` (`Y0 U Y1 V`) to downscaled `RGBA`.
/// Paketli `YUYV` (`Y0 U Y1 V`) biçimini küçültülmüş `RGBA`'ya çevirir.
pub fn yuyv_to_rgba_kucult(veri: &[u8], src_w: u32, src_h: u32, maks_w: u32) -> Option<(u32, u32, Vec<u8>)> {
    if src_w < 2 || (src_w & 1) != 0 {
        return None;
    }
    let (dst_w, dst_h) = hedef_boyut(src_w, src_h, maks_w)?;
    let w = src_w as usize;
    let h = src_h as usize;
    let gereken = w.checked_mul(h)?.checked_mul(2)?;
    if veri.len() < gereken {
        return None;
    }

    let mut cikti = vec![0u8; (dst_w as usize) * (dst_h as usize) * 4];
    for dy in 0..dst_h {
        let sy = (u64::from(dy) * u64::from(src_h) / u64::from(dst_h)) as usize;
        let satir = sy * w * 2;
        for dx in 0..dst_w {
            let sx = (u64::from(dx) * u64::from(src_w) / u64::from(dst_w)) as usize;
            // Start of the 4-byte YUYV pair (Y0 U Y1 V) that holds pixel `sx`. / `sx` pikselini içeren 4 baytlık YUYV çiftinin (Y0 U Y1 V) başı.
            let cift_pik = satir + (sx & !1) * 2;
            let y = if (sx & 1) == 0 { veri[cift_pik] } else { veri[cift_pik + 2] };
            let u = veri[cift_pik + 1];
            let v = veri[cift_pik + 3];
            let (r, g, b) = yuv_to_rgb(y, u, v);
            let out = ((dy as usize) * (dst_w as usize) + (dx as usize)) * 4;
            cikti[out] = r;
            cikti[out + 1] = g;
            cikti[out + 2] = b;
            cikti[out + 3] = 255;
        }
    }
    Some((dst_w, dst_h, cikti))
}

/// Converts planar `I420`/`YU12` (or `YV12` when `v_once` is true) to downscaled `RGBA`.
/// Düzlemsel `I420`/`YU12` (ya da `v_once` true ise `YV12`) biçimini küçültülmüş `RGBA`'ya çevirir.
pub fn i420_to_rgba_kucult(
    veri: &[u8],
    src_w: u32,
    src_h: u32,
    maks_w: u32,
    v_once: bool,
) -> Option<(u32, u32, Vec<u8>)> {
    if src_w < 2 || src_h < 2 || (src_w & 1) != 0 || (src_h & 1) != 0 {
        return None;
    }
    let (dst_w, dst_h) = hedef_boyut(src_w, src_h, maks_w)?;
    let w = src_w as usize;
    let h = src_h as usize;
    let y_len = w.checked_mul(h)?;
    let uv_w = w / 2;
    let uv_len = uv_w.checked_mul(h / 2)?;
    let gereken = y_len.checked_add(uv_len.checked_mul(2)?)?;
    if veri.len() < gereken {
        return None;
    }

    let (u_off, v_off) = if v_once { (y_len + uv_len, y_len) } else { (y_len, y_len + uv_len) };
    let mut cikti = vec![0u8; (dst_w as usize) * (dst_h as usize) * 4];
    for dy in 0..dst_h {
        let sy = (u64::from(dy) * u64::from(src_h) / u64::from(dst_h)) as usize;
        let y_satir = sy * w;
        let uv_satir = (sy / 2) * uv_w;
        for dx in 0..dst_w {
            let sx = (u64::from(dx) * u64::from(src_w) / u64::from(dst_w)) as usize;
            let y = veri[y_satir + sx];
            let uv_idx = uv_satir + (sx / 2);
            let u = veri[u_off + uv_idx];
            let v = veri[v_off + uv_idx];
            let (r, g, b) = yuv_to_rgb(y, u, v);
            let out = ((dy as usize) * (dst_w as usize) + (dx as usize)) * 4;
            cikti[out] = r;
            cikti[out + 1] = g;
            cikti[out + 2] = b;
            cikti[out + 3] = 255;
        }
    }
    Some((dst_w, dst_h, cikti))
}

fn nv12_to_rgba_kucult(veri: &[u8], src_w: u32, src_h: u32, maks_w: u32) -> Option<(u32, u32, Vec<u8>)> {
    if src_w < 2 || src_h < 2 || (src_w & 1) != 0 || (src_h & 1) != 0 {
        return None;
    }
    let (dst_w, dst_h) = hedef_boyut(src_w, src_h, maks_w)?;
    let w = src_w as usize;
    let h = src_h as usize;
    let y_len = w.checked_mul(h)?;
    let uv_len = w.checked_mul(h / 2)?;
    if veri.len() < y_len.checked_add(uv_len)? {
        return None;
    }

    let mut cikti = vec![0u8; (dst_w as usize) * (dst_h as usize) * 4];
    for dy in 0..dst_h {
        let sy = (u64::from(dy) * u64::from(src_h) / u64::from(dst_h)) as usize;
        let y_satir = sy * w;
        let uv_satir = y_len + (sy / 2) * w;
        for dx in 0..dst_w {
            let sx = (u64::from(dx) * u64::from(src_w) / u64::from(dst_w)) as usize;
            let y = veri[y_satir + sx];
            let uv_idx = uv_satir + (sx & !1);
            let u = veri[uv_idx];
            let v = veri[uv_idx + 1];
            let (r, g, b) = yuv_to_rgb(y, u, v);
            let out = ((dy as usize) * (dst_w as usize) + (dx as usize)) * 4;
            cikti[out] = r;
            cikti[out + 1] = g;
            cikti[out + 2] = b;
            cikti[out + 3] = 255;
        }
    }
    Some((dst_w, dst_h, cikti))
}

fn rgb24_to_rgba_kucult(veri: &[u8], src_w: u32, src_h: u32, maks_w: u32, bgr: bool) -> Option<(u32, u32, Vec<u8>)> {
    let (dst_w, dst_h) = hedef_boyut(src_w, src_h, maks_w)?;
    let w = src_w as usize;
    let h = src_h as usize;
    if veri.len() < w.checked_mul(h)?.checked_mul(3)? {
        return None;
    }
    let mut cikti = vec![0u8; (dst_w as usize) * (dst_h as usize) * 4];
    for dy in 0..dst_h {
        let sy = (u64::from(dy) * u64::from(src_h) / u64::from(dst_h)) as usize;
        for dx in 0..dst_w {
            let sx = (u64::from(dx) * u64::from(src_w) / u64::from(dst_w)) as usize;
            let src = (sy * w + sx) * 3;
            let out = ((dy as usize) * (dst_w as usize) + (dx as usize)) * 4;
            if bgr {
                cikti[out] = veri[src + 2];
                cikti[out + 1] = veri[src + 1];
                cikti[out + 2] = veri[src];
            } else {
                cikti[out] = veri[src];
                cikti[out + 1] = veri[src + 1];
                cikti[out + 2] = veri[src + 2];
            }
            cikti[out + 3] = 255;
        }
    }
    Some((dst_w, dst_h, cikti))
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn v4l2_ad_eslestirme() {
        assert!(v4l2_adi_eslesir_mi("rubycast\n"));
        assert!(v4l2_adi_eslesir_mi("  RubyCast Virtual Camera  "));
        assert!(!v4l2_adi_eslesir_mi("Integrated Camera: Integrated C"));
        assert!(!v4l2_adi_eslesir_mi(""));

        let gecici = std::env::temp_dir().join(format!("rubycast-v4l2-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&gecici);
        std::fs::create_dir_all(gecici.join("video0")).unwrap();
        std::fs::create_dir_all(gecici.join("video10")).unwrap();
        std::fs::write(gecici.join("video0/name"), "Built-in Webcam\n").unwrap();
        std::fs::write(gecici.join("video10/name"), "rubycast\n").unwrap();

        assert_eq!(v4l2_aygit_bul(&gecici, false), Some("/dev/video10".to_string()));
        let _ = std::fs::remove_dir_all(&gecici);
    }

    #[test]
    fn scrcpy_kamera_argumanlari() {
        let mut ayar = CanliAyar::from(&KameraAyar::default());
        let args = scrcpy_argumanlari("24117RN76O", "/dev/video10", &ayar);
        assert_eq!(
            args,
            vec![
                "-s",
                "24117RN76O",
                "--video-source=camera",
                "--camera-facing=front",
                "--camera-size=1280x720",
                "--camera-fps=30",
                "--v4l2-sink=/dev/video10",
                "--no-window",
                "--no-video-playback",
                "--audio-source=mic",
            ]
        );

        ayar.yon = KameraYonu::Back;
        ayar.mikrofon_acik = false;
        ayar.ekrani_kapat = false;
        ayar.fener = true;
        ayar.yakinlastirma = 2.5;
        let args2 = scrcpy_argumanlari("192.168.1.41:5555", "/dev/video10", &ayar);
        assert!(args2.contains(&"--camera-facing=back".to_string()));
        assert!(args2.contains(&"--no-audio".to_string()));
        assert!(!args2.contains(&"--audio-source=mic".to_string()));
        assert!(!args2.contains(&"--turn-screen-off".to_string()));
        assert!(args2.contains(&"--camera-torch".to_string()));
        assert!(args2.contains(&"--camera-zoom=2.5".to_string()));
        assert!(!args.iter().any(|a| a == "--turn-screen-off"));
    }

    #[test]
    fn scrcpy_ses_akisi_istemciden_bulunur() {
        // Shapes copied from real `pactl -f json` output (PipeWire 1.x, scrcpy 5.0.1).
        // Biçimler gerçek `pactl -f json` çıktısından (PipeWire 1.x, scrcpy 5.0.1).
        let akislar = r#"[
            {"index":34483,"client":34480,"properties":{"application.name":"Zen","application.process.id":"101453"}},
            {"index":37183,"client":37182,"properties":{"application.name":"scrcpy","node.name":"scrcpy"}}
        ]"#;
        let istemciler = r#"[
            {"index":34480,"properties":{"application.process.id":"101453"}},
            {"index":37182,"properties":{"application.process.id":"795067","application.process.binary":".scrcpy-wrapped"}}
        ]"#;
        assert_eq!(ses_akisi_bul(akislar, istemciler, 795067), Some(37183));
        assert_eq!(ses_akisi_bul(akislar, istemciler, 1), None);
        assert_eq!(ses_akisi_bul("bozuk", istemciler, 795067), None);
    }

    #[test]
    fn pactl_abonelik_satiri() {
        assert_eq!(yeni_akis_olayi("Event 'new' on sink-input #68453"), Some(68453));
        assert_eq!(yeni_akis_olayi("Event 'change' on sink-input #68453"), None);
        assert_eq!(yeni_akis_olayi("Event 'new' on client #12"), None);
    }

    #[test]
    fn kamera_mesgul_satirlari() {
        assert!(kamera_mesgul_mu(
            "CameraAccessException: CAMERA_IN_USE (4): connectHelper:2789: Higher-priority client using camera"
        ));
        assert!(kamera_mesgul_mu("The system-wide limit for number of open cameras has been reached"));
        assert!(!kamera_mesgul_mu("INFO: v4l2 sink started to device: /dev/video10"));
    }

    #[test]
    fn yuyv_ve_i420_rgba_donusumu() {
        // 4x2 neutral gray frame (Y=128, U=128, V=128) -> RGB ~ (130, 130, 130)
        let yuyv = vec![128u8; 4 * 2 * 2];
        let (w, h, rgba) = kare_donustur_rgba(*b"YUYV", &yuyv, 4, 2, 2).expect("YUYV dönüşümü başarısız");
        assert_eq!((w, h), (2, 1));
        assert_eq!(rgba.len(), 2 * 4);
        assert_eq!(rgba[3], 255);
        assert!((i32::from(rgba[0]) - 130).abs() <= 2);
        assert_eq!(rgba[0], rgba[1]);
        assert_eq!(rgba[1], rgba[2]);

        // 4x4 pure-ish white I420 frame (Y=235, U=128, V=128) -> RGB = (255, 255, 255)
        let mut i420 = vec![235u8; 4 * 4];
        i420.extend_from_slice(&[128u8; 2 * 2]); // U
        i420.extend_from_slice(&[128u8; 2 * 2]); // V
        let (w2, h2, rgba2) = kare_donustur_rgba(*b"YU12", &i420, 4, 4, 2).expect("I420 dönüşümü başarısız");
        assert_eq!((w2, h2), (2, 2));
        assert_eq!(rgba2.len(), 2 * 2 * 4);
        assert_eq!(&rgba2[0..4], &[255, 255, 255, 255]);

        // Truncated buffer returns None safely instead of panicking.
        assert!(kare_donustur_rgba(*b"YUYV", &[0u8; 4], 4, 2, 2).is_none());
        assert!(kare_donustur_rgba(*b"YU12", &[0u8; 10], 4, 4, 2).is_none());
        assert!(kare_donustur_rgba(*b"MJPG", &[0u8; 32], 4, 4, 2).is_none());
    }
}
