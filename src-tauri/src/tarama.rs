//! Device discovery: mDNS (`_adb-tls-connect` / `_adb-tls-pairing`) + `adb devices -l` every 2 s, merged into ONE
//! device list. When the list changes, the web view gets a `cihazlar` event.
//! Cihaz bulma: mDNS (`_adb-tls-connect` / `_adb-tls-pairing`) + 2 sn'de bir `adb devices -l`, TEK bir cihaz
//! listesinde birleştirilir. Liste değişince web görünümü bir `cihazlar` olayı alır.
//!
//! What the two services mean (Android 11+ wireless debugging):
//! - `_adb-tls-connect`: wireless debugging is ON; this is the port `adb connect` needs (it changes every time).
//! - `_adb-tls-pairing`: the phone is showing a pairing screen (QR or 6-digit code) right now; this is the `adb pair` port.
//!
//! İki servisin anlamı (Android 11+ kablosuz hata ayıklama):
//! - `_adb-tls-connect`: kablosuz hata ayıklama AÇIK; `adb connect`in istediği port budur (her açılışta değişir).
//! - `_adb-tls-pairing`: telefon şu an bir eşleştirme ekranı gösteriyor (QR ya da 6 haneli kod); `adb pair` portu budur.
//!
//! The device ID ("kimlik") is the phone's serial taken from the mDNS instance name `adb-<serial>-<random>`, so the
//! same phone keeps the same ID (and the same profile) when its IP or port changes. Without mDNS we fall back to the IP.
//! Cihaz kimliği, mDNS örnek adındaki `adb-<seri>-<rastgele>` içinden alınan telefon serisidir; böylece aynı telefon
//! IP'si ya da portu değişse de aynı kimliği (ve aynı profili) korur. mDNS yoksa IP'ye düşeriz.

use std::collections::{HashMap, HashSet};
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use mdns_sd::{ServiceDaemon, ServiceEvent};
use serde::Serialize;
use tauri::{AppHandle, Emitter};
use tokio::sync::Notify;

use crate::adb::AdbCihazi;
use crate::depo::{simdi_ms, BilinenCihaz};
use crate::eslestirme::{self, QR_ONEKI};
use crate::{kilitle, Uygulama};

pub const BAGLANTI_SERVISI: &str = "_adb-tls-connect._tcp.local.";
pub const ESLESTIRME_SERVISI: &str = "_adb-tls-pairing._tcp.local.";
const TARAMA_ARALIGI: Duration = Duration::from_secs(2);
/// Do not retry an automatic `adb connect` to the same phone more often than this (a phone that lost its pairing would
/// otherwise be hammered every 2 s).
/// Aynı telefona otomatik `adb connect`i bundan sık deneme (eşleşmesini kaybetmiş bir telefon yoksa 2 sn'de bir dövülürdü).
const OTOMATIK_DENEME_ARALIGI_MS: u64 = 30_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Baglanti {
    Wifi,
    Usb,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum CihazDurumu {
    Hazir,
    Eslesmemis,
    EslestirmeBekliyor,
    Baglaniyor,
    Yetkisiz,
    Ulasilamiyor,
    Yansitiliyor,
    Kamerada,
}

/// One row of the device list (what the web view sees, camelCase). / Cihaz listesinin bir satırı (web görünümünün
/// gördüğü, camelCase).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Cihaz {
    pub kimlik: String,
    pub ad: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    pub baglanti: Baglanti,
    /// "ip:port"
    #[serde(skip_serializing_if = "Option::is_none")]
    pub adres: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eslestirme_portu: Option<u16>,
    pub durum: CihazDurumu,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub son_gorulme: Option<u64>,
    pub bilinen: bool,
    /// The adb serial for `-s` (backend only). / `-s` için adb serisi (yalnızca arka uçta).
    #[serde(skip)]
    pub seri: Option<String>,
    /// IPv4 of a Wi-Fi phone (backend only). / Wi-Fi telefonunun IPv4'ü (yalnızca arka uçta).
    #[serde(skip)]
    pub ip: Option<Ipv4Addr>,
}

