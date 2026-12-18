//! In-app screen mirroring: runs `scrcpy-server` directly on the phone, reads H.264 packets over an
//! `adb forward` TCP tunnel, streams raw bytes to the webview via `tauri::ipc::Channel`, and sends touch,
//! scroll, key, clipboard and UHID keyboard messages over the control socket.
//!
//! Uygulama içi ekran yansıtma: `scrcpy-server`'ı doğrudan telefonda başlatır, `adb forward` TCP tüneli
//! üzerinden H.264 paketlerini okur, ham baytları `tauri::ipc::Channel` ile web görünümüne aktarır ve
//! dokunma, kaydırma, tuş, pano ile UHID klavye mesajlarını kontrol soketinden gönderir.
//!
//! Protocol reference (scrcpy v5.0.1, all multi-byte integers are big-endian):
//! Protokol referansı (scrcpy v5.0.1, bütün çok baytlı tamsayılar big-endian):
//! - Video socket (1st TCP connection): 1 B dummy -> 64 B UTF-8 device name -> 4 B codec ID (`h264`)
//!   -> repeating 12 B packet headers + payloads.
//! - Control socket (2nd TCP connection): client -> device control messages; device -> client messages
//!   are drained so the socket buffer never stalls.

use std::collections::{HashMap, HashSet};
use std::net::{SocketAddr, TcpListener};
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use rand::Rng;
use serde::Serialize;
use tauri::ipc::{Channel, InvokeResponseBody, Response};
use tauri::{AppHandle, Emitter};
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio::process::Child;
use tokio::sync::{mpsc, watch};

use crate::adb::{self, Adb};
use crate::depo::Profil;
use crate::tarama::{Baglanti, CihazDurumu};
use crate::yansitma::{self, YardimciSurec};
use crate::{kilitle, Hata, Uygulama};

/// Remote path on the phone where scrcpy-server is pushed. / scrcpy-server'ın telefona yüklendiği yol.
// Our own file name, NOT scrcpy's: the companion audio/recording scrcpy processes push their copy to
// /data/local/tmp/scrcpy-server.jar while our server is running from it; overwriting a jar under a running
// app_process crashed the server ("Aborted"). Separate files never collide.
// scrcpy'ninkinden AYRI bir dosya adı: eşlik eden ses/kayıt scrcpy süreçleri kendi kopyalarını, bizim sunucumuz o
// dosyadan çalışırken /data/local/tmp/scrcpy-server.jar'a yazıyordu; çalışan app_process'in altındaki jar'ın üzerine
// yazmak sunucuyu çökertti ("Aborted"). Ayrı dosyalar hiç çakışmaz.
const SUNUCU_UZAK_YOL: &str = "/data/local/tmp/rubycast-server.jar";
/// Big-endian ASCII "h264" codec ID sent by scrcpy-server on the video socket.
/// scrcpy-server'ın video soketinde gönderdiği big-endian ASCII "h264" kodek kimliği.
pub const KODEK_H264: u32 = 0x6832_3634;
/// Fixed device-name header length on the video socket (UTF-8, NUL-padded).
/// Video soketindeki sabit aygıt adı başlık uzunluğu (UTF-8, NUL dolgulu).
const AYGIT_ADI_UZUNLUK: usize = 64;
/// Sanity limit for a single video packet so a protocol desync cannot allocate unbounded memory.
/// Tek bir video paketi için üst sınır; protokol kayması durumunda sınırsız bellek ayırmayı önler.
const MAKS_PAKET_BOYUTU: usize = 32 * 1024 * 1024;
/// Maximum automatic reconnection attempts after an unexpected socket drop.
/// Beklenmedik soket kopmasından sonra en fazla otomatik yeniden bağlanma denemesi.
pub const EN_FAZLA_DENEME: u32 = 3;
/// Total time to retry connecting to the forwarded TCP port while `app_process` starts up.
/// `app_process` başlarken forward edilmiş TCP portuna bağlanmayı deneme süresi.
const BAGLANTI_ZAMAN_ASIMI: Duration = Duration::from_millis(3500);
/// Interval between TCP connect retries while waiting for scrcpy-server to listen.
/// scrcpy-server dinlemeye başlayana kadar TCP bağlantı denemeleri arasındaki aralık.
const BAGLANTI_ARALIGI: Duration = Duration::from_millis(100);
/// Maximum frames/bytes cached in the GOP replay buffer for instant resume when re-opening the view.
/// Görünüm yeniden açıldığında anında çizim için GOP tamponundaki en fazla kare/bayt sınırı.
const GOP_MAKS_KARE: usize = 120;
const GOP_MAKS_BAYT: usize = 8 * 1024 * 1024;

/// Virtual UHID keyboard device ID and name registered on the phone.
/// Telefonda kaydedilen sanal UHID klavye aygıt kimliği ve adı.
pub const UHID_KLAVYE_ID: u16 = 1;
pub const UHID_KLAVYE_ADI: &[u8] = b"rubycast";

/// Standard 63-byte USB HID keyboard report descriptor (8-byte input report: modifier mask, reserved 0,
/// 6 simultaneous key usage codes; 5-bit LED output report).
/// Standart 63 baytlık USB HID klavye rapor tanımı (8 baytlık giriş raporu: değiştirici maskesi,
/// ayrılmış 0, aynı anda en çok 6 tuş kullanım kodu; 5 bitlik LED çıkış raporu).
pub const UHID_RAPOR_TANIMI: [u8; 63] = [
    0x05, 0x01, 0x09, 0x06, 0xA1, 0x01, 0x05, 0x07, 0x19, 0xE0, 0x29, 0xE7, 0x15, 0x00, 0x25, 0x01,
    0x75, 0x01, 0x95, 0x08, 0x81, 0x02, 0x75, 0x08, 0x95, 0x01, 0x81, 0x01, 0x05, 0x08, 0x19, 0x01,
    0x29, 0x05, 0x75, 0x01, 0x95, 0x05, 0x91, 0x02, 0x75, 0x03, 0x95, 0x01, 0x91, 0x01, 0x05, 0x07,
    0x19, 0x00, 0x29, 0x65, 0x15, 0x00, 0x25, 0x65, 0x75, 0x08, 0x95, 0x06, 0x81, 0x00, 0xC0,
];

/// Binary IPC header tags for packets pushed to the webview over `tauri::ipc::Channel`.
/// `tauri::ipc::Channel` üzerinden web görünümüne gönderilen paketlerin ikili IPC başlık etiketleri.
pub const IPC_TUR_OTURUM: u8 = 1;
pub const IPC_TUR_KARE: u8 = 2;
pub const IPC_BAYRAK_ANAHTAR: u8 = 1;
/// Set on the replayed keyframe when intermediate delta frames were dropped due to buffer limits,
/// telling the frontend to ignore live delta frames until the next keyframe arrives.
/// Tampon sınırı nedeniyle ara delta kareleri atıldıysa yeniden oynatılan anahtar kareye konur;
/// ön yüze bir sonraki anahtar kareye kadar canlı delta kareleri atlamasını söyler.
pub const IPC_BAYRAK_ANAHTAR_BEKLE: u8 = 2;

/// Parsed 12-byte big-endian scrcpy v5.0.1 video packet header.
/// Ayrıştırılmış 12 baytlık big-endian scrcpy v5.0.1 video paketi başlığı.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaketBasligi {
    /// Session packet (bit 63 = 1): no payload follows; bytes 4–7 are width, bytes 8–11 are height.
    /// Sent first at stream start and again whenever the phone rotates.
    /// Oturum paketi (bit 63 = 1): ardından yük gelmez; bayt 4–7 genişlik, bayt 8–11 yükseklik.
    /// Akış başlangıcında ilk paket olarak ve telefon her döndüğünde yeniden gelir.
    Oturum { genislik: u32, yukseklik: u32 },
    /// Codec configuration packet (bit 62 = 1): Annex B SPS/PPS bytes to prepend to the next media frame.
    /// Yapılandırma paketi (bit 62 = 1): bir sonraki medya karesinin önüne eklenecek Annex B SPS/PPS baytları.
    Yapilandirma { boyut: u32 },
    /// Encoded video frame (bit 61 = 1 -> keyframe, bits 0–60 -> PTS in microseconds).
    /// Kodlanmış video karesi (bit 61 = 1 -> anahtar kare, bit 0–60 -> mikrosaniye cinsinden PTS).
    Kare { anahtar: bool, pts_us: u64, boyut: u32 },
}

