# rubycast

Aynı ağdaki Android telefonları bulan, eşleştiren ve ekranlarını **scrcpy** ile yansıtan Linux masaüstü uygulaması. rubyyard ailesinden.

[English README](README.md)

## Özellikler

- **Kendiliğinden yerel ağ taraması**: mDNS (`_adb-tls-connect` / `_adb-tls-pairing`) ve `adb devices -l` sonuçlarını tek listede birleştirir (Bu ağda, USB ile bağlı, Son kullanılanlar).
- **Terminalsiz kablosuz eşleştirme**:
  - **QR kod** (5 dakikada bir yenilenir; telefonun kablosuz hata ayıklama ekranından okutunca kendiliğinden eşleştirip bağlanır)
  - **6 haneli eşleştirme kodu** (telefonun eşleştirme portunu mDNS ile kendiliğinden bulur)
  - **Elle IP:port** (port yazılmazsa `5555` kullanılır)
- **Cihaz başına scrcpy profilleri**: en büyük çözünürlük, kare hızı, bit hızı, kodek (H.264 / H.265 / AV1), ses aktarımı, telefon ekranını kapatma, uyanık tutma, dokunuşları gösterme, pencere hep üstte ve video kaydı — her cihaz için `~/.config/rubycast/ayarlar.json` dosyasında anında saklanır.
- **Canlı yansıtma denetimleri**: canlı FPS göstergesi, kopan Wi-Fi bağlantısında artan aralıkla yeniden bağlanma, gezinti ve ses tuşları, tek tıkla PNG ekran görüntüsü (`~/Resimler/rubycast`) ve `/sdcard/Download` klasörüne dosya gönderme (pencereye sürükle-bırak ya da dosya yoluyla).
- **adb güvenliği**: `adb kill-server`, `adb reconnect`, `adb usb` ya da `adb tcpip` asla çalıştırılmaz (bilgisayarın interneti telefonun USB paylaşımından geliyorsa bağlantı düşmez). Tek bir `adb` yolu çözülür ve `scrcpy`ye `ADB=<yol>` ortam değişkeniyle verilir.
- **Koyu, açık ve sistem teması** (`prefers-reduced-motion` desteğiyle).

## Gereksinimler

- **Linux masaüstü** (X11 ya da Wayland)
- **adb** (`android-tools`) — ör. Fedora: `sudo dnf install android-tools`
- **scrcpy** — Nix flake içinde gelir ya da Fedora: `sudo dnf install scrcpy`
- Kablosuz hata ayıklama (QR / 6 haneli kod) için **Android 11+**. Android 10 ve öncesi USB ya da elle IP ile çalışır.

## Geliştirme

Depoda Rust, Node 22, Tauri CLI, WebKitGTK kütüphaneleri ve `scrcpy` içeren bir Nix flake bulunur (`android-tools` bilerek eklenmemiştir; sistemdeki tek `/usr/bin/adb` kullanılır):

```bash
npm install
nix develop -c npm run tauri dev
```

Tür denetimi ve ön yüz derlemesi:

```bash
nix develop -c npm run check
nix develop -c npm run build
```

## Lisans

AGPL-3.0-or-later.

## Teşekkürler

Renk paletleri (RUBY launcher ile ortak) Everforest, Catppuccin, Gruvbox, Nord, Rosé Pine ve Tokyo Night'ın resmî renklerini izler; hepsi MIT lisanslıdır.