/// A resolved mDNS service (IPv4 only). / Çözülmüş bir mDNS servisi (yalnızca IPv4).
#[derive(Debug, Clone)]
pub struct MdnsServisi {
    /// Instance name, e.g. `adb-38291FDH-AbCdEf` or `rubycast-qwerty`. / Örnek adı.
    pub ornek: String,
    pub ip: Ipv4Addr,
    pub port: u16,
    /// Host name, e.g. `Android.local.` / Makine adı.
    pub makine: String,
}

#[derive(Default)]
struct MdnsKayitlari {
    /// full name → service / tam ad → servis
    baglanti: HashMap<String, MdnsServisi>,
    eslestirme: HashMap<String, MdnsServisi>,
}

#[derive(Default)]
pub struct Tarama {
    mdns: Mutex<MdnsKayitlari>,
    /// Why mDNS could not start, if it could not. / mDNS başlayamadıysa nedeni.
    mdns_hatasi: Mutex<Option<String>>,
    /// Last good `adb devices` answer (kept when one call times out, so rows do not flicker).
    /// Son sağlam `adb devices` yanıtı (bir çağrı zaman aşımına uğrayınca satırlar titremesin diye saklanır).
    son_adb: Mutex<Vec<AdbCihazi>>,
    /// Last published list. / En son yayınlanan liste.
    liste: Mutex<Vec<Cihaz>>,
    /// IDs with an `adb connect` in flight. / `adb connect`i sürmekte olan kimlikler.
    baglaniyor: Mutex<HashSet<String>>,
    /// ID → time of the last automatic connect attempt. / Kimlik → son otomatik bağlanma denemesinin zamanı.
    son_deneme: Mutex<HashMap<String, u64>>,
    /// Wakes the scan loop early (mDNS event, refresh button, finished connect). / Tarama döngüsünü erken uyandırır.
    uyandirici: Notify,
}

impl Tarama {
    /// Asks for a scan right away instead of waiting for the next 2 s tick. `notify_one` keeps a permit when nobody is
    /// waiting, so a wake-up is never lost.
    /// Sonraki 2 sn'yi beklemeden hemen tarama ister. `notify_one`, bekleyen yoksa izni saklar; uyandırma kaybolmaz.
    pub fn uyandir(&self) {
        self.uyandirici.notify_one();
    }

    pub fn mdns_calisiyor(&self) -> bool {
        kilitle(&self.mdns_hatasi).is_none()
    }

    pub fn liste(&self) -> Vec<Cihaz> {
        kilitle(&self.liste).clone()
    }

    pub fn cihaz(&self, kimlik: &str) -> Option<Cihaz> {
        kilitle(&self.liste).iter().find(|c| c.kimlik == kimlik).cloned()
    }

    /// The connect service (current `adb connect` port) of an IP, if the phone advertises one.
    /// Bir IP'nin bağlantı servisi (güncel `adb connect` portu), telefon yayınlıyorsa.
    pub fn baglanti_servisi(&self, ip: Ipv4Addr) -> Option<MdnsServisi> {
        kilitle(&self.mdns).baglanti.values().find(|s| s.ip == ip).cloned()
    }

    /// The ID a Wi-Fi phone at this IP gets in the list (same rule as the merge below).
    /// Bu IP'deki bir Wi-Fi telefonunun listede aldığı kimlik (aşağıdaki birleştirmeyle aynı kural).
    pub fn kimlik_bul(&self, ip: Ipv4Addr, bilinenler: &[BilinenCihaz]) -> String {
        let servisler: Vec<MdnsServisi> = kilitle(&self.mdns).baglanti.values().cloned().collect();
        ip_kimligi(ip, &servisler, bilinenler)
    }

    pub fn baglaniyor_ekle(&self, kimlik: &str) {
        kilitle(&self.baglaniyor).insert(kimlik.to_string());
        self.uyandir();
    }

    pub fn baglaniyor_cikar(&self, kimlik: &str) {
        kilitle(&self.baglaniyor).remove(kimlik);
        self.uyandir();
    }

    /// True (and remembers the time) if an automatic connect may be tried now. / Şimdi otomatik bağlantı denenebilirse
    /// true (ve zamanı hatırlar).
    fn denenebilir(&self, kimlik: &str, simdi: u64) -> bool {
        let mut son = kilitle(&self.son_deneme);
        match son.get(kimlik) {
            Some(t) if simdi.saturating_sub(*t) < OTOMATIK_DENEME_ARALIGI_MS => false,
            _ => {
                son.insert(kimlik.to_string(), simdi);
                true
            }
        }
    }
}