/// Parses a 12-byte big-endian scrcpy video packet header.
/// 12 baytlık big-endian scrcpy video paketi başlığını ayrıştırır.
pub fn paket_basligi_ayristir(ham: [u8; 12]) -> PaketBasligi {
    const OTURUM_BITI: u64 = 1 << 63;
    const CONFIG_BITI: u64 = 1 << 62;
    const ANAHTAR_BITI: u64 = 1 << 61;
    const PTS_MASKESI: u64 = (1 << 61) - 1;

    let ust = u64::from_be_bytes([ham[0], ham[1], ham[2], ham[3], ham[4], ham[5], ham[6], ham[7]]);
    let alt = u32::from_be_bytes([ham[8], ham[9], ham[10], ham[11]]);

    if (ust & OTURUM_BITI) != 0 {
        let genislik = u32::from_be_bytes([ham[4], ham[5], ham[6], ham[7]]);
        PaketBasligi::Oturum { genislik, yukseklik: alt }
    } else if (ust & CONFIG_BITI) != 0 {
        PaketBasligi::Yapilandirma { boyut: alt }
    } else {
        PaketBasligi::Kare { anahtar: (ust & ANAHTAR_BITI) != 0, pts_us: ust & PTS_MASKESI, boyut: alt }
    }
}

/// Builds our 16-byte binary IPC session packet: `[1, 0, 0, 0, width BE u32, height BE u32, 0, 0, 0, 0]`.
/// 16 baytlık ikili IPC oturum paketimizi oluşturur: `[1, 0, 0, 0, genişlik BE u32, yükseklik BE u32, 0, 0, 0, 0]`.
pub fn ipc_oturum_paketi(genislik: u32, yukseklik: u32) -> Vec<u8> {
    let mut b = vec![0u8; 16];
    b[0] = IPC_TUR_OTURUM;
    b[4..8].copy_from_slice(&genislik.to_be_bytes());
    b[8..12].copy_from_slice(&yukseklik.to_be_bytes());
    b
}

/// Builds our binary IPC video frame packet: 16-byte header (`[2, flags, 0..0, pts_us BE u64]`) + optional
/// SPS/PPS prefix + H.264 Annex B payload.
/// İkili IPC video kare paketimizi oluşturur: 16 baytlık başlık (`[2, bayrak, 0..0, pts_us BE u64]`) +
/// isteğe bağlı SPS/PPS ön eki + H.264 Annex B yükü.
pub fn ipc_kare_paketi(anahtar: bool, pts_us: u64, on_ek: Option<&[u8]>, yuk: &[u8]) -> Vec<u8> {
    let on_ek_len = on_ek.map_or(0, <[u8]>::len);
    let mut b = Vec::with_capacity(16 + on_ek_len + yuk.len());
    b.push(IPC_TUR_KARE);
    b.push(if anahtar { IPC_BAYRAK_ANAHTAR } else { 0 });
    b.extend_from_slice(&[0u8; 6]);
    b.extend_from_slice(&pts_us.to_be_bytes());
    if let Some(cfg) = on_ek {
        b.extend_from_slice(cfg);
    }
    b.extend_from_slice(yuk);
    b
}

// --- Control socket message encoders (scrcpy v5.0.1, big-endian) ---
// --- Kontrol soketi mesaj kodlayıcıları (scrcpy v5.0.1, big-endian) ---

/// Type 0: `INJECT_KEYCODE` (14 B) — action (0 down, 1 up), Android keycode, repeat count, metastate.
/// Tür 0: `INJECT_KEYCODE` (14 B) — eylem (0 aşağı, 1 yukarı), Android tuş kodu, tekrar sayısı, meta durum.
pub fn kodla_tus(eylem: u8, tus_kodu: u32, tekrar: u32, meta: u32) -> Vec<u8> {
    let mut b = Vec::with_capacity(14);
    b.push(0);
    b.push(eylem);
    b.extend_from_slice(&tus_kodu.to_be_bytes());
    b.extend_from_slice(&tekrar.to_be_bytes());
    b.extend_from_slice(&meta.to_be_bytes());
    b
}

/// Type 2: `INJECT_TOUCH_EVENT` (32 B) — mouse pointer (`u64::MAX`), coordinates in video space,
/// current screen size, fixed-point pressure (`0xffff` = 1.0, `0` on up), action button & button mask.
/// Tür 2: `INJECT_TOUCH_EVENT` (32 B) — fare işaretçisi (`u64::MAX`), video uzayında koordinatlar,
/// güncel ekran boyutu, sabit noktalı basınç (`0xffff` = 1.0, bırakmada `0`), eylem düğmesi ve düğme maskesi.
#[allow(clippy::too_many_arguments)]
pub fn kodla_dokunma(
    eylem: u8,
    x: i32,
    y: i32,
    genislik: u16,
    yukseklik: u16,
    basinc: u16,
    eylem_dugme: u32,
    dugmeler: u32,
) -> Vec<u8> {
    let mut b = Vec::with_capacity(32);
    b.push(2);
    b.push(eylem);
    // scrcpy uses POINTER_ID_MOUSE = -1 (0xffff_ffff_ffff_ffff) for mouse touch injection.
    // scrcpy, fare dokunma iletimi için POINTER_ID_MOUSE = -1 (0xffff_ffff_ffff_ffff) kullanır.
    b.extend_from_slice(&u64::MAX.to_be_bytes());
    b.extend_from_slice(&x.to_be_bytes());
    b.extend_from_slice(&y.to_be_bytes());
    b.extend_from_slice(&genislik.to_be_bytes());
    b.extend_from_slice(&yukseklik.to_be_bytes());
    b.extend_from_slice(&basinc.to_be_bytes());
    b.extend_from_slice(&eylem_dugme.to_be_bytes());
    b.extend_from_slice(&dugmeler.to_be_bytes());
    b
}

/// Converts a scroll delta (where 1.0 = one wheel click, ±16.0 = protocol full range) into scrcpy's
/// signed 16-bit fixed-point value (`deger / 16.0` clamped to `[-1.0, 1.0]`, `1.0` -> `0x7fff`).
/// Kaydırma miktarını (1.0 = bir tekerlek adımı, ±16.0 = protokol tam aralığı) scrcpy'nin işaretli 16 bit
/// sabit noktalı değerine çevirir (`deger / 16.0` -> `[-1.0, 1.0]`, `1.0` -> `0x7fff`).
pub fn scroll_sabit_nokta(deger: f32) -> i16 {
    let norm = (deger / 16.0).clamp(-1.0, 1.0);
    (norm * 32767.0).round() as i16
}

/// Type 3: `INJECT_SCROLL_EVENT` (21 B) — pointer coordinates, screen size, fixed-point h/v scroll, buttons.
/// Tür 3: `INJECT_SCROLL_EVENT` (21 B) — işaretçi koordinatları, ekran boyutu, sabit noktalı y/d kaydırma, düğmeler.
pub fn kodla_kaydirma(
    x: i32,
    y: i32,
    genislik: u16,
    yukseklik: u16,
    hscroll: f32,
    vscroll: f32,
    dugmeler: u32,
) -> Vec<u8> {
    let mut b = Vec::with_capacity(21);
    b.push(3);
    b.extend_from_slice(&x.to_be_bytes());
    b.extend_from_slice(&y.to_be_bytes());
    b.extend_from_slice(&genislik.to_be_bytes());
    b.extend_from_slice(&yukseklik.to_be_bytes());
    b.extend_from_slice(&scroll_sabit_nokta(hscroll).to_be_bytes());
    b.extend_from_slice(&scroll_sabit_nokta(vscroll).to_be_bytes());
    b.extend_from_slice(&dugmeler.to_be_bytes());
    b
}

/// Type 4: `BACK_OR_SCREEN_ON` (2 B) — wakes the screen if off, otherwise presses Back.
/// Tür 4: `BACK_OR_SCREEN_ON` (2 B) — ekran kapalıysa açar, açıksa Geri tuşuna basar.
pub fn kodla_geri_veya_ekran_ac(eylem: u8) -> Vec<u8> {
    vec![4, eylem]
}

