//! Pairing: QR code, 6-digit code and plain IP. / Eşleştirme: QR kod, 6 haneli kod ve düz IP.
//!
//! How Android's QR pairing works: we invent a service name and a password and show them as a QR code
//! (`WIFI:T:ADB;S:<name>;P:<password>;;`). The phone scans it and starts advertising `_adb-tls-pairing` under exactly
//! that instance name. When our mDNS browser sees it, we run `adb pair ip:port password` and then `adb connect` to the
//! phone's connect port. Nothing is typed by the user.
//! Android'in QR eşleştirmesi nasıl çalışır: bir servis adı ve şifre uydurur, bunları QR kod olarak gösteririz
//! (`WIFI:T:ADB;S:<ad>;P:<şifre>;;`). Telefon okutur ve tam o örnek adıyla `_adb-tls-pairing` yayınlamaya başlar.
//! mDNS tarayıcımız bunu görünce `adb pair ip:port şifre`, ardından telefonun bağlantı portuna `adb connect` çalıştırırız.
//! Kullanıcı hiçbir şey yazmaz.

use std::net::Ipv4Addr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use qrcode::render::svg;
use qrcode::QrCode;
use rand::Rng;
use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::adb::Adb;
use crate::depo::simdi_ms;
use crate::tarama::{adresin_ipsi, MdnsServisi};
use crate::{kilitle, Hata, Uygulama};

/// Our QR service names start with this, so the scanner never mistakes them for a phone.
/// QR servis adlarımız bununla başlar; tarayıcı onları asla bir telefon sanmaz.
pub const QR_ONEKI: &str = "rubycast-";
/// A QR code is valid for 5 minutes, then the web view asks for a new name/password.
/// Bir QR kod 5 dakika geçerlidir, sonra web görünümü yeni ad/şifre ister.
const QR_OMRU_MS: u64 = 5 * 60 * 1000;
/// After pairing, how long to wait for the phone's connect service to show up on mDNS.
/// Eşleştikten sonra telefonun bağlantı servisinin mDNS'te görünmesi için ne kadar beklenir.
const BAGLANTI_SERVISI_BEKLEME: Duration = Duration::from_secs(10);

#[derive(Default)]
pub struct Eslestirme {
    oturum: Mutex<Option<QrOturumu>>,
}