/// Starts mDNS browsing and the 2-second scan loop. / mDNS taramasını ve 2 saniyelik tarama döngüsünü başlatır.
pub fn baslat(app: AppHandle, uyg: Arc<Uygulama>) {
    mdns_baslat(app.clone(), uyg.clone());
    tauri::async_runtime::spawn(async move {
        loop {
            yenile(&app, &uyg).await;
            tokio::select! {
                _ = tokio::time::sleep(TARAMA_ARALIGI) => {}
                _ = uyg.tarama.uyandirici.notified() => {}
            }
        }
    });
}

/// One scan: ask adb, merge with mDNS and the known phones, publish if changed. Returns the new list.
/// Bir tarama: adb'ye sor, mDNS ve bilinen telefonlarla birleştir, değiştiyse yayınla. Yeni listeyi döndürür.
pub async fn yenile(app: &AppHandle, uyg: &Arc<Uygulama>) -> Vec<Cihaz> {
    let t = &uyg.tarama;
    let cevap = match uyg.adb() {
        Ok(adb) => adb.cihazlar().await.ok(),
        // No adb at all: there is nothing to keep. / Hiç adb yok: saklanacak bir şey yok.
        Err(_) => Some(Vec::new()),
    };
    let adb_listesi = match cevap {
        Some(liste) => {
            *kilitle(&t.son_adb) = liste.clone();
            liste
        }
        None => kilitle(&t.son_adb).clone(),
    };

    let (liste, otomatik) = birlestir(uyg, &adb_listesi);

    for (kimlik, ip, port) in otomatik {
        otomatik_baglan(uyg.clone(), kimlik, ip, port);
    }

    let degisti = {
        let mut eski = kilitle(&t.liste);
        if *eski != liste {
            *eski = liste.clone();
            true
        } else {
            false
        }
    };
    if degisti {
        let _ = app.emit("cihazlar", liste.clone());
    }
    liste
}