/// Type 10: `SET_DISPLAY_POWER` (2 B) — turns the phone's physical screen off (0) or on (1) while keeping capture alive.
/// Tür 10: `SET_DISPLAY_POWER` (2 B) — görüntü yakalamayı sürdürürken telefonun fiziksel ekranını kapatır (0) veya açar (1).
pub fn kodla_ekran_gucu(acik: bool) -> Vec<u8> {
    vec![10, u8::from(acik)]
}

/// Type 12: `UHID_CREATE` — registers a virtual USB HID keyboard on Android so the phone applies its own
/// physical keyboard layout (essential for Turkish characters ğ, ş, ı, ç, ö, ü).
/// Tür 12: `UHID_CREATE` — Android'de sanal bir USB HID klavye kaydeder; böylece telefon kendi fiziksel
/// klavye düzenini uygular (Türkçe ğ, ş, ı, ç, ö, ü harfleri için şart).
pub fn kodla_uhid_olustur(id: u16, ad: &[u8], rapor_tanimi: &[u8]) -> Vec<u8> {
    let ad_len = ad.len().min(u8::MAX as usize);
    let rapor_len = rapor_tanimi.len().min(u16::MAX as usize);
    let mut b = Vec::with_capacity(1 + 2 + 2 + 2 + 1 + ad_len + 2 + rapor_len);
    b.push(12);
    b.extend_from_slice(&id.to_be_bytes());
    // vendor_id = 0, product_id = 0
    b.extend_from_slice(&0u16.to_be_bytes());
    b.extend_from_slice(&0u16.to_be_bytes());
    b.push(ad_len as u8);
    b.extend_from_slice(&ad[..ad_len]);
    b.extend_from_slice(&(rapor_len as u16).to_be_bytes());
    b.extend_from_slice(&rapor_tanimi[..rapor_len]);
    b
}

/// Type 13: `UHID_INPUT` — sends an 8-byte HID keyboard input report (modifier mask, 0, up to 6 key codes).
/// Tür 13: `UHID_INPUT` — 8 baytlık HID klavye giriş raporu gönderir (değiştirici maskesi, 0, en çok 6 tuş kodu).
pub fn kodla_uhid_girdi(id: u16, rapor: &[u8]) -> Vec<u8> {
    let boyut = rapor.len().min(u16::MAX as usize);
    let mut b = Vec::with_capacity(5 + boyut);
    b.push(13);
    b.extend_from_slice(&id.to_be_bytes());
    b.extend_from_slice(&(boyut as u16).to_be_bytes());
    b.extend_from_slice(&rapor[..boyut]);
    b
}

/// Type 14: `UHID_DESTROY` (3 B) — detaches the virtual HID keyboard cleanly when mirroring ends.
/// Tür 14: `UHID_DESTROY` (3 B) — yansıtma biterken sanal HID klavyeyi temizce ayırır.
pub fn kodla_uhid_yok_et(id: u16) -> Vec<u8> {
    let mut b = Vec::with_capacity(3);
    b.push(14);
    b.extend_from_slice(&id.to_be_bytes());
    b
}

/// Type 15: `OPEN_HARD_KEYBOARD_SETTINGS` (1 B) — opens Android's Physical Keyboard settings directly.
/// Tür 15: `OPEN_HARD_KEYBOARD_SETTINGS` (1 B) — Android'in Fiziksel klavye ayarlarını doğrudan açar.
pub fn kodla_klavye_ayari_ac() -> Vec<u8> {
    vec![15]
}

/// Status event emitted to the webview as `"akis-durum"`.
/// Web görünümüne `"akis-durum"` olayı olarak gönderilen durum bildirimi.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AkisDurumu {
    pub kimlik: String,
    /// `"baglaniyor"` | `"bagli"` | `"yenidenBaglaniyor"` | `"koptu"` | `"bitti"`
    pub asama: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deneme: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maks_deneme: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hata: Option<String>,
}

/// Cached latest session dimensions and GOP packets so re-opening the mirror view draws immediately
/// even when the phone screen is static and Android emits no new frames.
/// Görünüm yeniden açıldığında telefon ekranı durağan olsa ve Android yeni kare üretmese bile anında
/// çizim yapabilmek için saklanan son oturum boyutu ve GOP paketleri.
#[derive(Default)]
struct GopTamponu {
    son_oturum: Option<Vec<u8>>,
    kareler: Vec<Vec<u8>>,
    toplam_bayt: usize,
    tasti: bool,
}

impl GopTamponu {
    fn oturum_kaydet(&mut self, paket: Vec<u8>) {
        self.son_oturum = Some(paket);
        self.kareler.clear();
        self.toplam_bayt = 0;
        self.tasti = false;
    }

    fn kare_kaydet(&mut self, anahtar: bool, paket: Vec<u8>) {
        if anahtar {
            self.kareler.clear();
            self.toplam_bayt = paket.len();
            self.kareler.push(paket);
            self.tasti = false;
            return;
        }
        if self.kareler.is_empty() || self.tasti {
            return;
        }
        if self.kareler.len() < GOP_MAKS_KARE && self.toplam_bayt + paket.len() <= GOP_MAKS_BAYT {
            self.toplam_bayt += paket.len();
            self.kareler.push(paket);
        } else {
            self.tasti = true;
        }
    }

    /// Snapshots packets to replay onto a freshly attached webview channel.
    /// Yeni bağlanan bir web görünümü kanalına yeniden oynatılacak paketlerin kopyasını alır.
    fn yeniden_oynatma_paketleri(&self) -> Vec<Vec<u8>> {
        let mut cikti = Vec::new();
        if let Some(oturum) = &self.son_oturum {
            cikti.push(oturum.clone());
        }
        if self.tasti {
            // Only send the keyframe and flag it so the decoder skips stale live deltas until the next keyframe.
            // Yalnızca anahtar kareyi gönder ve işaretle ki çözücü bir sonraki anahtar kareye kadar eski deltaları atlasın.
            if let Some(ilk) = self.kareler.first() {
                let mut kopya = ilk.clone();
                if kopya.len() > 1 {
                    kopya[1] |= IPC_BAYRAK_ANAHTAR_BEKLE;
                }
                cikti.push(kopya);
            }
        } else {
            cikti.extend(self.kareler.iter().cloned());
        }
        cikti
    }
}

/// Shared handle for one active in-app mirroring session.
/// Etkin bir uygulama içi yansıtma oturumunun paylaşılan tutamacı.
struct AkisTutamaci {
    seri: String,
    adb: Adb,
    durdur: watch::Sender<bool>,
    kontrol: Mutex<Option<mpsc::UnboundedSender<Vec<u8>>>>,
    ekran_boyutu: Mutex<Option<(u32, u32)>>,
    video_kanali: Mutex<Option<Channel<Response>>>,
    tampon: Mutex<GopTamponu>,
    forward_port: Mutex<Option<u16>>,
    ekran_kapali: Mutex<bool>,
    /// True once the first media frame has been handed to the client. Screen-off is only sent after this point
    /// (like scrcpy, which sends it once everything is set up), so a sleeping phone never leaves the user without a picture.
    /// İlk medya karesi istemciye verildiyse true. Ekran kapatma ancak bundan sonra gönderilir (scrcpy de her şey
    /// kurulduktan sonra gönderir); böylece uyuyan telefon kullanıcıyı görüntüsüz bırakmaz.
    ilk_kare_gitti: Mutex<bool>,
    /// The profile currently applied to this session; live changes update it (see `Akis::profil_degisti`).
    /// Bu oturumda şu an uygulanan profil; canlı değişiklikler bunu günceller (bkz. `Akis::profil_degisti`).
    profil: Mutex<Profil>,
    /// Running companion audio process, if any; kept here so the audio toggle can start/stop it mid-session.
    /// Çalışan eşlik eden ses süreci (varsa); ses anahtarı oturum sürerken başlatıp durdurabilsin diye burada tutulur.
    ses_sureci: Mutex<Option<YardimciSurec>>,
    scrcpy: PathBuf,
    baglanti: Baglanti,
}

/// What changed between two profiles that can be applied while a session is running.
/// İki profil arasında, oturum sürerken uygulanabilen değişiklikler.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct CanliFark {
    /// New audio setting, if it changed. / Ses ayarı değiştiyse yeni değeri.
    ses: Option<bool>,
    /// New "turn phone screen off" setting, if it changed. / "Telefon ekranını kapat" değiştiyse yeni değeri.
    ekrani_kapat: Option<bool>,
}

