# rubycast v1: sade yansıtma ve "telefonu web kamerası yap"

Durum: **tasarım, onay bekliyor** (2026-12-18). Figma `0EhZpFo5rAmuzjcFG5DROp`, sayfa **06 · v1: sade rubycast + Kamera**.
Görseller: `docs/tasarim/v1/*.png`. Kodlama görevi: `docs/gorevler/06-v1-sade-kamera.md`. Yapılacaklar: `CHECKLIST.md`.

## Tek cümle

rubycast telefonu bulur, eşleştirir; sonra telefonu ya **ekranını bilgisayarda açmak** ya da **bilgisayarın web kamerası ve mikrofonu
yapmak** için kullanır. Telefona uygulama kurulmaz (scrcpy-server geçici çalışır), reklam ve çözünürlük sınırı yoktur.

## Logo

![logo](tasarim/v1/logo.png)

rubyyard rakunu bu kez halkalı kuyruğuyla bir telefonu sarıyor; telefonun ön kamerası yakut (sitedeki B3 kesimi). "Yakut ailesi" ve
"kamera" aynı işarette birleşiyor. Az ayrıntı, kalın çizgi: 16–24 px'te de okunur. Yazı logosu rubyyard gibi Space Grotesk Bold.
Uygulama simgeleri (`src-tauri/icons`) bundan üretildi. Kaynak: Figma `Marka/rubycast işaret` bileşeni, `docs/tasarim/v1/logo.svg`.

## Nerede ne var (bilgi mimarisi)

```
Üst çubuk:  [logo] rubycast ············· ◌ Ağ taranıyor · 3 cihaz   ⟳   (+ Cihaz ekle)   ⚙
Gövde:      ┌ Cihaz listesi ───────────────┐  ┌ Ayrıntı bölmesi (seçili telefon) ┐
            │ USB ile bağlı                 │  │ Redmi Note 14                    │
            │ Ağda bulunanlar               │  │ Xiaomi · Android 16 · USB        │
            │ Son kullanılanlar             │  │ [ Ekranı yansıt | Kamera olarak ]│ ← mod seçimi
            │  satır: ad · alt satır · çip  │  │ ana eylem (tek düğme)            │
            └───────────────────────────────┘  │ moda ait ayarlar                 │
                                               └──────────────────────────────────┘
Yansıtma:   tam pencere görüntü + sağda dikey araç şeridi (9 düğme), üst çubukta Durdur
```

| Ekran | Ne zaman | Görsel |
|---|---|---|
| A1 · Ekranı yansıt | telefon seçili, mod "Ekran" | `A1-ekran.png` |
| K1 · Kamera hazır | mod "Kamera", sürücü kurulu | `K1-kamera-hazir.png` |
| K2 · Kamera açık | kamera akıyor | `K2-kamera-acik.png` |
| K3 · Sürücü eksik | `/dev/video*` içinde rubycast aygıtı yok | `K3-surucu-eksik.png` |
| K4 · Bağlantı koptu | kamera akarken telefon düştü | `K4-baglanti-koptu.png` |
| G1 · Yansıtma | ekran yansıtılıyor | `G1-yansitma.png` |

Cihaz ekleme kartı (QR / kod / IP), boş durum ve açık tema değişmedi: Figma sayfa 05'teki B, D, F geçerli.

## Kullanıcı nasıl kullanır

**Web kamerası (yeni):**
1. Telefonu USB ile tak ya da kablosuz eşleştir (bir kez).
2. Listede telefonu seç → sağda **Kamera olarak kullan** → **Kamerayı başlat**.
   - Sürücü yoksa düğme yerine K3 kartı çıkar: komutları kopyala, terminale yapıştır, **Yeniden denetle**.
3. Zoom / Discord / OBS / tarayıcıda kamera olarak **rubycast**, mikrofon olarak **rubycast mikrofon** seç.
4. Görüşme sırasında rubycast'ta: kamerayı çevir, fener, mikrofonu sustur, yakınlaştır.
5. **Kamerayı durdur** → sanal kamera boş kalır, telefon serbest.

**Ekran yansıtma (sadeleşti):** telefonu seç → **Ekranı yansıt** → **Yansıt**. Görüntü uygulamanın içinde açılır; dokunma, klavye,
Geri/Ana/Son, ses, güç, ekran görüntüsü, tam ekran.

## Neden böyle seçtim

- **Ayrı uygulama değil, rubycast'ın modu.** Eşleştirme, adb, scrcpy protokolü ve tasarımın büyük kısmı ortak. Ayrı uygulama iki
  kopyayı bakımda tutmak demek.
- **Mod seçimi ayrıntı bölmesinde, üst çubukta değil.** Mod, telefona ait bir karar (bir telefon kamera, öteki yansıtma olabilir).
  Üst çubukta global bir sekme yanlış soyutlama olurdu.
- **Ana eylem tek düğme.** Eski tasarımda "Görüntüyü aç" ile "Durdur" yan yana, Durdur ayrıca yansıtma ekranında da vardı. Artık
  Durdur yalnızca o işin ekranında duruyor (yansıtmada üst çubuk, kamerada önizlemenin altı).