/// The merge rules (see the task file): / Birleştirme kuralları (bkz. görev dosyası):
/// 1. `adb devices`: `device` → ready, `unauthorized` → waiting for the permission on the phone. USB rows first, so a
///    phone that is on the cable AND on Wi-Fi shows up once.
/// 2. mDNS connect service that adb does not list: known phone → automatic `adb connect` (if the setting is on),
///    otherwise "not paired". A pairing service on the same IP fills `eslestirmePortu`.
/// 3. A pairing service alone (phone shows the "pair with code" screen before its connect service was seen).
/// 4. Known phones not visible now → unreachable ("Recently used").
///
/// Returns the list and the automatic connects to start.
/// 1. `adb devices`: `device` → hazır, `unauthorized` → telefonda izin bekliyor. Önce USB satırları; kabloda VE Wi-Fi'da
///    olan bir telefon bir kez görünsün.
/// 2. adb'nin listelemediği mDNS bağlantı servisi: bilinen telefon → otomatik `adb connect` (ayar açıksa), değilse
///    "eşleşmemiş". Aynı IP'de eşleştirme servisi varsa `eslestirmePortu` dolar.
/// 3. Tek başına eşleştirme servisi (telefon, bağlantı servisi görülmeden "kodla eşleştir" ekranını açmış).
/// 4. Şu an görünmeyen bilinen telefonlar → ulaşılamıyor ("Son kullanılanlar").
///
/// Listeyi ve başlatılacak otomatik bağlantıları döndürür.
fn birlestir(uyg: &Arc<Uygulama>, adb_listesi: &[AdbCihazi]) -> (Vec<Cihaz>, Vec<(String, Ipv4Addr, u16)>) {
    let t = &uyg.tarama;
    let ayarlar = uyg.depo.ayarlar();
    let mut bilinenler = uyg.depo.bilinenler();
    let mut yansitilanlar = uyg.yansitma.etkinler();
    yansitilanlar.extend(uyg.akis.etkinler());
    let kameralar = uyg.kamera.etkinler();
    let baglaniyor = kilitle(&t.baglaniyor).clone();
    let (baglanti_servisleri, eslestirme_servisleri) = {
        let m = kilitle(&t.mdns);
        (m.baglanti.values().cloned().collect::<Vec<_>>(), m.eslestirme.values().cloned().collect::<Vec<_>>())
    };
    let simdi = simdi_ms();

    let mut liste: Vec<Cihaz> = Vec::new();
    let mut gorulen_ipler: HashSet<Ipv4Addr> = HashSet::new();
    let mut otomatik = Vec::new();
    let eslestirme_portu = |ip: Option<Ipv4Addr>| -> Option<u16> {
        let ip = ip?;
        eslestirme_servisleri.iter().find(|s| s.ip == ip && !s.ornek.starts_with(QR_ONEKI)).map(|s| s.port)
    };

    // 1) adb devices (USB first: `false < true`). / 1) adb devices (önce USB: `false < true`).
    let mut sirali: Vec<&AdbCihazi> = adb_listesi.iter().collect();
    sirali.sort_by_key(|c| c.wifi);
    for c in sirali {
        let (kimlik, ip) = if c.wifi { wifi_kimligi(&c.seri, &baglanti_servisleri, &bilinenler) } else { (c.seri.clone(), None) };
        if liste.iter().any(|x| x.kimlik == kimlik) {
            continue;
        }
        if let Some(ip) = ip {
            gorulen_ipler.insert(ip);
        }
        let mut durum = match c.durum.as_str() {
            "device" => CihazDurumu::Hazir,
            "unauthorized" => CihazDurumu::Yetkisiz,
            // offline / authorizing / connecting: adb is still working on it. / adb hâlâ uğraşıyor.
            _ => CihazDurumu::Baglaniyor,
        };
        if durum == CihazDurumu::Hazir {
            if kameralar.contains(&kimlik) {
                durum = CihazDurumu::Kamerada;
            } else if yansitilanlar.contains(&kimlik) {
                durum = CihazDurumu::Yansitiliyor;
            }
        }
        let bilinen_ad = bilinenler.iter().find(|b| b.kimlik == kimlik).map(|b| b.ad.clone());
        let ad = c.model.clone().or(bilinen_ad.clone()).unwrap_or_else(|| kimlik.clone());
        let adres = if c.wifi { wifi_adresi(&c.seri, ip, &baglanti_servisleri) } else { None };
        let mut bilinen = c.wifi && bilinen_ad.is_some();
        if c.wifi && matches!(durum, CihazDurumu::Hazir | CihazDurumu::Yansitiliyor | CihazDurumu::Kamerada) {
            // Only Wi-Fi phones become "known": a USB phone that is unplugged cannot be reached with a Connect button.
            // Yalnızca Wi-Fi telefonları "bilinen" olur: çıkarılmış bir USB telefonuna Bağlan düğmesiyle ulaşılamaz.
            uyg.depo.bilinen_guncelle(&kimlik, &ad, adres.as_deref());
            if !bilinen {
                bilinenler.push(BilinenCihaz { kimlik: kimlik.clone(), ad: ad.clone(), son_adres: adres.clone(), son_gorulme: simdi });
            }
            bilinen = true;
        }
        liste.push(Cihaz {
            kimlik,
            ad,
            model: c.model.clone(),
            baglanti: if c.wifi { Baglanti::Wifi } else { Baglanti::Usb },
            adres,
            eslestirme_portu: eslestirme_portu(ip),
            durum,
            son_gorulme: None,
            bilinen,
            seri: Some(c.seri.clone()),
            ip,
        });
    }

    // 2) mDNS connect services adb does not list. / 2) adb'nin listelemediği mDNS bağlantı servisleri.
    for s in &baglanti_servisleri {
        if gorulen_ipler.contains(&s.ip) {
            continue;
        }
        let kimlik = ornek_serisi(&s.ornek).unwrap_or_else(|| s.ip.to_string());
        if liste.iter().any(|x| x.kimlik == kimlik) {
            continue;
        }
        gorulen_ipler.insert(s.ip);
        let bilinen = bilinenler.iter().find(|b| b.kimlik == kimlik);
        let portu = eslestirme_portu(Some(s.ip));
        let durum = if baglaniyor.contains(&kimlik) {
            CihazDurumu::Baglaniyor
        } else if bilinen.is_some() && ayarlar.otomatik_baglan && t.denenebilir(&kimlik, simdi) {
            otomatik.push((kimlik.clone(), s.ip, s.port));
            CihazDurumu::Baglaniyor
        } else if portu.is_some() {
            CihazDurumu::EslestirmeBekliyor
        } else {
            CihazDurumu::Eslesmemis
        };
        let ad = bilinen.map(|b| b.ad.clone()).or_else(|| makine_adi(&s.makine)).unwrap_or_else(|| kimlik.clone());
        liste.push(Cihaz {
            kimlik,
            ad,
            model: None,
            baglanti: Baglanti::Wifi,
            adres: Some(format!("{}:{}", s.ip, s.port)),
            eslestirme_portu: portu,
            durum,
            son_gorulme: None,
            bilinen: bilinen.is_some(),
            seri: None,
            ip: Some(s.ip),
        });
    }

    // 3) Pairing services alone. Our own QR session ("rubycast-…") is not a phone row: eslestirme.rs handles it.
    // 3) Tek başına eşleştirme servisleri. Kendi QR oturumumuz ("rubycast-…") bir telefon satırı değildir: eslestirme.rs
    //    onunla ilgilenir.
    for e in &eslestirme_servisleri {
        if gorulen_ipler.contains(&e.ip) || e.ornek.starts_with(QR_ONEKI) {
            continue;
        }
        let kimlik = ornek_serisi(&e.ornek).unwrap_or_else(|| e.ip.to_string());
        if liste.iter().any(|x| x.kimlik == kimlik) {
            continue;
        }
        gorulen_ipler.insert(e.ip);
        let bilinen = bilinenler.iter().find(|b| b.kimlik == kimlik);
        let ad = bilinen.map(|b| b.ad.clone()).or_else(|| makine_adi(&e.makine)).unwrap_or_else(|| kimlik.clone());
        liste.push(Cihaz {
            kimlik,
            ad,
            model: None,
            baglanti: Baglanti::Wifi,
            adres: None,
            eslestirme_portu: Some(e.port),
            durum: CihazDurumu::EslestirmeBekliyor,
            son_gorulme: None,
            bilinen: bilinen.is_some(),
            seri: None,
            ip: Some(e.ip),
        });
    }

    // 4) Known phones not visible now. / 4) Şu an görünmeyen bilinen telefonlar.
    for b in &bilinenler {
        if liste.iter().any(|x| x.kimlik == b.kimlik) {
            continue;
        }
        let durum = if kameralar.contains(&b.kimlik) {
            CihazDurumu::Kamerada
        } else if baglaniyor.contains(&b.kimlik) {
            CihazDurumu::Baglaniyor
        } else {
            CihazDurumu::Ulasilamiyor
        };
        liste.push(Cihaz {
            kimlik: b.kimlik.clone(),
            ad: b.ad.clone(),
            model: None,
            baglanti: Baglanti::Wifi,
            adres: b.son_adres.clone(),
            eslestirme_portu: None,
            durum,
            son_gorulme: Some(b.son_gorulme),
            bilinen: true,
            seri: None,
            ip: b.son_adres.as_deref().and_then(adresin_ipsi),
        });
    }

    // Stable order: section (Wi-Fi, USB, recently used), then name. / Sabit sıra: bölüm (Wi-Fi, USB, son kullanılanlar),
    // sonra ad.
    let bolum = |c: &Cihaz| match (c.durum, c.baglanti) {
        (CihazDurumu::Ulasilamiyor, _) => 2u8,
        (_, Baglanti::Usb) => 1,
        _ => 0,
    };
    liste.sort_by(|a, b| {
        bolum(a).cmp(&bolum(b)).then_with(|| a.ad.to_lowercase().cmp(&b.ad.to_lowercase())).then_with(|| a.kimlik.cmp(&b.kimlik))
    });
    (liste, otomatik)
}