/// Compares the live-changeable settings. `uyanik_tut` is deliberately absent: it is a scrcpy server parameter fixed
/// at start, so it only applies to the next session.
/// Canlı değişebilen ayarları karşılaştırır. `uyanik_tut` bilerek yok: scrcpy sunucu parametresidir, başlangıçta
/// sabitlenir; yalnızca sonraki oturumda geçerli olur.
fn canli_fark(eski: &Profil, yeni: &Profil) -> CanliFark {
    CanliFark {
        ses: (eski.ses != yeni.ses).then_some(yeni.ses),
        ekrani_kapat: (eski.ekrani_kapat != yeni.ekrani_kapat).then_some(yeni.ekrani_kapat),
    }
}

impl AkisTutamaci {
    fn video_gonder(&self, paket: Vec<u8>) {
        let kanal = kilitle(&self.video_kanali).clone();
        if let Some(k) = kanal {
            let _ = k.send(Response::new(InvokeResponseBody::Raw(paket)));
        }
    }

    fn kontrol_gonder(&self, baytlar: Vec<u8>) -> Result<(), Hata> {
        let gonderen = kilitle(&self.kontrol).clone();
        match gonderen {
            Some(tx) => tx.send(baytlar).map_err(|_| Hata::CihazHazirDegil),
            None => Err(Hata::CihazHazirDegil),
        }
    }
}

/// Manages all active in-app mirroring sessions (one per device ID).
/// Bütün etkin uygulama içi yansıtma oturumlarını yönetir (cihaz kimliği başına bir tane).
#[derive(Default)]
pub struct Akis {
    oturumlar: Mutex<HashMap<String, Arc<AkisTutamaci>>>,
}

impl Akis {
    /// Device IDs currently mirrored inside the app. / Şu an uygulama içinde yansıtılan cihaz kimlikleri.
    pub fn etkinler(&self) -> HashSet<String> {
        kilitle(&self.oturumlar).keys().cloned().collect()
    }

    pub fn etkin_mi(&self, kimlik: &str) -> bool {
        kilitle(&self.oturumlar).contains_key(kimlik)
    }

    fn tutamac(&self, kimlik: &str) -> Result<Arc<AkisTutamaci>, Hata> {
        kilitle(&self.oturumlar).get(kimlik).cloned().ok_or(Hata::CihazHazirDegil)
    }

    /// Attaches a fresh webview `Channel` to an already-running background session and replays cached state.
    /// Arka planda süren bir oturuma yeni bir web görünümü kanalı bağlar ve önbellekteki durumu oynatır.
    pub fn kanali_bagla(&self, kimlik: &str, kanal: Channel<Response>) -> Result<(), Hata> {
        let t = self.tutamac(kimlik)?;
        let paketler = kilitle(&t.tampon).yeniden_oynatma_paketleri();
        *kilitle(&t.video_kanali) = Some(kanal.clone());
        for paket in paketler {
            let _ = kanal.send(Response::new(InvokeResponseBody::Raw(paket)));
        }
        Ok(())
    }

    /// Detaches the webview channel when the user navigates back to the device list (stream keeps running).
    /// Kullanıcı cihaz listesine dönünce web görünümü kanalını ayırır (akış arka planda sürer).
    pub fn kanali_ayir(&self, kimlik: &str) {
        if let Ok(t) = self.tutamac(kimlik) {
            *kilitle(&t.video_kanali) = None;
        }
    }

    /// Returns the latest `(width, height)` reported by the phone's session packet.
    /// Telefonun oturum paketinden gelen en son `(genişlik, yükseklik)` değerini döndürür.
    pub fn ekran_boyutu(&self, kimlik: &str) -> Option<(u32, u32)> {
        self.tutamac(kimlik).ok().and_then(|t| *kilitle(&t.ekran_boyutu))
    }

    /// Sends raw pre-encoded control bytes over the device's control socket.
    /// Önceden kodlanmış kontrol baytlarını cihazın kontrol soketinden gönderir.
    pub fn kontrol_gonder(&self, kimlik: &str, baytlar: Vec<u8>) -> Result<(), Hata> {
        self.tutamac(kimlik)?.kontrol_gonder(baytlar)
    }

    /// Applies live-changeable profile settings (audio, phone screen off) to a running session; no-op when the
    /// device is not mirrored in-app. Called from `profil_kaydet`, so no extra Tauri command is needed.
    /// Çalışan oturuma canlı değişebilen profil ayarlarını (ses, telefon ekranını kapat) uygular; cihaz uygulama
    /// içinde yansıtılmıyorsa hiçbir şey yapmaz. `profil_kaydet` içinden çağrılır, ek Tauri komutu gerekmez.
    pub fn profil_degisti(&self, kimlik: &str, yeni: &Profil) {
        let Ok(t) = self.tutamac(kimlik) else { return };
        let fark = {
            let mut mevcut = kilitle(&t.profil);
            let fark = canli_fark(&mevcut, yeni);
            *mevcut = yeni.clone();
            fark
        };
        match fark.ses {
            Some(true) => {
                let mut kilit = kilitle(&t.ses_sureci);
                if kilit.is_none() {
                    *kilit = Some(yansitma::ses_baslat(t.seri.clone(), t.adb.clone(), t.scrcpy.clone(), t.baglanti));
                }
            }
            Some(false) => {
                if let Some(ses) = kilitle(&t.ses_sureci).take() {
                    ses.durdur();
                }
            }
            None => {}
        }
        if let Some(kapat) = fark.ekrani_kapat {
            // Before the first frame the video loop applies the (already stored) profile itself; sending now would
            // blank the phone before the user sees anything. Afterwards the picture is flowing, so apply at once.
            // İlk kareden önce video döngüsü (zaten saklanan) profili kendisi uygular; şimdi göndermek kullanıcı
            // görüntü görmeden telefonu karartır. Sonrasında görüntü akıyor, hemen uygula.
            if !*kilitle(&t.ilk_kare_gitti) {
                return;
            }
            // Only mark the screen as off when the message could actually be queued, so teardown restores it.
            // İleti gerçekten kuyruğa girdiyse ekranı kapalı say; kapatma sırasında geri açılabilsin.
            if t.kontrol_gonder(kodla_ekran_gucu(!kapat)).is_ok() {
                *kilitle(&t.ekran_kapali) = kapat;
            }
        }
    }

    /// Stops one active in-app mirroring session. / Etkin bir uygulama içi yansıtma oturumunu durdurur.
    pub fn durdur(&self, kimlik: &str) -> bool {
        match kilitle(&self.oturumlar).get(kimlik).cloned() {
            Some(t) => {
                let _ = t.durdur.send(true);
                true
            }
            None => false,
        }
    }

    /// Stops every in-app mirroring session. Returns `true` if any session was active.
    /// Bütün uygulama içi yansıtma oturumlarını durdurur; etkin oturum varsa `true` döner.
    pub fn hepsini_durdur(&self) -> bool {
        let liste: Vec<Arc<AkisTutamaci>> = kilitle(&self.oturumlar).values().cloned().collect();
        for t in &liste {
            let _ = t.durdur.send(true);
        }
        !liste.is_empty()
    }

    /// Best-effort synchronous cleanup of any remaining `adb forward` rules right before process exit.
    /// Süreç kapanmadan hemen önce kalan `adb forward` kurallarının eşzamanlı son temizliği.
    pub fn cikis_forward_temizle(&self) {
        let liste: Vec<Arc<AkisTutamaci>> = kilitle(&self.oturumlar).values().cloned().collect();
        for t in liste {
            if let Some(port) = kilitle(&t.forward_port).take() {
                t.adb.forward_sil_senkron(&t.seri, port);
            }
        }
    }
}

struct OturumBilgisi {
    kimlik: String,
    seri: String,
    adb: Adb,
    scrcpy: PathBuf,
    sunucu_yolu: PathBuf,
    surum: String,
}

