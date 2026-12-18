# Görev 06 · v1: sadeleştir + kamera modu

> Bu görev **tasarım onaylandıktan sonra** başlar. Tasarım ve gerekçe: `docs/TASARIM-v1.md`, görseller `docs/tasarim/v1/`.
> Kabuk komutları kapalı: derleme ve test GitHub Actions'ta (`.github/workflows/derle.yml`), yerelde derleme YOK.

Okunacak dosyalar (bütün projeyi okuma): `CLAUDE.md`, `docs/TASARIM-v1.md`, `src/App.svelte`, `src/lib/ekranlar/CihazPaneli.svelte`,
`src/lib/ekranlar/YansitmaGorunumu.svelte`, `src/lib/metin/tr.ts`, `src/lib/api.ts`, `src-tauri/src/komutlar.rs`,
`src-tauri/src/akis.rs`, `src-tauri/src/yansitma.rs`, `src-tauri/src/depo.rs`, `src-tauri/src/lib.rs`.

## 1. Sadeleştir (önce bu, ayrı commit)

Koddan tamamen çıkar (yorum satırı olarak bırakma; geçmiş `35bc880`'de duruyor):
- Kayıt (`kayit_baslat/durdur`, akis.rs'teki kayıt süreci, üst çubuktaki "● 00:42"), dosya gönder (komut, kart, sürükle-bırak),
  pano (`pano_yapistir`, `pano_oku`), döndür (`ekran_dondur`), ⋮ menüsü, "scrcpy penceresinde aç" (yalnızca çözücü hata kartında
  kalsın), `dokunuslari_ayarla`, "Pencere hep üstte", bit hızı ve kodek seçicileri (bit hızı: ≤1080 → 8 Mbit/s, üstü 16).
- Araç şeridi: Geri, Ana, Son | Ses +, Ses −, Güç | Klavye düzeni, Ekran görüntüsü | Tam ekran.
- Kullanılmayan `tr.ts` anahtarlarını ve CSS'i de sil. Profil şemasından çıkan alanlar okunurken yok sayılmalı (eski ayar dosyası bozulmasın).

## 2. Ayrıntı bölmesi (A1 / K1)

- Başlık: ad (Headline S) + "Üretici · Android N · USB|Wi-Fi". Telefon küçük resmi ve durum çipi YOK (listede var).
- `ModSecimi` bileşeni (M3 iki bölümlü düğme): "Ekranı yansıt" | "Kamera olarak kullan". Seçim cihaz profiline kaydedilir.
- Ekran modu: tek ana düğme "Yansıt" (yansıtma sürerken "Görüntüye dön"); Görüntü (çözünürlük, kare hızı), Davranış (sesi aktar,
  telefon ekranını kapat, uyanık tut).
- Kamera modu: aşağıdaki 3 ile 4.

## 3. Kamera arka ucu (`src-tauri/src/kamera.rs`, yeni)

- `kamera_surucu_denetle() -> Option<String>`: `/sys/class/video4linux/*/name` içinde `rubycast` geçen aygıtı bulur, `/dev/videoN` döner.
- `kamera_baslat(kimlik, ayar)`: argüman dizisiyle, `ADB=<adb yolu>` ortamıyla:
  `scrcpy -s <seri> --video-source=camera --camera-facing=<front|back> --camera-size=<WxH> --camera-fps=<n>
   --v4l2-sink=<aygıt> --no-playback --no-window --no-control?` (fener/zoom için kontrol gerekirse bak) `--audio-source=mic`
  (mikrofon açıksa; değilse `--no-audio`), `--screen-off-timeout`/ekranı kapat ayarı profilden.
- Mikrofon: başlatmadan önce `pactl load-module module-null-sink sink_name=rubycast_mik sink_properties=device.description=rubycast-ic`
  ve `pactl load-module module-remap-source master=rubycast_mik.monitor source_name=rubycast_mikrofon
  source_properties=device.description="rubycast mikrofon"`; modül numaralarını sakla, durunca/uygulama kapanınca `unload-module`.
  scrcpy'ye `PULSE_SINK=rubycast_mik` ortamı ver.
- Fener ve yakınlaştırma: scrcpy 5'in canlı kontrol yolu varsa onu kullan; yoksa `--camera-torch` / `--camera-zoom` ile oturumu
  yeniden başlat. Hangisini seçtiğini ve nedenini özette yaz (emin değilsen scrcpy kaynağında `ControlMessage` türlerine bak).
- Yeniden başlatma (çevir, koptu): 5 deneme, aralarında 2 sn. Bu sırada sanal kamera kapanmamalı.
- Önizleme: `/dev/videoN`'yi okuyucu olarak aç (crate `v4l`, MIT; lisansı özette yaz), ~10 fps, 368 px genişliğe küçült, RGBA'yı
  `tauri::ipc::Channel` ile gönder. Okuyamazsa önizleme alanında "Önizleme yok · kamera yine de çalışıyor" yaz, hata verme.
- Olaylar: `kamera-durumu` {kimlik, durum: baslıyor|acik|koptu(deneme)|kapali|hata, ozet: "1280×720 · 30 fps"}.

## 4. Kamera arayüzü

- `KameraBolmesi.svelte`: K1 (Kamerayı başlat + açıklama + Kamera/Ses ayarları), K2 (önizleme `<canvas>` + "Canlı · …" etiketi,
  hızlı denetimler: çevir [Ton], fener, mikrofon [Seçili = açık], yakınlaştırma kaydırıcısı 1–10×, "Kamerayı durdur" [Ton],
  kullanım ipucu kartı; ayarlar gizli), K3 (sürücü kartı: tertiary-container, komut bloğu Roboto Mono, "Komutları kopyala",
  "Yeniden denetle"), K4 (önizleme soluk + "Bağlantı koptu / Yeniden bağlanılıyor (n/5)").
- Listede kamera açık telefonun çipi "Kamerada" (tertiary-container). Bu telefonda "Yansıt" kapalı olmalı.
- Ayarlar (profil): kamera ön/arka (varsayılan ön), çözünürlük 1280×720 (önerilen) | 1920×1080 | 640×480, kare hızı 30 | 24 | 15,
  telefon mikrofonu (açık), telefon ekranını kapat (açık).
- Komut bloğundaki metin (K3) tr.ts'te sabit.

## 5. Logo

Üst çubuktaki bağlantı ikonu yerine `src-tauri/icons/128x128.png` (36 px gösterim), yazı "rubycast" Space Grotesk Bold 22
(font dosyası `src/assets/` altına, OFL lisansı ile).

## Kurallar

`CLAUDE.md`'deki her şey. Metinler yalnızca `tr.ts`. Yorumlar İngilizce + Türkçe, "neden"i anlatır. Yeni npm paketi YOK. Yeni Rust
paketi yalnızca `v4l` (gerekçeyle). `cargo test` ile birim testleri: v4l2 ad eşleştirme, scrcpy argüman dizisi üretimi, YUYV/I420→RGBA.
Bitince Türkçe özet: dosyalar, emin olmadığın yerler, telefonla özellikle denenmesi gerekenler.