/// Automatic `adb connect` to a known phone that just appeared on the network.
/// Ağda yeni görünen bilinen bir telefona otomatik `adb connect`.
fn otomatik_baglan(uyg: Arc<Uygulama>, kimlik: String, ip: Ipv4Addr, port: u16) {
    tauri::async_runtime::spawn(async move {
        let Ok(adb) = uyg.adb() else { return };
        uyg.tarama.baglaniyor_ekle(&kimlik);
        if let Err(e) = adb.baglan(&ip.to_string(), port).await {
            eprintln!("[tarama] {kimlik} otomatik bağlanamadı: {e}");
        }
        uyg.tarama.baglaniyor_cikar(&kimlik);
    });
}

/// ID and IP of a Wi-Fi adb serial. / Bir Wi-Fi adb serisinin kimliği ve IP'si.
fn wifi_kimligi(seri: &str, servisler: &[MdnsServisi], bilinenler: &[BilinenCihaz]) -> (String, Option<Ipv4Addr>) {
    if let Ok(SocketAddr::V4(adres)) = seri.parse::<SocketAddr>() {
        let ip = *adres.ip();
        return (ip_kimligi(ip, servisler, bilinenler), Some(ip));
    }
    if let Some((ornek, _)) = seri.split_once("._adb-tls-connect") {
        let ip = servisler.iter().find(|s| s.ornek == ornek).map(|s| s.ip);
        return (ornek_serisi(ornek).unwrap_or_else(|| ornek.to_string()), ip);
    }
    (seri.to_string(), None)
}