/// Starts an in-app mirroring session for a ready phone and streams video packets to `kanal`.
/// Hazır bir telefon için uygulama içi yansıtma oturumu başlatır ve video paketlerini `kanal`'a aktarır.
pub async fn baslat(
    app: AppHandle,
    uyg: Arc<Uygulama>,
    kimlik: String,
    kanal: Channel<Response>,
) -> Result<(), Hata> {
    // If already running in the background, just re-attach the new video channel instead of erroring.
    // Arka planda zaten sürüyorsa hata vermek yerine yeni video kanalını bağla.
    if uyg.akis.etkin_mi(&kimlik) {
        return uyg.akis.kanali_bagla(&kimlik, kanal);
    }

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
    let sunucu_yolu = adb::scrcpy_sunucu_bul(&scrcpy)
        .ok_or_else(|| Hata::Scrcpy("scrcpy-server dosyası bulunamadı".to_string()))?;
    let surum_ciktisi = adb::arac_ciktisi(&scrcpy, &["--version"])
        .await
        .ok_or_else(|| Hata::Scrcpy("scrcpy sürümü okunamadı".to_string()))?;
    let surum = adb::scrcpy_surumu_ayristir(&surum_ciktisi)
        .ok_or_else(|| Hata::Scrcpy("scrcpy sürüm satırı ayrıştırılamadı".to_string()))?;
    let profil = uyg.depo.profil(&kimlik);

    let baglanti = cihaz.baglanti;
    let (durdur_tx, durdur_rx) = watch::channel(false);
    let tutamac = Arc::new(AkisTutamaci {
        seri: seri.clone(),
        adb: adb.clone(),
        durdur: durdur_tx,
        kontrol: Mutex::new(None),
        ekran_boyutu: Mutex::new(None),
        video_kanali: Mutex::new(Some(kanal)),
        tampon: Mutex::new(GopTamponu::default()),
        forward_port: Mutex::new(None),
        ekran_kapali: Mutex::new(false),
        ilk_kare_gitti: Mutex::new(false),
        profil: Mutex::new(profil),
        ses_sureci: Mutex::new(None),
        scrcpy: scrcpy.clone(),
        baglanti,
    });

    {
        let mut oturumlar = kilitle(&uyg.akis.oturumlar);
        if oturumlar.contains_key(&kimlik) {
            return Err(Hata::ZatenYansitiliyor);
        }
        oturumlar.insert(kimlik.clone(), tutamac.clone());
    }
    uyg.tarama.uyandir();

    let bilgi = OturumBilgisi { kimlik, seri, adb, scrcpy, sunucu_yolu, surum };
    tauri::async_runtime::spawn(oturum_dongusu(app, uyg, bilgi, tutamac, durdur_rx));
    Ok(())
}

fn durum_yayinla(
    app: &AppHandle,
    kimlik: &str,
    asama: &'static str,
    deneme: Option<u32>,
    maks_deneme: Option<u32>,
    hata: Option<String>,
) {
    let _ = app.emit(
        "akis-durum",
        AkisDurumu { kimlik: kimlik.to_string(), asama, deneme, maks_deneme, hata },
    );
}

/// Main session loop: connects `scrcpy-server`, retries up to `EN_FAZLA_DENEME` (3) times if the socket
/// drops unexpectedly, and cleans up every child process and `adb forward` rule on exit.
/// Ana oturum döngüsü: `scrcpy-server`'ı başlatır, soket beklenmeden koparsa en çok `EN_FAZLA_DENEME` (3)
/// kez yeniden bağlanır ve çıkışta bütün alt süreçlerle `adb forward` kuralını temizler.
async fn oturum_dongusu(
    app: AppHandle,
    uyg: Arc<Uygulama>,
    bilgi: OturumBilgisi,
    tutamac: Arc<AkisTutamaci>,
    mut durdur: watch::Receiver<bool>,
) {
    let mut deneme: u32 = 0;
    let mut ilk_baglanti_oldu = false;

    let son_sonuc: (bool, Option<String>) = loop {
        if deneme == 0 {
            durum_yayinla(&app, &bilgi.kimlik, "baglaniyor", None, None, None);
        }

        let (baglandi, durduruldu, hata) = bir_kez_akis(&app, &bilgi, &tutamac, &mut durdur).await;
        if baglandi {
            ilk_baglanti_oldu = true;
            deneme = 0;
        }
        if durduruldu || *durdur.borrow() {
            break (true, None);
        }

        let yeniden_baglan = uyg.depo.ayarlar().yeniden_baglan;
        if !yeniden_baglan || !ilk_baglanti_oldu || deneme >= EN_FAZLA_DENEME {
            break (false, hata);
        }

        deneme += 1;
        durum_yayinla(
            &app,
            &bilgi.kimlik,
            "yenidenBaglaniyor",
            Some(deneme),
            Some(EN_FAZLA_DENEME),
            hata.clone(),
        );

        // Exponential backoff: 1 s, 2 s, 4 s so Wi-Fi has time to recover.
        // Üstel bekleme: 1 sn, 2 sn, 4 sn; Wi-Fi'ın toparlanmasına zaman tanır.
        let bekleme = Duration::from_secs(1 << (deneme - 1));
        tokio::select! {
            _ = tokio::time::sleep(bekleme) => {}
            _ = durdur.changed() => break (true, None),
        }

        // For an `ip:port` Wi-Fi serial, nudge `adb connect` (NEVER `adb reconnect`).
        // `ip:port` Wi-Fi serisi için `adb connect` dene (ASLA `adb reconnect` değil).
        if let Ok(adres) = bilgi.seri.parse::<SocketAddr>() {
            let _ = bilgi.adb.baglan(&adres.ip().to_string(), adres.port()).await;
        }
    };

    kilitle(&uyg.akis.oturumlar).remove(&bilgi.kimlik);

    let (durduruldu, hata) = son_sonuc;
    if durduruldu {
        durum_yayinla(&app, &bilgi.kimlik, "bitti", None, None, None);
    } else {
        durum_yayinla(&app, &bilgi.kimlik, "koptu", None, Some(EN_FAZLA_DENEME), hata);
    }
    uyg.tarama.uyandir();
}

