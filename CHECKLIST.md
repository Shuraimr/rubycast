# rubycast · yapılacaklar

Kural: ertelenen iş buraya eklenir; **kodlanınca değil, telefonla doğrulanınca** tiklenir; sürümde tikli satırlar silinir.
Tasarım: `docs/TASARIM-v1.md`.

## v1 (şimdi)

- [x] Tasarım onayı (Figma sayfa 06)
- [x] GitHub Actions derlemesi yeşil (`.github/workflows/derle.yml`)
- [ ] Sadeleştirme: kaldırılanlar koddan çıktı (görev 06, bölüm 1)
- [ ] Mod seçimi + A1 yeni ayrıntı bölmesi
- [ ] Kamera modu: K1 başlat/durdur, scrcpy `--v4l2-sink`
- [ ] Kamera: "rubycast mikrofon" (null-sink + remap-source)
- [ ] Kamera: önizleme (loopback okuyucu)
- [ ] Kamera: fener, yakınlaştırma, kamerayı çevir
- [ ] Kamera: K3 sürücü kartı ve "Yeniden denetle"
- [ ] Kamera: K4 bağlantı koptu, sanal kamera açık kalır
- [ ] Yeni logo üst çubukta (`Marka/rubycast işaret`)
- [ ] Space Grotesk yazı tipi dosyası (`src/assets/`, OFL): şimdilik yedek yazı tipine düşüyor

### Telefonla doğrulanacak (çekirdek, hiç denenmedi)

- [ ] Yansıtmada dokunma ve kaydırma
- [ ] Yansıtmada klavye (UHID + Türkçe Q kartı)
- [ ] Geri / Ana / Son, ses ±, güç
- [ ] Pencere telefona sarılıyor (üst çubuk yok, şerit görüntünün 4 px yanında), döndürünce yeniden boyutlanıyor, çıkınca eski boyut geri geliyor (tiling pencere yöneticisinde de dene)
- [ ] Eski profil göçü: `ayarlar.json`'daki eski `ekraniKapat: true` bir kez `false` oluyor, telefon uyumuyor
- [ ] Ayarlar › Görünüm: 7 palet, RUBY şeması, Catppuccin tadı, Sistem/Koyu/Açık; ortak renk değerleri launcher ile aynı görünüyor
- [ ] Tam ekran (F11, Esc) ve şeridin solması
- [ ] Ekran görüntüsü (Ctrl+S)
- [ ] Yansıtmada ses aktarımı
- [ ] Kablosuz eşleştirme: QR, 6 haneli kod, IP
- [ ] Kamera: Zoom/Discord/OBS'te "rubycast" görünüyor, 30 dk ısınma denemesi

## v2

- [ ] **Eski telefonlar için yardımcı uygulama (Android 5–11):** Kotlin + CameraX, kamerayı H.264'e kodlar, adb tüneliyle
  bilgisayara yollar; bilgisayar tarafı aynı kalır (görüntü kaynağı değişir). Neden: scrcpy kamerayı yalnızca Android 12+'da
  açabiliyor (kullanıcı kararı 2026-12-18: v1 Android 12+, yardımcı uygulama v2).
- [ ] Android 12+ olup üretici kısıtı yüzünden kamerayı açamayan telefonlar da yardımcı uygulamaya düşsün

## Sonra eklenecek (v1'den çıkarıldı, kod geçmişte: `35bc880`)

- [ ] Kayıt (ayrı scrcpy süreci `--record`)
- [ ] Dosya gönder + pencereye sürükle-bırak (adb push → /sdcard/Download)
- [ ] Panoyu telefona yapıştır (SET_CLIPBOARD)
- [ ] Döndür (ROTATE_DEVICE)
- [ ] ⋮ menüsü: telefon ekranını aç/kapat anlık, dokunuşları göster
- [ ] Bit hızı ve kodek seçimi (H.265 WebKitGTK'da yok; AV1 denenebilir)
- [ ] Pencere hep üstte
- [ ] Kamera koptuğunda uyuyan rakunlu "bağlantı bekleniyor" karesi (v1.1)
- [ ] Sistem tepsisi simgesi: kamera açıkken pencere kapatılınca arka planda sürsün
- [ ] Kamera ve yansıtma aynı anda (scrcpy iki oturumu destekliyor)
- [ ] v4l2loopback yerine/yanında PipeWire kamera düğümü (çekirdek modülü gerektirmez)
- [ ] Paketleme: Flatpak (scrcpy ve GStreamer bağımlılıkları)

## Hedef: oyun oynanabilir yansıtma ve ekran kaydı (kullanıcı, 2026-12-19)

- [ ] Gecikmeyi ölç: telefon dokunuşundan masaüstü karesine ms (başlıktaki "9 ms" yalnızca ağ). Hedef USB'de < 50 ms.
- [ ] Oyun kipi: 120 fps'e kadar, H.265 seçeneği, düşük gecikmeli çözücü ayarı, fare/klavye → dokunma eşlemesi (scrcpy `--keyboard=uhid`, `--mouse=uhid`, oyun tuş haritası)
- [ ] Ekran kaydı: yansıtılan akışı yeniden kodlamadan dosyaya yaz (scrcpy `--record` gibi, MP4/MKV, sesli)