/// ID for an IP: the serial from that IP's mDNS name, else a known phone last seen at that IP, else the IP itself.
/// Bir IP için kimlik: o IP'nin mDNS adındaki seri; yoksa en son o IP'de görülen bilinen telefon; yoksa IP'nin kendisi.
fn ip_kimligi(ip: Ipv4Addr, servisler: &[MdnsServisi], bilinenler: &[BilinenCihaz]) -> String {
    if let Some(seri) = servisler.iter().filter(|s| s.ip == ip).find_map(|s| ornek_serisi(&s.ornek)) {
        return seri;
    }
    if let Some(b) = bilinenler.iter().find(|b| b.son_adres.as_deref().and_then(adresin_ipsi) == Some(ip)) {
        return b.kimlik.clone();
    }
    ip.to_string()
}

/// "ip:port" of a Wi-Fi adb serial. / Bir Wi-Fi adb serisinin "ip:port"u.
fn wifi_adresi(seri: &str, ip: Option<Ipv4Addr>, servisler: &[MdnsServisi]) -> Option<String> {
    if seri.parse::<SocketAddr>().is_ok() {
        return Some(seri.to_string());
    }
    let ip = ip?;
    servisler.iter().find(|s| s.ip == ip).map(|s| format!("{}:{}", s.ip, s.port))
}

/// `adb-38291FDH-AbCdEf` → `38291FDH`. The last `-part` is a random suffix the phone adds.
/// `adb-38291FDH-AbCdEf` → `38291FDH`. Sondaki `-parça` telefonun eklediği rastgele bir ektir.
pub fn ornek_serisi(ornek: &str) -> Option<String> {
    let govde = ornek.strip_prefix("adb-")?;
    let seri = govde.rsplit_once('-').map_or(govde, |(seri, _)| seri);
    (!seri.is_empty()).then(|| seri.to_string())
}

/// "192.168.1.42:5555" or "192.168.1.42" → IP. / "192.168.1.42:5555" ya da "192.168.1.42" → IP.
pub fn adresin_ipsi(adres: &str) -> Option<Ipv4Addr> {
    match adres.parse::<SocketAddr>() {
        Ok(SocketAddr::V4(a)) => Some(*a.ip()),
        Ok(SocketAddr::V6(_)) => None,
        Err(_) => adres.parse().ok(),
    }
}

/// A readable name from the mDNS host name, unless it is the generic "Android…". / mDNS makine adından okunur bir ad;
/// genel "Android…" ise değil.
fn makine_adi(makine: &str) -> Option<String> {
    let ad = makine.trim_end_matches('.').trim_end_matches(".local");
    let kucuk = ad.to_ascii_lowercase();
    if ad.is_empty() || kucuk.starts_with("android") || kucuk == "localhost" {
        return None;
    }
    Some(ad.replace(['-', '_'], " "))
}

/// `adb-XXXX-yy._adb-tls-connect._tcp.local.` → `adb-XXXX-yy`
fn ornek_adi(tam_ad: &str, tur: &str) -> String {
    tam_ad.strip_suffix(tur).unwrap_or(tam_ad).trim_end_matches('.').to_string()
}