/// Runs one full server connection: push jar -> `adb forward` -> spawn `app_process` -> connect video &
/// control TCP sockets -> handshake -> packet loop -> clean teardown.
/// Returns `(connected_once, stopped_by_user, error_message)`.
/// Tek bir sunucu bağlantısını yürütür: jar yükle -> `adb forward` -> `app_process` başlat -> video ve
/// kontrol TCP soketlerine bağlan -> el sıkışma -> paket döngüsü -> temiz kapatma.
/// `(en_az_bir_kez_baglandi, kullanici_durdurdu, hata_mesaji)` döner.
async fn bir_kez_akis(
    app: &AppHandle,
    bilgi: &OturumBilgisi,
    tutamac: &Arc<AkisTutamaci>,
    durdur: &mut watch::Receiver<bool>,
) -> (bool, bool, Option<String>) {
    // 1. Push scrcpy-server.jar to the phone. / 1. scrcpy-server.jar'ı telefona yükle.
    if let Err(e) = bilgi.adb.sunucu_yukle(&bilgi.seri, &bilgi.sunucu_yolu, SUNUCU_UZAK_YOL).await {
        return (false, *durdur.borrow(), Some(e.to_string()));
    }
    if *durdur.borrow() {
        return (false, true, None);
    }

    // 2. Pick a 31-bit random SCID and a free local TCP port, then set up `adb forward`.
    // 2. 31 bitlik rastgele SCID ve boş yerel TCP portu seç, sonra `adb forward` kur.
    let scid: u32 = rand::rng().random_range(1..=0x7fff_ffffu32);
    let scid_hex = format!("{scid:08x}");
    let soket_adi = format!("scrcpy_{scid_hex}");
    let port = match bos_yerel_port() {
        Ok(p) => p,
        Err(e) => return (false, false, Some(e.to_string())),
    };
    if let Err(e) = bilgi.adb.forward_ekle(&bilgi.seri, port, &soket_adi).await {
        return (false, *durdur.borrow(), Some(e.to_string()));
    }
    *kilitle(&tutamac.forward_port) = Some(port);

    // 3. Start scrcpy-server via `adb shell app_process` (argument array, no shell concatenation).
    // 3. `adb shell app_process` ile scrcpy-server'ı başlat (argüman dizisi, kabuk birleştirmesi yok).
    // Use the profile as it is now (it may have changed live since the session started, e.g. before a reconnect).
    // Profili şimdiki haliyle kullan (oturum başladığından beri canlı değişmiş olabilir; ör. yeniden bağlanmadan önce).
    let profil = kilitle(&tutamac.profil).clone();
    let args = sunucu_argumanlari(&bilgi.seri, &bilgi.surum, &scid_hex, &profil);
    let mut sunucu = match crate::ortam::komut(bilgi.adb.yol())
        .args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            forward_temizle(bilgi, tutamac, port).await;
            return (false, false, Some(e.to_string()));
        }
    };

    if let Some(akis) = sunucu.stdout.take() {
        gunluge_aktar(akis, "stdout");
    }
    if let Some(akis) = sunucu.stderr.take() {
        gunluge_aktar(akis, "stderr");
    }

    // 4. Connect video socket (with 1-byte dummy handshake) and then control socket.
    // 4. Video soketine (1 bayt dummy el sıkışmasıyla) ve ardından kontrol soketine bağlan.
    let (mut video, kontrol) = match soketlere_baglan(port, &mut sunucu, durdur).await {
        Ok(soketler) => soketler,
        Err(e) => {
            let _ = sunucu.kill().await;
            let _ = sunucu.wait().await;
            forward_temizle(bilgi, tutamac, port).await;
            return (false, *durdur.borrow(), Some(e.to_string()));
        }
    };

    // 5. Video socket metadata: 64 B device name + 4 B codec ID (`h264`).
    // 5. Video soketi üst verisi: 64 B aygıt adı + 4 B kodek kimliği (`h264`).
    let mut aygit_adi_buf = [0u8; AYGIT_ADI_UZUNLUK];
    if let Err(e) = video.read_exact(&mut aygit_adi_buf).await {
        let _ = sunucu.kill().await;
        let _ = sunucu.wait().await;
        forward_temizle(bilgi, tutamac, port).await;
        return (false, *durdur.borrow(), Some(format!("aygıt adı okunamadı: {e}")));
    }
    let aygit_adi = String::from_utf8_lossy(
        aygit_adi_buf.split(|&b| b == 0).next().unwrap_or(&aygit_adi_buf),
    );
    let mut kodek_buf = [0u8; 4];
    if let Err(e) = video.read_exact(&mut kodek_buf).await {
        let _ = sunucu.kill().await;
        let _ = sunucu.wait().await;
        forward_temizle(bilgi, tutamac, port).await;
        return (false, *durdur.borrow(), Some(format!("kodek kimliği okunamadı: {e}")));
    }
    let kodek_id = u32::from_be_bytes(kodek_buf);
    if kodek_id != KODEK_H264 {
        eprintln!(
            "[akis] beklenmeyen kodek kimliği: 0x{kodek_id:08x} (aygıt adı: '{aygit_adi}', beklenen h264 = 0x{KODEK_H264:08x})"
        );
        if kodek_id == 0 || kodek_id == 1 {
            let _ = sunucu.kill().await;
            let _ = sunucu.wait().await;
            forward_temizle(bilgi, tutamac, port).await;
            let neden = if kodek_id == 0 { "video akışı kapalı" } else { "video yapılandırma hatası" };
            return (false, false, Some(neden.to_string()));
        }
    }

    // 6. Wire control socket reader (drains device messages) and writer (serializes outgoing messages).
    // 6. Kontrol soketi okuyucusunu (aygıt mesajlarını boşaltır) ve yazıcısını (giden mesajları sıraya koyar) kur.
    let (mut kontrol_oku, mut kontrol_yaz) = kontrol.into_split();
    let kontrol_okuyucu = tauri::async_runtime::spawn(async move {
        // Drain device->client messages (clipboard events, acks) so the socket receive buffer never blocks.
        // Aygıt->istemci mesajlarını (pano olayları, onaylar) okuyup at ki soket alım tamponu tıkanmasın.
        let mut cop = [0u8; 4096];
        while let Ok(n) = kontrol_oku.read(&mut cop).await {
            if n == 0 {
                break;
            }
        }
    });

    let (kontrol_tx, mut kontrol_rx) = mpsc::unbounded_channel::<Vec<u8>>();
    let kontrol_yazici = tauri::async_runtime::spawn(async move {
        while let Some(mesaj) = kontrol_rx.recv().await {
            if kontrol_yaz.write_all(&mesaj).await.is_err() {
                break;
            }
        }
        let _ = kontrol_yaz.shutdown().await;
    });
    *kilitle(&tutamac.kontrol) = Some(kontrol_tx.clone());

    // Register virtual UHID keyboard ("rubycast"). Screen-off is NOT sent here: if it went out before the first video
    // frame, the phone would be dark (or locked) and no picture would arrive until the user woke it. It is sent from
    // the video loop after the first frame instead, like scrcpy's --turn-screen-off.
    // Sanal UHID klavyeyi ("rubycast") kaydet. Ekran kapatma burada GÖNDERİLMEZ: ilk video karesinden önce giderse
    // telefon kararır (ya da kilitlenir) ve kullanıcı uyandırana kadar görüntü gelmez. Bunun yerine scrcpy'nin
    // --turn-screen-off'u gibi, ilk kareden sonra video döngüsünden gönderilir.
    let _ = kontrol_tx.send(kodla_uhid_olustur(UHID_KLAVYE_ID, UHID_KLAVYE_ADI, &UHID_RAPOR_TANIMI));
    *kilitle(&tutamac.ilk_kare_gitti) = false;

    // Start companion audio player if enabled in profile.
    // Profilde açıksa eşlik eden ses oynatıcısını başlat.
    if profil.ses {
        *kilitle(&tutamac.ses_sureci) = Some(yansitma::ses_baslat(
            bilgi.seri.clone(),
            bilgi.adb.clone(),
            bilgi.scrcpy.clone(),
            tutamac.baglanti,
        ));
    }

    durum_yayinla(app, &bilgi.kimlik, "bagli", None, None, None);

    // 7. Video packet loop: read 12-byte header + payload, prepend config to next frame, stream via Channel.
    // 7. Video paket döngüsü: 12 baytlık başlık + yük oku, config'i sonraki karenin önüne ekle, Channel ile gönder.
    let mut bekleyen_config: Option<Vec<u8>> = None;
    let mut son_config: Option<Vec<u8>> = None;
    let mut ilk_paket = true;
    let mut durduruldu = false;
    let mut hata: Option<String> = None;

    loop {
        let mut baslik_buf = [0u8; 12];
        let okuma = tokio::select! {
            r = video.read_exact(&mut baslik_buf) => r,
            _ = durdur.changed() => {
                durduruldu = true;
                break;
            }
        };
        if let Err(e) = okuma {
            hata = Some(format!("video akışı kesildi: {e}"));
            break;
        }

        let baslik = paket_basligi_ayristir(baslik_buf);
        if ilk_paket {
            ilk_paket = false;
            if !matches!(baslik, PaketBasligi::Oturum { .. }) {
                eprintln!("[akis] uyarı: ilk paket oturum paketi değil: {:02x?}", baslik_buf);
            }
        }

        match baslik {
            PaketBasligi::Oturum { genislik, yukseklik } => {
                *kilitle(&tutamac.ekran_boyutu) = Some((genislik, yukseklik));
                let ipc = ipc_oturum_paketi(genislik, yukseklik);
                kilitle(&tutamac.tampon).oturum_kaydet(ipc.clone());
                tutamac.video_gonder(ipc);
            }
            PaketBasligi::Yapilandirma { boyut } => {
                let len = boyut as usize;
                if len > MAKS_PAKET_BOYUTU {
                    hata = Some(format!("geçersiz yapılandırma paketi boyutu: {len}"));
                    break;
                }
                let mut yuk = vec![0u8; len];
                let okuma = tokio::select! {
                    r = video.read_exact(&mut yuk) => r,
                    _ = durdur.changed() => {
                        durduruldu = true;
                        break;
                    }
                };
                if let Err(e) = okuma {
                    hata = Some(format!("yapılandırma paketi okunamadı: {e}"));
                    break;
                }
                son_config = Some(yuk.clone());
                bekleyen_config = Some(yuk);
            }
            PaketBasligi::Kare { anahtar, pts_us, boyut } => {
                let len = boyut as usize;
                if len > MAKS_PAKET_BOYUTU {
                    hata = Some(format!("geçersiz kare boyutu: {len}"));
                    break;
                }
                let mut yuk = vec![0u8; len];
                let okuma = tokio::select! {
                    r = video.read_exact(&mut yuk) => r,
                    _ = durdur.changed() => {
                        durduruldu = true;
                        break;
                    }
                };
                if let Err(e) = okuma {
                    hata = Some(format!("video karesi okunamadı: {e}"));
                    break;
                }

                // Prepend pending SPS/PPS config to the next media packet; for keyframes without a fresh
                // config packet, also prepend the last SPS/PPS so every keyframe is self-contained for replay.
                // Bekleyen SPS/PPS yapılandırmasını sonraki medya paketinin önüne ekle; taze config olmadan
                // gelen anahtar karelerde son SPS/PPS'i ekleyerek her anahtar kareyi kendi kendine yeterli kıl.
                let on_ek = bekleyen_config.take().or_else(|| {
                    if anahtar && !sps_ile_basliyor_mu(&yuk) {
                        son_config.clone()
                    } else {
                        None
                    }
                });
                let ipc = ipc_kare_paketi(anahtar, pts_us, on_ek.as_deref(), &yuk);
                kilitle(&tutamac.tampon).kare_kaydet(anahtar, ipc.clone());
                tutamac.video_gonder(ipc);

                // First media frame delivered: now it is safe to turn the phone screen off. The flag is set before
                // reading the profile so a concurrent live change (`profil_degisti`) is never lost.
                // İlk medya karesi teslim edildi: telefon ekranını kapatmak artık güvenli. Bayrak, profil okunmadan
                // önce kurulur; böylece eşzamanlı canlı değişiklik (`profil_degisti`) kaybolmaz.
                let ilk_kare = {
                    let mut bayrak = kilitle(&tutamac.ilk_kare_gitti);
                    !std::mem::replace(&mut *bayrak, true)
                };
                if ilk_kare {
                    let kapat = kilitle(&tutamac.profil).ekrani_kapat;
                    if kapat && !*kilitle(&tutamac.ekran_kapali) && kontrol_tx.send(kodla_ekran_gucu(false)).is_ok() {
                        *kilitle(&tutamac.ekran_kapali) = true;
                    }
                }
            }
        }
    }

    // 8. Clean teardown: release held keys, destroy UHID keyboard, restore phone screen power, stop audio,
    //    kill our server child process, and remove ONLY our `adb forward` rule.
    // 8. Temiz kapatma: basılı tuşları bırak, UHID klavyeyi kaldır, telefon ekranını geri aç, sesi durdur,
    //    sunucu alt sürecimizi öldür ve YALNIZCA kendi `adb forward` kuralımızı sil.
    let _ = kontrol_tx.send(kodla_uhid_girdi(UHID_KLAVYE_ID, &[0u8; 8]));
    let _ = kontrol_tx.send(kodla_uhid_yok_et(UHID_KLAVYE_ID));
    if *kilitle(&tutamac.ekran_kapali) {
        let _ = kontrol_tx.send(kodla_ekran_gucu(true));
        *kilitle(&tutamac.ekran_kapali) = false;
    }
    *kilitle(&tutamac.kontrol) = None;
    drop(kontrol_tx);
    let _ = tokio::time::timeout(Duration::from_millis(200), kontrol_yazici).await;
    kontrol_okuyucu.abort();

    if let Some(ses) = kilitle(&tutamac.ses_sureci).take() {
        ses.durdur();
    }
    let _ = sunucu.kill().await;
    let _ = sunucu.wait().await;
    forward_temizle(bilgi, tutamac, port).await;

    (true, durduruldu, hata)
}