- **Bölme başlığındaki telefon resmi ve durum çipi kaldırıldı.** İkisi de soldaki listede var. Yer, kamera önizlemesine gitti.
- **Kamerada varsayılan 720p30.** Görüşme uygulamaları zaten 720p gönderiyor; 1080p telefonu ısıtır, gecikmeyi artırır.
- **Uygulama sudo istemez.** Sürücü komutlarını gösterir, sen çalıştırırsın: güvenli ve şeffaf.
- **Bağlantı koparsa sanal kamera kapanmaz.** Zoom kamerayı "kaybedip" görüşmeyi bozmasın diye son kare akmayı sürdürür.

## Ne kaldırıldı (çalıştığı doğrulanmamış + çekirdek değil)

Kural: kullanıcının telefonla denemediği **ve** ana işe gerekmeyen her şey v1'den çıkar, `CHECKLIST.md` › "Sonra eklenecek"e gider.
Çalıştığı doğrulanınca tek tek geri gelir.

| Çıkan | Neden |
|---|---|
| Kayıt | ayrı bir scrcpy süreci; hiç denenmedi |
| Dosya gönder (ve sürükle-bırak) | adb push yolu; hiç denenmedi |
| Pano yapıştır | denenmedi; klavye zaten var |
| Döndür | denenmedi; telefon kendisi döner |
| ⋮ menüsü (ekranı kapat/aç, dokunuşları göster, scrcpy penceresinde aç) | ekranı kapatma ayarda zaten var; ayrı pencere istenmedi |
| Bit hızı ve kodek seçimi | yalnızca H.264 çalışıyor; bit hızı çözünürlükten otomatik |
| "Dokunuşları göster", "Pencere hep üstte" | hata ayıklama ve pencere yöneticisi işi |

Kalanların da çoğu (dokunma, klavye, tam ekran, ses) henüz denenmedi. Bunlar çekirdek olduğu için kaldı; v1 doğrulamasında ilk denenecek
şeyler bunlar. Çalışmayan çıkarsa düzeltilir, düzelmezse o da listeye gider.

## Mimari (kamera)

```
Telefon (Android 12+)                     PC
scrcpy-server ── H.264 ──► scrcpy --video-source=camera --v4l2-sink=/dev/video10 --no-playback ──► /dev/video10 ("rubycast")
   (kamera)                                                   │                                          │
   (mikrofon) ─ Opus ──► aynı scrcpy: --audio-source=mic ──► PULSE_SINK=rubycast_mik ──► null-sink ──► "rubycast mikrofon"
                                                              │
                                               Rust: /dev/video10'u okur (küçük, 10 fps) ──► Tauri kanalı ──► <canvas> önizleme
```

- **Görüntü çıkışı scrcpy'nin kendi `--v4l2-sink`'i.** Kendi çözücümüzü yazmak yerine scrcpy'nin yıllardır çalışan yolunu kullanıyoruz:
  sıfır yeni çözücü kodu. Telefonda denendi (scrcpy 5.0.1, Redmi Note 14, Android 16): 5 kamera, ön/arka, 1–10× yakınlaştırma.
- **Mikrofon:** scrcpy sesi varsayılan hoparlöre çalar. rubycast başlatırken `pactl load-module module-null-sink` ile boş bir çıkış ve
  onun monitöründen `module-remap-source` ile "rubycast mikrofon" kaynağı açar; scrcpy'ye `PULSE_SINK` verir. Durunca modülleri kaldırır.
- **Önizleme:** aynı kamerayı ikinci kez açamayız (Android tek istemciye verir). Rust tarafı loopback aygıtını okuyucu olarak açar,
  kareyi küçültüp RGBA olarak Tauri kanalıyla gönderir. Zoom da aynı anda okuyabilir (v4l2loopback çok okuyucuya izin verir).
- **Canlı denetimler:** fener ve yakınlaştırma scrcpy'nin kontrol kanalından; kamerayı çevirmek oturumu yeniden başlatır (scrcpy
  sınırı). Bu sırada v4l2 aygıtı açık kalır, görüşme uygulaması kamerayı kaybetmez.
- **Sürücü denetimi:** `/sys/class/video4linux/*/name` içinde "rubycast" var mı. Yoksa K3.

## Riskler (ilk prototipte ölçülecek)

1. ~~v4l2loopback çekirdek 7.3'te derleniyor mu?~~ **Geçti (2026-12-18):** akmod 0.15.4 derlendi, `/dev/video10` "rubycast"; scrcpy ön kamerayı 1280×720 yuv420p olarak yazdı.
2. Önizleme okuyucusu ile Zoom aynı anda sorunsuz okuyor mu? (ffmpeg + ffprobe aynı anda okuyabildi: umut verici) Olmazsa önizleme v1.1'e kalır, K2'de yalnızca durum yazısı.
3. Kamerayı çevirirken format değişirse görüşme uygulaması kopuyor mu? Çıkış hep aynı çözünürlükte tutulmalı.
4. Uzun görüşmede telefonun ısınması: 30 dakikalık deneme.