/// mDNS browsing on two plain threads. mdns-sd hands events through a blocking channel; a thread per service type is
/// the simplest correct way to wait on it without tying up the async runtime.
/// İki düz iş parçacığında mDNS taraması. mdns-sd olayları engelleyen bir kanaldan verir; servis türü başına bir iş
/// parçacığı, async çalışma zamanını meşgul etmeden onu beklemenin en basit doğru yoludur.
fn mdns_baslat(app: AppHandle, uyg: Arc<Uygulama>) {
    let daemon = match ServiceDaemon::new() {
        Ok(d) => d,
        Err(e) => {
            eprintln!("[tarama] mDNS başlatılamadı: {e}");
            *kilitle(&uyg.tarama.mdns_hatasi) = Some(e.to_string());
            return;
        }
    };
    for (tur, eslestirme_mi) in [(BAGLANTI_SERVISI, false), (ESLESTIRME_SERVISI, true)] {
        let alici = match daemon.browse(tur) {
            Ok(a) => a,
            Err(e) => {
                eprintln!("[tarama] {tur} taranamıyor: {e}");
                *kilitle(&uyg.tarama.mdns_hatasi) = Some(e.to_string());
                continue;
            }
        };
        let (app, uyg, daemon) = (app.clone(), uyg.clone(), daemon.clone());
        let ad = if eslestirme_mi { "mdns-eslestirme" } else { "mdns-baglanti" };
        let sonuc = std::thread::Builder::new().name(ad.into()).spawn(move || {
            // Holding a daemon handle keeps the mDNS daemon alive as long as this thread lives.
            // Bir daemon tutamacı tutmak, bu iş parçacığı yaşadıkça mDNS daemon'unu canlı tutar.
            let _daemon = daemon;
            while let Ok(olay) = alici.recv() {
                match olay {
                    ServiceEvent::ServiceResolved(bilgi) => {
                        // IPv4 only: adb connect/pair with link-local IPv6 needs scope IDs and is not worth it here.
                        // `to_string().parse()` keeps us independent of the exact address type of the mdns-sd version.
                        // Yalnızca IPv4: bağlantı-yerel IPv6 ile adb connect/pair kapsam kimliği ister, burada değmez.
                        // `to_string().parse()` bizi mdns-sd sürümünün tam adres türünden bağımsız tutar.
                        let Some(ip) = bilgi.addresses.iter().find_map(|a| a.to_string().parse::<Ipv4Addr>().ok()) else {
                            continue;
                        };
                        let servis =
                            MdnsServisi { ornek: ornek_adi(&bilgi.fullname, tur), ip, port: bilgi.port, makine: bilgi.host.clone() };
                        {
                            let mut m = kilitle(&uyg.tarama.mdns);
                            let harita = if eslestirme_mi { &mut m.eslestirme } else { &mut m.baglanti };
                            harita.insert(bilgi.fullname.clone(), servis.clone());
                        }
                        if eslestirme_mi {
                            eslestirme::eslestirme_servisi_goruldu(&app, &uyg, &servis);
                        }
                        uyg.tarama.uyandir();
                    }
                    ServiceEvent::ServiceRemoved(_, tam_ad) => {
                        {
                            let mut m = kilitle(&uyg.tarama.mdns);
                            let harita = if eslestirme_mi { &mut m.eslestirme } else { &mut m.baglanti };
                            harita.remove(&tam_ad);
                        }
                        uyg.tarama.uyandir();
                    }
                    _ => {}
                }
            }
        });
        if let Err(e) = sonuc {
            eprintln!("[tarama] mDNS iş parçacığı başlatılamadı: {e}");
        }
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn ornek_adlari() {
        assert_eq!(ornek_serisi("adb-38291FDH-AbCdEf").as_deref(), Some("38291FDH"));
        assert_eq!(ornek_serisi("rubycast-qwerty"), None);
        assert_eq!(ornek_adi("adb-X-y._adb-tls-connect._tcp.local.", BAGLANTI_SERVISI), "adb-X-y");
        assert_eq!(adresin_ipsi("192.168.1.42:5555"), Some(Ipv4Addr::new(192, 168, 1, 42)));
        assert_eq!(makine_adi("Android.local."), None);
        assert_eq!(makine_adi("Galaxy-A54.local.").as_deref(), Some("Galaxy A54"));
    }
}