async fn forward_temizle(bilgi: &OturumBilgisi, tutamac: &Arc<AkisTutamaci>, port: u16) {
    let kaldir = {
        let mut p = kilitle(&tutamac.forward_port);
        if *p == Some(port) {
            *p = None;
            true
        } else {
            false
        }
    };
    if kaldir {
        let _ = bilgi.adb.forward_sil(&bilgi.seri, port).await;
    }
}

/// Checks whether an Annex B H.264 buffer already begins with an SPS NAL unit (type 7).
/// Bir Annex B H.264 tamponunun zaten bir SPS NAL birimiyle (tür 7) başlayıp başlamadığını denetler.
fn sps_ile_basliyor_mu(veri: &[u8]) -> bool {
    if veri.len() >= 5 && veri[0..4] == [0, 0, 0, 1] {
        return (veri[4] & 0x1f) == 7;
    }
    if veri.len() >= 4 && veri[0..3] == [0, 0, 1] {
        return (veri[3] & 0x1f) == 7;
    }
    false
}

/// Builds the argument array for starting `com.genymobile.scrcpy.Server` over `adb shell`.
/// `adb shell` üzerinden `com.genymobile.scrcpy.Server` başlatma argüman dizisini oluşturur.
fn sunucu_argumanlari(seri: &str, surum: &str, scid_hex: &str, profil: &Profil) -> Vec<String> {
    let bit_hizi_bps = u64::from(profil.otomatik_bit_hizi_mbps()) * 1_000_000;
    vec![
        "-s".into(),
        seri.into(),
        "shell".into(),
        format!("CLASSPATH={SUNUCU_UZAK_YOL}"),
        "app_process".into(),
        "/".into(),
        "com.genymobile.scrcpy.Server".into(),
        surum.into(),
        format!("scid={scid_hex}"),
        "log_level=info".into(),
        "tunnel_forward=true".into(),
        "audio=false".into(),
        "video_codec=h264".into(),
        format!("max_size={}", profil.maks_boyut),
        format!("max_fps={}", profil.fps),
        format!("video_bit_rate={bit_hizi_bps}"),
        format!("stay_awake={}", profil.uyanik_tut),
        // Wake a sleeping phone before streaming (the server presses POWER only when the screen is off). Default is
        // already true, but being explicit keeps behaviour stable if scrcpy ever changes it.
        // Uyuyan telefonu akıştan önce uyandır (sunucu yalnızca ekran kapalıysa GÜÇ tuşuna basar). Varsayılan zaten
        // true; açıkça yazmak scrcpy ileride değiştirse de davranışı sabit tutar.
        "power_on=true".into(),
        "power_off_on_close=false".into(),
    ]
}

/// Finds an unused local TCP port by binding `127.0.0.1:0` briefly.
/// `127.0.0.1:0`'a kısa süreliğine bağlanarak boş bir yerel TCP portu bulur.
fn bos_yerel_port() -> Result<u16, Hata> {
    let dinleyici =
        TcpListener::bind(("127.0.0.1", 0)).map_err(|e| Hata::Ic(format!("yerel port bulunamadı: {e}")))?;
    Ok(dinleyici.local_addr().map_err(|e| Hata::Ic(e.to_string()))?.port())
}

/// Connects to `scrcpy-server` over the forwarded local TCP port (1st = video with 1-byte dummy, 2nd = control).
/// Because `adb forward` accepts TCP connections before the phone server is listening and then immediately
/// closes them, reading the 1-byte dummy proves the server actually accepted the video socket.
/// Forward edilmiş yerel TCP portu üzerinden `scrcpy-server`'a bağlanır (1. = 1 bayt dummy'li video, 2. = kontrol).
/// `adb forward`, telefondaki sunucu dinlemeye başlamadan TCP bağlantısını kabul edip hemen kapattığı için
/// 1 baytlık dummy'yi okumak sunucunun video soketini gerçekten kabul ettiğini kanıtlar.
async fn soketlere_baglan(
    port: u16,
    sunucu: &mut Child,
    durdur: &mut watch::Receiver<bool>,
) -> Result<(TcpStream, TcpStream), Hata> {
    let baslangic = Instant::now();
    loop {
        if *durdur.borrow() {
            return Err(Hata::Scrcpy("iptal edildi".into()));
        }
        if let Ok(Some(cikis)) = sunucu.try_wait() {
            return Err(Hata::Scrcpy(format!("scrcpy-server kapandı ({cikis})")));
        }

        if let Ok(mut video) = TcpStream::connect(("127.0.0.1", port)).await {
            let _ = video.set_nodelay(true);
            let mut dummy = [0u8; 1];
            let okuma = tokio::select! {
                r = tokio::time::timeout(Duration::from_millis(500), video.read_exact(&mut dummy)) => r,
                _ = durdur.changed() => return Err(Hata::Scrcpy("iptal edildi".into())),
            };
            if matches!(okuma, Ok(Ok(_))) {
                // Server is ready and accepted the video socket; now open the control socket.
                // Sunucu hazır ve video soketini kabul etti; şimdi kontrol soketini aç.
                let kontrol = TcpStream::connect(("127.0.0.1", port))
                    .await
                    .map_err(|e| Hata::Scrcpy(format!("kontrol soketi açılamadı: {e}")))?;
                let _ = kontrol.set_nodelay(true);
                return Ok((video, kontrol));
            }
        }

        if baslangic.elapsed() >= BAGLANTI_ZAMAN_ASIMI {
            return Err(Hata::ZamanAsimi);
        }
        tokio::select! {
            _ = tokio::time::sleep(BAGLANTI_ARALIGI) => {}
            _ = durdur.changed() => return Err(Hata::Scrcpy("iptal edildi".into())),
        }
    }
}

