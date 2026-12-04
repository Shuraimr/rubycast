# Görev 05 · Görüntü uygulamanın içinde (scrcpy penceresi yok)

Kabuk komutları sende kapalı; derleme ve telefonla denemeyi ben yapacağım. Önce `CLAUDE.md`'yi oku, görsellere bak:
`docs/tasarim/m3/G-yansitma.png` (pencere modu), `H-tam-ekran.png`, `G2-yatay.png`. Görev 04 (Material 3 bileşenleri) bitti;
`IkonDugmesi`, `Ipucu`, `Dugme` vb. oradan kullan.

Kullanıcının isteği: "scrcpy'nin ayrı pencerede açılması hoşuma gitmedi, uygulamanın içinde açılmalı; tam ekran modu seçilebilsin;
pencere modunda görüntünün yanında küçük ikonlar (ekran görüntüsü vb.)".

## Mimari (karar verildi; daha iyisini bulursan gerekçesiyle değiştir)

- scrcpy istemcisini (SDL penceresi) ÇALIŞTIRMIYORUZ. Telefondaki **scrcpy-server**'ı kendimiz başlatıyoruz, video akışını Rust'ta
  okuyup web görünümüne aktarıyoruz, web görünümü **WebCodecs `VideoDecoder`** ile çözüp `<canvas>`'a çiziyor.
  Sistemdeki WebKitGTK 2.54'te denendi: `VideoDecoder` var; `avc1.640033` (H.264) ve AV1 destekli, **H.265 desteklenmiyor** →
  kodek her zaman H.264 (profil ayarındaki kodek seçicisi kaldırılır ya da yalnız H.264/AV1 gösterir).
- Sunucu dosyası: scrcpy paketinin `share/scrcpy/scrcpy-server` dosyası. Yolu çöz: önce `SCRCPY_SERVER_PATH` ortam değişkeni, sonra
  çözülmüş `scrcpy` ikilisinin `../share/scrcpy/scrcpy-server`'ı (symlink'leri `canonicalize` ile izle). Sürüm dizgisi sunucuya
  birebir verilmeli: `scrcpy --version` çıktısının ilk satırından al (`scrcpy 5.0.1 <...>` → `5.0.1`).