struct QrOturumu {
    ad: String,
    sifre: String,
    bitis: u64,
    /// A pairing for this session is already running (mDNS may report the service more than once).
    /// Bu oturum için bir eşleştirme zaten sürüyor (mDNS servisi birden çok kez bildirebilir).
    isleniyor: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QrYaniti {
    /// The QR code as SVG markup (black on white). / QR kod, SVG işaretlemesi olarak (beyaz üstüne siyah).
    pub svg: String,
    pub ad: String,
    /// When it should be renewed (Unix ms). / Ne zaman yenilenmeli (Unix ms).
    pub bitis: u64,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Asama {
    Bekliyor,
    Eslestiriliyor,
    Baglaniyor,
    Tamam,
    Hata,
}

/// Payload of the `qr-durum` event. `kod` is the error key for the UI text table, `mesaj` the Turkish fallback.
/// `qr-durum` olayının yükü. `kod` arayüz metin tablosu için hata anahtarı, `mesaj` Türkçe yedek.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct QrDurumu {
    asama: Asama,
    #[serde(skip_serializing_if = "Option::is_none")]
    mesaj: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    kod: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    kimlik: Option<String>,
}

fn durum_yayinla(app: &AppHandle, asama: Asama, hata: Option<Hata>, kimlik: Option<String>) {
    let durum = QrDurumu { asama, mesaj: hata.as_ref().map(|h| h.to_string()), kod: hata.as_ref().map(|h| h.kod()), kimlik };
    let _ = app.emit("qr-durum", durum);
}

/// Starts (or renews) a QR session: new random name + password, returns the QR as SVG.
/// Bir QR oturumu başlatır (ya da yeniler): yeni rastgele ad + şifre, QR'ı SVG olarak döndürür.
pub fn qr_baslat(app: &AppHandle, uyg: &Uygulama) -> Result<QrYaniti, Hata> {
    // ThreadRng is a cryptographically secure generator, fine for a short-lived pairing password.
    // ThreadRng kriptografik olarak güvenli bir üreteçtir; kısa ömürlü bir eşleştirme şifresi için uygundur.
    let mut rng = rand::rng();
    let harfler: String = (0..6).map(|_| char::from(b'a' + rng.random_range(0..26u8))).collect();
    let sifre: String = (0..10).map(|_| char::from(b'0' + rng.random_range(0..10u8))).collect();
    let ad = format!("{QR_ONEKI}{harfler}");

    let metin = format!("WIFI:T:ADB;S:{ad};P:{sifre};;");
    let kod = QrCode::new(metin.as_bytes()).map_err(|e| Hata::Ic(e.to_string()))?;
    let svg_metni = kod
        .render::<svg::Color>()
        .min_dimensions(200, 200)
        .dark_color(svg::Color("#000000"))
        .light_color(svg::Color("#ffffff"))
        .build();
    // Drop the `<?xml …?>` header: the markup goes straight into the HTML page.
    // `<?xml …?>` başlığını at: işaretleme doğrudan HTML sayfasına girer.
    let svg_metni = svg_metni.find("<svg").map_or(svg_metni.clone(), |n| svg_metni[n..].to_string());

    let bitis = simdi_ms() + QR_OMRU_MS;
    *kilitle(&uyg.eslestirme.oturum) = Some(QrOturumu { ad: ad.clone(), sifre, bitis, isleniyor: false });
    durum_yayinla(app, Asama::Bekliyor, None, None);
    Ok(QrYaniti { svg: svg_metni, ad, bitis })
}

pub fn qr_durdur(uyg: &Uygulama) {
    *kilitle(&uyg.eslestirme.oturum) = None;
}

/// Called by the mDNS thread for every `_adb-tls-pairing` service. If it carries the name of our QR session, the phone
/// has just scanned our code: pair and connect in the background.
/// Her `_adb-tls-pairing` servisi için mDNS iş parçacığı çağırır. Servis QR oturumumuzun adını taşıyorsa telefon az önce
/// kodumuzu okutmuştur: arka planda eşleştir ve bağlan.
pub fn eslestirme_servisi_goruldu(app: &AppHandle, uyg: &Arc<Uygulama>, servis: &MdnsServisi) {
    let sifre = {
        let mut kilit = kilitle(&uyg.eslestirme.oturum);
        let Some(oturum) = kilit.as_mut() else { return };
        if oturum.ad != servis.ornek || oturum.isleniyor || simdi_ms() > oturum.bitis {
            return;
        }
        oturum.isleniyor = true;
        oturum.sifre.clone()
    };
    let (app, uyg, servis) = (app.clone(), uyg.clone(), servis.clone());
    tauri::async_runtime::spawn(async move {
        let sonuc = qr_ile_eslestir(&app, &uyg, &servis, &sifre).await;
        match sonuc {
            Ok(kimlik) => {
                *kilitle(&uyg.eslestirme.oturum) = None;
                durum_yayinla(&app, Asama::Tamam, None, Some(kimlik));
            }
            Err(e) => {
                if let Some(oturum) = kilitle(&uyg.eslestirme.oturum).as_mut() {
                    oturum.isleniyor = false;
                }
                durum_yayinla(&app, Asama::Hata, Some(e), None);
            }
        }
    });
}

async fn qr_ile_eslestir(app: &AppHandle, uyg: &Arc<Uygulama>, servis: &MdnsServisi, sifre: &str) -> Result<String, Hata> {
    durum_yayinla(app, Asama::Eslestiriliyor, None, None);
    let adb = uyg.adb()?;
    adb.eslestir(&servis.ip.to_string(), servis.port, sifre).await?;
    durum_yayinla(app, Asama::Baglaniyor, None, None);
    eslesince_baglan(uyg, &adb, servis.ip, None).await
}

/// After a successful `adb pair`: find the phone's connect port (from the list, or wait for mDNS), `adb connect`,
/// and return the ID the phone will have in the list.
/// Başarılı bir `adb pair`dan sonra: telefonun bağlantı portunu bul (listeden ya da mDNS'i bekleyerek), `adb connect`,
/// ve telefonun listede alacağı kimliği döndür.
async fn eslesince_baglan(uyg: &Arc<Uygulama>, adb: &Adb, ip: Ipv4Addr, bilinen_port: Option<u16>) -> Result<String, Hata> {
    let mut port = bilinen_port;
    let son = Instant::now() + BAGLANTI_SERVISI_BEKLEME;
    while port.is_none() && Instant::now() < son {
        port = uyg.tarama.baglanti_servisi(ip).map(|s| s.port);
        if port.is_none() {
            tokio::time::sleep(Duration::from_millis(500)).await;
        }
    }
    let port = port.ok_or(Hata::BaglantiPortuYok)?;
    adb.baglan(&ip.to_string(), port).await?;
    uyg.tarama.uyandir();
    Ok(uyg.tarama.kimlik_bul(ip, &uyg.depo.bilinenler()))
}

/// Pairing with the 6-digit code the phone shows ("Pair device with pairing code").
/// Telefonun gösterdiği 6 haneli kodla eşleştirme ("Eşleştirme koduyla cihaz eşleştir").
pub async fn eslestir_kod(uyg: &Arc<Uygulama>, kimlik: &str, kod: &str) -> Result<String, Hata> {
    let kod: String = kod.chars().filter(char::is_ascii_digit).collect();
    if kod.len() != 6 {
        return Err(Hata::KodYanlis);
    }
    let cihaz = uyg.tarama.cihaz(kimlik).ok_or(Hata::CihazYok)?;
    let eslestirme_portu = cihaz.eslestirme_portu.ok_or(Hata::EslestirmePortuYok)?;
    let ip = cihaz.ip.ok_or(Hata::AgdaYok)?;
    let baglanti_portu = cihaz.adres.as_deref().and_then(|a| a.rsplit_once(':')).and_then(|(_, p)| p.parse().ok());
    let adb = uyg.adb()?;

    uyg.tarama.baglaniyor_ekle(kimlik);
    let sonuc = async {
        adb.eslestir(&ip.to_string(), eslestirme_portu, &kod).await?;
        eslesince_baglan(uyg, &adb, ip, baglanti_portu).await
    }
    .await;
    uyg.tarama.baglaniyor_cikar(kimlik);
    sonuc
}

/// "ip:port" or "ip" (port 5555 then, the classic `adb tcpip` port). IPv4 only, like the rest of the app.
/// "ip:port" ya da "ip" (o zaman port 5555, klasik `adb tcpip` portu). Uygulamanın geri kalanı gibi yalnızca IPv4.
pub fn adres_ayristir(adres: &str) -> Result<(Ipv4Addr, u16), Hata> {
    let adres = adres.trim();
    let (ip, port) = match adres.rsplit_once(':') {
        Some((ip, port)) => (ip, port.parse::<u16>().ok().filter(|p| *p != 0).ok_or(Hata::AdresGecersiz)?),
        None => (adres, 5555),
    };
    let ip = ip.parse::<Ipv4Addr>().map_err(|_| Hata::AdresGecersiz)?;
    Ok((ip, port))
}

/// Connect to a typed address. Returns the ID the phone will have in the list.
/// Yazılan bir adrese bağlan. Telefonun listede alacağı kimliği döndürür.
pub async fn elle_baglan(uyg: &Arc<Uygulama>, adres: &str) -> Result<String, Hata> {
    let (ip, port) = adres_ayristir(adres)?;
    let adb = uyg.adb()?;
    adb.baglan(&ip.to_string(), port).await?;
    uyg.tarama.uyandir();
    Ok(uyg.tarama.kimlik_bul(ip, &uyg.depo.bilinenler()))
}

/// "Connect" for a known phone (recently used, or seen on the network with automatic connect off). Prefers the port the
/// phone advertises right now: the wireless debugging port changes every time it is switched on.
/// Bilinen bir telefon için "Bağlan" (son kullanılan ya da otomatik bağlanma kapalıyken ağda görülen). Telefonun şu an
/// yayınladığı portu tercih eder: kablosuz hata ayıklama portu her açılışta değişir.
pub async fn baglan(uyg: &Arc<Uygulama>, kimlik: &str) -> Result<(), Hata> {
    let cihaz = uyg.tarama.cihaz(kimlik).ok_or(Hata::CihazYok)?;
    let ip = cihaz.ip.or_else(|| cihaz.adres.as_deref().and_then(adresin_ipsi)).ok_or(Hata::AgdaYok)?;
    let port = uyg
        .tarama
        .baglanti_servisi(ip)
        .map(|s| s.port)
        .or_else(|| cihaz.adres.as_deref().and_then(|a| a.rsplit_once(':')).and_then(|(_, p)| p.parse().ok()))
        .ok_or(Hata::AgdaYok)?;
    let adb = uyg.adb()?;
    uyg.tarama.baglaniyor_ekle(kimlik);
    let sonuc = adb.baglan(&ip.to_string(), port).await;
    uyg.tarama.baglaniyor_cikar(kimlik);
    sonuc
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn adresler() {
        assert_eq!(adres_ayristir("192.168.1.42:37115").unwrap(), (Ipv4Addr::new(192, 168, 1, 42), 37115));
        assert_eq!(adres_ayristir(" 192.168.1.42 ").unwrap(), (Ipv4Addr::new(192, 168, 1, 42), 5555));
        assert!(adres_ayristir("telefon.local:5555").is_err());
        assert!(adres_ayristir("192.168.1.42:0").is_err());
    }
}