fn gunluge_aktar<R: AsyncRead + Unpin + Send + 'static>(akis: R, etiket: &'static str) {
    tauri::async_runtime::spawn(async move {
        let mut satirlar = BufReader::new(akis).lines();
        while let Ok(Some(satir)) = satirlar.next_line().await {
            let s = satir.trim();
            if !s.is_empty() {
                eprintln!("[akis/{etiket}] {s}");
            }
        }
    });
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn canli_fark_yalniz_degisenleri_verir() {
        let eski = Profil::default();
        assert_eq!(canli_fark(&eski, &eski), CanliFark::default());

        let yeni = Profil { ses: false, ekrani_kapat: true, uyanik_tut: false, ..Profil::default() };
        // uyanik_tut is not live-changeable, so it never shows up. / uyanik_tut canlı değişmez, görünmez.
        assert_eq!(canli_fark(&eski, &yeni), CanliFark { ses: Some(false), ekrani_kapat: Some(true) });

        let sadece_ses = Profil { ses: false, ..Profil::default() };
        assert_eq!(canli_fark(&eski, &sadece_ses), CanliFark { ses: Some(false), ekrani_kapat: None });
    }

    #[test]
    fn sunucu_argumanlari_telefonu_uyandirir() {
        // power_on=true makes the server wake a sleeping phone before streaming. / Sunucu uyuyan telefonu akıştan önce uyandırır.
        let args = sunucu_argumanlari("seri", "3.0", "0000abcd", &Profil::default());
        assert!(args.contains(&"power_on=true".to_string()));
    }

    #[test]
    fn oturum_paketi_ayristirma() {
        // Bit 63 = 1, bytes 4..8 = 1080, bytes 8..12 = 2400
        let mut ham = [0u8; 12];
        ham[0] = 0x80;
        ham[4..8].copy_from_slice(&1080u32.to_be_bytes());
        ham[8..12].copy_from_slice(&2400u32.to_be_bytes());
        assert_eq!(
            paket_basligi_ayristir(ham),
            PaketBasligi::Oturum { genislik: 1080, yukseklik: 2400 }
        );
    }

    #[test]
    fn config_ve_kare_paketleri_ayristirma() {
        // Config packet: bit 62 = 1, size = 34
        let mut cfg = [0u8; 12];
        cfg[0] = 0x40;
        cfg[8..12].copy_from_slice(&34u32.to_be_bytes());
        assert_eq!(paket_basligi_ayristir(cfg), PaketBasligi::Yapilandirma { boyut: 34 });

        // Keyframe packet: bit 61 = 1, PTS = 1_234_567 µs, size = 65536
        let pts: u64 = 1_234_567;
        let ust = (1u64 << 61) | pts;
        let mut key = [0u8; 12];
        key[0..8].copy_from_slice(&ust.to_be_bytes());
        key[8..12].copy_from_slice(&65536u32.to_be_bytes());
        assert_eq!(
            paket_basligi_ayristir(key),
            PaketBasligi::Kare { anahtar: true, pts_us: 1_234_567, boyut: 65536 }
        );

        // Delta frame: all flag bits 0, PTS = 9_999, size = 1024
        let mut delta = [0u8; 12];
        delta[0..8].copy_from_slice(&9_999u64.to_be_bytes());
        delta[8..12].copy_from_slice(&1024u32.to_be_bytes());
        assert_eq!(
            paket_basligi_ayristir(delta),
            PaketBasligi::Kare { anahtar: false, pts_us: 9_999, boyut: 1024 }
        );
    }

    #[test]
    fn kontrol_mesaj_kodlama() {
        // INJECT_KEYCODE (14 B): type 0, down, Home (3), repeat 0, meta 0
        let tus = kodla_tus(0, 3, 0, 0);
        assert_eq!(tus.len(), 14);
        assert_eq!(&tus[0..6], &[0, 0, 0, 0, 0, 3]);

        // INJECT_TOUCH_EVENT (32 B): type 2, down, mouse pointer (-1), (100, 200), 1080x2400, pressure 0xffff, left=1
        let dok = kodla_dokunma(0, 100, 200, 1080, 2400, 0xffff, 1, 1);
        assert_eq!(dok.len(), 32);
        assert_eq!(dok[0], 2);
        assert_eq!(dok[1], 0);
        assert_eq!(&dok[2..10], &[0xff; 8]);
        assert_eq!(&dok[10..14], &100i32.to_be_bytes());
        assert_eq!(&dok[14..18], &200i32.to_be_bytes());
        assert_eq!(&dok[18..20], &1080u16.to_be_bytes());
        assert_eq!(&dok[20..22], &2400u16.to_be_bytes());
        assert_eq!(&dok[22..24], &[0xff, 0xff]);
        assert_eq!(&dok[24..28], &1u32.to_be_bytes());
        assert_eq!(&dok[28..32], &1u32.to_be_bytes());

        // INJECT_SCROLL_EVENT (21 B): type 3, hscroll=16.0 -> 0x7fff, vscroll=-16.0 -> -0x7fff
        let kay = kodla_kaydirma(50, 60, 1080, 2400, 16.0, -16.0, 0);
        assert_eq!(kay.len(), 21);
        assert_eq!(kay[0], 3);
        assert_eq!(i16::from_be_bytes([kay[13], kay[14]]), 0x7fff);
        assert_eq!(i16::from_be_bytes([kay[15], kay[16]]), -0x7fff);

        // BACK_OR_SCREEN_ON (2 B), SET_DISPLAY_POWER (2 B), OPEN_HARD_KEYBOARD_SETTINGS (1 B)
        assert_eq!(kodla_geri_veya_ekran_ac(0), vec![4, 0]);
        assert_eq!(kodla_ekran_gucu(false), vec![10, 0]);
        assert_eq!(kodla_ekran_gucu(true), vec![10, 1]);
        assert_eq!(kodla_klavye_ayari_ac(), vec![15]);

        // UHID_CREATE, UHID_INPUT, UHID_DESTROY
        let uhid_c = kodla_uhid_olustur(1, b"rubycast", &UHID_RAPOR_TANIMI);
        assert_eq!(uhid_c.len(), 1 + 2 + 2 + 2 + 1 + 8 + 2 + 63);
        assert_eq!(uhid_c[0], 12);
        assert_eq!(u16::from_be_bytes([uhid_c[1], uhid_c[2]]), 1);
        assert_eq!(uhid_c[7], 8);
        assert_eq!(&uhid_c[8..16], b"rubycast");
        assert_eq!(u16::from_be_bytes([uhid_c[16], uhid_c[17]]), 63);

        let uhid_i = kodla_uhid_girdi(1, &[0x02, 0, 0x04, 0, 0, 0, 0, 0]);
        assert_eq!(uhid_i, vec![13, 0, 1, 0, 8, 0x02, 0, 0x04, 0, 0, 0, 0, 0]);
        assert_eq!(kodla_uhid_yok_et(1), vec![14, 0, 1]);
    }

    #[test]
    fn ipc_paketleri() {
        let oturum = ipc_oturum_paketi(1080, 2400);
        assert_eq!(oturum.len(), 16);
        assert_eq!(oturum[0], IPC_TUR_OTURUM);
        assert_eq!(u32::from_be_bytes(oturum[4..8].try_into().unwrap()), 1080);
        assert_eq!(u32::from_be_bytes(oturum[8..12].try_into().unwrap()), 2400);

        let kare = ipc_kare_paketi(true, 500_000, Some(&[0, 0, 0, 1, 0x67]), &[0, 0, 0, 1, 0x65]);
        assert_eq!(kare.len(), 16 + 10);
        assert_eq!(kare[0], IPC_TUR_KARE);
        assert_eq!(kare[1], IPC_BAYRAK_ANAHTAR);
        assert_eq!(u64::from_be_bytes(kare[8..16].try_into().unwrap()), 500_000);
        assert_eq!(&kare[16..], &[0, 0, 0, 1, 0x67, 0, 0, 0, 1, 0x65]);
    }
}
