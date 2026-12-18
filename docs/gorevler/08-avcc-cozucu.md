# Görev 08 · H.264 çözücüye avcC tanımı ver (AppImage'da yansıtma açılmıyor)

> Derleme yok (`cargo`, `tauri`, `npm run build` YASAK). Yalnızca `nix develop -c npm run check` çalıştırabilirsin.
> Önce `CLAUDE.md`'deki "Ne okunur" tablosuna bak. Bu görev için yalnızca `src/lib/videoCozucu.ts` açılır
> (gerekirse aynı klasörde yeni bir yardımcı dosya).

## Sorun

GitHub'ın ürettiği AppImage, Ubuntu 24.04'ün WebKitGTK'sini taşıyor. `configure()` çağrısında `description` verilmediği için
bu WebKit akışı `video/x-h264, stream-format=avc` olarak kuruyor, `codec_data` olmadığından `h264parse` reddediyor:

```
h264parse: H.264 AVC caps, but no codec_data
h264parse: refused caps video/x-h264, stream-format=(string)avc ... width=864, height=1920
```

Fedora'nın WebKit'i (2.54) ve Nix WebKit'i `description`'sız Annex B'yi kabul ediyor, eski sürümler etmiyor. WebCodecs
spesifikasyonuna her sürümde uyan yol: `description` = avcC kaydı, veri = AVC biçimi (uzunluk önekli NAL).

## Yapılacak (`src/lib/videoCozucu.ts`)

1. Annex B tampondan NAL birimlerini ayıran saf bir fonksiyon (3 ve 4 baytlık başlangıç kodları).
2. Anahtar karede SPS (tür 7) ve PPS (tür 8) bulunur; bunlardan **avcC** (`AVCDecoderConfigurationRecord`) üretilir:
   sürüm 1, profil/uyumluluk/seviye SPS'in 1–3. baytları, `0xFF` (4 bayt uzunluk), `0xE1` + SPS uzunluğu + SPS,
   PPS sayısı + PPS uzunluğu + PPS. Birden çok SPS/PPS varsa hepsi.
3. `configure({ codec, description: avcC, optimizeForLatency, codedWidth/Height })`. SPS ya da PPS değişirse
   (yeni oturum ya da farklı bayt) yeniden yapılandır.
4. Her paket çözücüye verilmeden önce Annex B → AVC'ye çevrilir: her NAL'ın önüne 4 baytlık büyük-sonlu (big-endian) uzunluk.
   Anahtar kare paketindeki SPS/PPS NAL'ları veriden çıkarılabilir (avcC'de zaten var), ama içeride kalmaları da geçerli.
5. Paketlerde SPS/PPS yoksa (anahtar kare ama SPS/PPS önceden gelmiş) önceki avcC kullanılır.
6. Eski yorumu ("Bilerek `description` verilmez") kaldır; yerine nedenini anlatan İngilizce + Türkçe yorum yaz
   (eski WebKitGTK'ler description'sız akışı AVC sanıyor).
7. Saf fonksiyonları dışa aktar (`export`) ki ileride test edilebilsin. Yeni npm paketi YOK.

## Bitti sayılır

- `nix develop -c npm run check` 0 hata.
- Türkçe kısa özet: değişenler, emin olmadığın nokta (ör. SPS içinde emulation prevention baytları, çoklu dilim).