- **adb güvenliği (CLAUDE.md, ASLA çiğneme):** `adb kill-server`, `reconnect`, `usb`, `tcpip` yok. Tek adb yolu (`adb.rs`'teki).
- Yeni Rust modülü `src-tauri/src/akis.rs` (ya da daha iyi bir ad) ve ilgili komutlar; `yansitma.rs`'teki dış scrcpy süreç yönetimi
  yalnızca **kayıt** ve **ses** için kalır (aşağıda).

## Protokol (scrcpy v5.0.1 kaynağından; ben kaynaktan doğruladım)

Bütün çok baytlı tamsayılar **big-endian**.

1. `adb -s <seri> push <sunucu> /data/local/tmp/scrcpy-server.jar`
2. `scid` = 31 bitlik rastgele sayı; soket adı `scrcpy_` + `format!("{:08x}", scid)`.
3. `adb -s <seri> forward tcp:<boş yerel port> localabstract:scrcpy_<scid>` (forward tüneli; reverse KULLANMA). Bitişte
   `adb -s <seri> forward --remove tcp:<port>` (yalnız kendi kuralını sil; `--remove-all` YOK).
4. Sunucuyu başlat (uzun süren alt süreç, stdout/stderr günlüğe):
   `adb -s <seri> shell CLASSPATH=/data/local/tmp/scrcpy-server.jar app_process / com.genymobile.scrcpy.Server 5.0.1
   scid=<hex8> log_level=info tunnel_forward=true audio=false video_codec=h264 max_size=<profil> max_fps=<profil>
   video_bit_rate=<bit/s> stay_awake=<profil> show_touches=<profil> power_off_on_close=false`
   (varsayılanla aynı olanları yazmak zararsız). Argüman dizisi; kabuk birleştirmesi yok.
5. Sunucu dinlemeye başlayana kadar `127.0.0.1:<port>`'a TCP bağlanmayı ~100ms aralıkla dene (en çok ~3 sn). Bağlantı sırası:
   **önce video soketi, sonra kontrol soketi** (audio=false olduğu için ses soketi yok).
6. **Video soketi (ilk soket):**
   - 1 bayt "dummy" (forward tünelinde gönderilir; okunamazsa sunucu hazır değil → yeniden bağlan).
   - **64 bayt aygıt adı** (UTF-8, NUL ile doldurulmuş). (Bu uzunluk kaynaktan okunamadı; 64 olduğunu biliyorum. Emin olmak için
     okuduktan sonra sonraki 4 baytın `0x68323634` = "h264" olduğunu denetle; değilse günlüğe yaz.)
   - 4 bayt kodek kimliği (h264 = `0x68323634`; 0 = video kapalı, 1 = yapılandırma hatası).
   - Sonra paketler, her biri **12 baytlık başlık**:
     - bayt 0–7 u64: bit 63 = **oturum paketi**, bit 62 = **yapılandırma (config)**, bit 61 = **anahtar kare**, bit 0–60 = PTS (µs).
     - bayt 8–11 u32: yük boyutu.
     - **Oturum paketi** (bit 63 = 1): yük YOK; başlığın bayt 4–7 = genişlik u32, bayt 8–11 = yükseklik u32 (yani boyut alanı
       yerine yükseklik). İlk paket her zaman oturum paketidir; telefon dönünce yenisi gelir → çözücüyü yeni boyutla yeniden kur.
     - Config paketi (SPS/PPS, Annex B): saklanır ve **bir sonraki medya paketinin önüne eklenir**.
7. **Kontrol soketi (ikinci soket)** — mesaj türü bayt 0:
   - 0 INJECT_KEYCODE (14 B): tür, action u8 (0 aşağı, 1 yukarı), keycode u32, repeat u32, metastate u32.
   - 2 INJECT_TOUCH_EVENT (32 B): tür, action u8 (0 down, 1 up, 2 move), pointer_id u64 (fare = `u64::MAX`), x i32, y i32,
     ekran genişliği u16, ekran yüksekliği u16 (son oturum paketindeki boyut), basınç u16 sabit nokta (1.0 = 0xffff, up'ta 0),
     action_button u32 (sol = 1), buttons u32.
   - 3 INJECT_SCROLL_EVENT (21 B): tür, x i32, y i32, genişlik u16, yükseklik u16, hscroll i16, vscroll i16 (değer/16 → [-1,1] →
     i16 sabit nokta: 1.0 = 0x7fff), buttons u32.
   - 4 BACK_OR_SCREEN_ON (2 B): tür, action u8.
   - 9 SET_CLIPBOARD: tür, sequence u64, paste u8, uzunluk u32, UTF-8 metin. 8 GET_CLIPBOARD (2 B): tür, copy_key u8.
   - 11 ROTATE_DEVICE (1 B). 15 **OPEN_HARD_KEYBOARD_SETTINGS** (1 B) — görev 03'teki `am start` yerine bunu kullan.
   - 12 UHID_CREATE: tür, id u16 (=1), vendor_id u16 (0), product_id u16 (0), ad uzunluğu u8 + ad ("rubycast"), rapor tanımı
     uzunluğu u16 + rapor tanımı. 13 UHID_INPUT: tür, id u16, boyut u16, veri. 14 UHID_DESTROY: tür, id u16.
   - Aygıttan gelen mesajlar (pano vb.) kontrol soketinden okunur; şimdilik okuyup at (soket tıkanmasın), pano metni gelirse
     bilgisayar panosuna yazmak sonraki iş.
8. **Klavye = UHID** (Türkçe harfler için şart; kullanıcı telefonda "rubycast" klavyesine bir kez Türkçe Q seçer):
   Rapor tanımı (63 B):
   `05 01 09 06 A1 01 05 07 19 E0 29 E7 15 00 25 01 75 01 95 08 81 02 75 08 95 01 81 01 05 08 19 01 29 05 75 01 95 05 91 02
    75 03 95 01 91 01 05 07 19 00 29 65 15 00 25 65 75 08 95 06 81 00 C0`
   Giriş raporu 8 B: bayt 0 değiştiriciler (bit0 LCtrl, 1 LShift, 2 LAlt, 3 LGui, 4 RCtrl, 5 RShift, 6 RAlt (AltGr), 7 RGui),
   bayt 1 = 0, bayt 2–7 basılı en çok 6 HID kullanım kodu. Tarayıcıda `KeyboardEvent.code` → USB HID kullanım kodu tablosu
   (KeyA=0x04 … Digit1=0x1E…, Enter 0x28, Escape 0x29, Backspace 0x2A, Tab 0x2B, Space 0x2C, Minus 0x2D, Equal 0x2E,
   BracketLeft 0x2F, BracketRight 0x30, Backslash 0x31, Semicolon 0x33, Quote 0x34, Backquote 0x35, Comma 0x36, Period 0x37,
   Slash 0x38, CapsLock 0x39, F1–F12 0x3A–0x45, Insert 0x49, Home 0x4A, PageUp 0x4B, Delete 0x4C, End 0x4D, PageDown 0x4E,
   ArrowRight 0x4F, Left 0x50, Down 0x51, Up 0x52, IntlBackslash 0x64). `code` fiziksel tuşu verir, düzenden bağımsızdır —
   doğru olan bu (düzeni telefon uygular). Yansıtma başlarken UHID_CREATE, biterken UHID_DESTROY; pencere odağı kaybolunca
   boş rapor gönder (tuş takılı kalmasın).

## Veri yolu

- Rust video okuyucu her paketi web görünümüne **`tauri::ipc::Channel`** ile ham bayt olarak gönderir (JSON dizisi DEĞİL;
  `InvokeResponseBody::Raw` / `Channel<&[u8]>` benzeri ikili gönderim). Paketin başına kendi küçük başlığını koy
  (tür: oturum/kare, anahtar kare mi, pts, genişlik/yükseklik).
- Ön yüz: `VideoDecoder` `{ codec: SPS'ten türetilen "avc1.PPCCLL" , optimizeForLatency: true }` — `description` VERME (Annex B
  akışı). Her `EncodedVideoChunk` (`key` / `delta`), çıkan `VideoFrame`'i `requestAnimationFrame`'de canvas'a çiz ve hemen
  `frame.close()`. Kuyruk birikirse (decodeQueueSize > 3) bir sonraki anahtar kareye kadar delta kareleri at (gecikme büyümesin).
  Oturum paketi gelince `decoder.reset()` + `configure`. Çözücü hatasında bir kez yeniden kur; yine olmazsa kullanıcıya
  "Bu bilgisayar görüntüyü çözemedi" + "scrcpy penceresinde aç" seçeneği.
- Girdi: canvas'ta pointer olayları → telefon koordinatına çevir (canvas'ın görünen boyutu ↔ son oturum boyutu) → Rust komutu
  (`dokunma_gonder` vb.). Hareket olaylarını kare başına bir kez birleştir. Sağ tık = geri (BACK_OR_SCREEN_ON), orta tık = ana ekran
  (scrcpy davranışı). Tekerlek → scroll mesajı. Klavye yalnız canvas odaktayken telefona gider; uygulama kısayolları (F11, Esc
  tam ekranda) önce yakalanır. Komutlar ön yüzden sıralı ve hafif olmalı (her biri tek `write_all`).

## Arayüz (görsellerle birebir)

- Cihaz panelindeki "Yansıt" artık bu görünümü açar (yeni ekran `YansitmaGorunumu.svelte`): tüm gövdeyi kaplar.
  - **Üst çubuk 56px** (surface): solda `solOk` ikon düğmesi (cihaz listesine döner; yansıtma ARKADA SÜRER, listede çip
    "Yansıtılıyor", ayrıntıdaki "Görüntüyü aç" geri getirir), cihaz adı Title M + altında "USB · 2400×1080 · 60 fps · 9 ms" Body S
    (fps gerçek çizilen kareden, gecikme yoksa yazma), sağda "Durdur" ton düğmesi. Tam ekran düğmesi üst çubukta YOK (şeritte).
  - **Görüntü**: zemin surface-container-lowest, canvas en-boy oranını koruyarak kalan alana sığar, kenarlardan 8px, köşe 12.
  - **Yüzen dikey araç şeridi**: görüntünün 8px sağında, dikeyde ortalı; surface-container-high, köşe 24, dolgu 4, `--kat-2`.
    Gruplar (aralarında 24px outline-variant ayraç): Geri, Ana ekran, Son uygulamalar | Ses +, Ses −, Güç | Döndür, Klavye düzeni,
    Ekran görüntüsü, Kayıt, Dosya gönder, Pano | Tam ekran, ⋮. Hepsi 40px standart ikon düğmesi + sağında M3 ipucu (ad + kısayol).
    - Döndür = ROTATE_DEVICE. Pano = bilgisayar panosunu telefona yapıştır (SET_CLIPBOARD paste=1).
    - Klavye düzeni = küçük kart (düğmenin yanında): görev 03'ün açıklaması + "Telefonda ayarı aç" (OPEN_HARD_KEYBOARD_SETTINGS)
      + "Ayarladım". `klavyeAyarlandi` false ise ilk yansıtmada bu kart kendiliğinden bir kez açılır. Görev 03'ün panel kartı kalkar.
    - Kayıt: ayrı bir `scrcpy --no-window --no-playback --no-control --record <yol>` süreci (scrcpy birden çok oturumu farklı scid
      ile destekler); `ADB=<adb yolu>` ortamıyla. Kayıt sürerken düğme `secili` stilinde + üst çubukta "● 00:42".
    - ⋮ menüsü (M3 menü, düğmenin yanında): "Telefon ekranını kapat/aç" (SET_DISPLAY_POWER, tür 10, on u8), "Dokunuşları göster",
      "scrcpy penceresinde aç" (eski dış pencere yolu; çözücü sorunlarına karşı yedek).
  - **Tam ekran (H)**: F11 ya da şeritteki düğme → Tauri penceresi `set_fullscreen(true)`; yalnız siyah zemin + kenarsız görüntü +
    ekranın sağ kenarında 12px içeride şerit. Şerit fare 2 sn hareketsiz kalınca solar, fare sağ kenara/şeride gelince belirir.
    İlk 3 sn sol üstte ipucu: "Çıkmak için Esc ya da F11 · araçlar sağ kenarda". Esc/F11 çıkar (Esc telefona GİTMEZ tam ekranda).
  - **Yatay (G2)**: oturum boyutu yataysa görüntü genişliğe sığar, şerit yine sağda.
- **Ses**: profil "Sesi aktar" açıksa ayrı bir `scrcpy --no-video --no-window --no-control` süreci (ses scrcpy'nin kendi
  oynatıcısıyla). Yansıtma bitince kapanır.
- Profilden: "Telefon ekranını kapat" açıksa bağlanınca SET_DISPLAY_POWER(0) gönder, bitince (1).
- Bağlantı koparsa (soket kapanır): görüntünün üstünde M3 bilgi şeridi "Bağlantı koptu · yeniden bağlanılıyor (2/3)" ve mevcut
  yeniden bağlanma mantığı; 3 denemede olmazsa "Yeniden dene" düğmesi.
- Bitince: sunucu sürecini öldür (yalnız kendi `adb shell` alt sürecimizi), forward kuralını kaldır, ses/kayıt süreçlerini kapat.
  Uygulama kapanırken de.

## Kurallar

Metinler yalnız `tr.ts`. Yorumlar İngilizce + Türkçe ve "neden"i anlatır (protokol alanlarının anlamı dahil; öğrenci okuyacak).
Yeni npm paketi YOK; yeni Rust paketi gerekiyorsa gerekçeyle özette yaz (lisans AGPL uyumlu olmalı). `cargo test` ile çalışabilecek
küçük birim testleri ekle (paket başlığı ayrıştırma, kontrol mesajı kodlama baytları, `KeyboardEvent.code` → HID tablosu TS'te).

Bitince Türkçe özet: dosyalar, protokolde emin olmadığın yerler, benim telefonla özellikle denemem gerekenler.
