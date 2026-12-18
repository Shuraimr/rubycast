# rubycast — proje rehberi

Linux masaüstü uygulaması: aynı ağdaki Android telefonları bulur (adb kablosuz hata ayıklama, mDNS), eşleştirir (QR / 6 haneli kod / IP), bağlanır ve **scrcpy** ile ekranı yansıtır. rubyyard ailesinden (rubyyard forumu, rubychat).

- Son durum, kararlar ve geçmiş notlar: `docs/DURUM.md`. v1 tasarımı (kamera modu, sadeleştirme): `docs/TASARIM-v1.md`; yapılacaklar `CHECKLIST.md`.
- **Derleme GitHub Actions'ta** (`.github/workflows/derle.yml`): kullanıcının makinesinde release derlemesi yapma (7,7 GB RAM).
- Tasarım: Figma `0EhZpFo5rAmuzjcFG5DROp` (01 Bilgi mimarisi, 02 Temeller ve bileşenler, 03 Masaüstü ekranları). Görseller `docs/tasarim/*.png`. Kullanıcı 2026-12-04'te onayladı.
- Teknoloji: **Tauri 2** (Rust) + **Svelte 5 + TypeScript** (Vite). rubychat ile aynı yığın (`~/Projeler/rubychat` örnek alınabilir).
- Geliştirme kabuğu: `nix develop` (flake.nix). `nix develop -c npm run tauri dev`.
- Lisans: AGPL-3.0-or-later. Yeni bağımlılık AGPL uyumlu olmalı (MIT/BSD/ISC/Apache-2.0).

## Kurallar

- Arayüz metinleri Türkçe ve **yalnızca `src/lib/metin/tr.ts`'ten** (ileride İngilizce gelecek). Kod yorumları önce İngilizce, sonra aynı anlamda Türkçe; "neden"i anlatır (proje sahibi öğrenci).
- Renkler/süreler yalnızca CSS değişkenleriyle (`src/app.css`, Figma'daki "Renk" koleksiyonu: Koyu/Açık). Koyu, açık ve sistem teması çalışmalı; `prefers-reduced-motion`'da animasyon yok. Boşta sürekli animasyon yok.
- Masaüstünde düğmeyle açılan kartlar **düğmesinin yanında** açılır (ekran ortasında diyalog değil).
- Arayüz kendini tekrarlamaz: aynı ekranda aynı eylem iki kez durmaz.
- **adb güvenliği:** `adb kill-server`, `adb reconnect`, `adb usb`, `adb tcpip` (kullanıcı istemeden) ASLA çalıştırılmaz: bilgisayarın interneti telefonun USB paylaşımından gelebilir, adb sunucusunu öldürmek bağlantıyı düşürür. Tek bir `adb` yolu çözülür (önce ayar, sonra PATH) ve scrcpy'ye `ADB=<o yol>` ortam değişkeniyle verilir (iki farklı adb sürümü sunucuyu yeniden başlatır).
- Dış komutlar yalnızca argüman dizisiyle çalışır (kabuk yok, metin birleştirme yok).
