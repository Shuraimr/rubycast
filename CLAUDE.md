# rubycast

Linux masaüstü uygulaması: ağdaki Android telefonu bulur, eşleştirir (QR / 6 haneli kod / IP), scrcpy ile ekranı uygulamanın içinde yansıtır
ve telefonu bilgisayara kamera olarak verir. Tauri 2 (Rust) + Svelte 5 + TypeScript, rubychat ile aynı yığın.
Genel kurallar (dil, rapor, model iş bölümü, derleme, adb) `~/.claude/CLAUDE.md`'de; burada yalnızca bu projeye özel olanlar var.

## Ne okunur (görev → dosya)

| Görev | Oku |
|---|---|
| Son durum, geçmiş kararlar | `docs/DURUM.md` |
| v1 tasarımı (kamera, sadeleştirme) | `docs/TASARIM-v1.md`, görseller `docs/tasarim/` |
| Sıradaki iş, denenmemişler | `CHECKLIST.md` |
| Kodlama brifleri | `docs/gorevler/NN-*.md` |

Figma: `0EhZpFo5rAmuzjcFG5DROp` (sayfa 06 · v1 güncel). Kod: `src-tauri/src/` (adb, akis = scrcpy akışı, yansitma, kamera, eslestirme, tarama),
`src/lib/ekranlar/`, metinler `src/lib/metin/tr.ts`.

## Komutlar

- Yerelde yalnızca `nix develop -c npm run check`. `tauri dev`, `cargo` ve paketleme bu bilgisayarda çalışmaz.
- Derleme GitHub'da: her dala push → `.github/workflows/derle.yml` (tip, test, clippy, deb/rpm/AppImage yapıtları). Belge commit'leri derlenmez.
- Yapıtı diske indir: `gh run download <id> -D ~/İndirilenler/rubycast-deneme/` (`/tmp` RAM'dir).

## Dal düzeni (her iş kendi dalında)

- Görev = dal `is/<kısa-ad>` + worktree `~/Projeler/rubycast-isler/<kısa-ad>`: `git worktree add -b is/<ad> ~/Projeler/rubycast-isler/<ad> main`.
- Model yalnızca kendi worktree'sinde çalışır; `main` klasörüne dokunmaz. Aynı dosyaya iki iş aynı anda girmez.
- Push'tan sonra CI o dalı derler; kullanıcı dener. Onaylanınca `main`'e birleştirilir, dal ve worktree silinir (`git worktree remove`).
- Aynı anda en çok 2–3 açık iş.

## Kurallar

- Arayüz metinleri yalnızca `src/lib/metin/tr.ts`'ten.
- Renk/süre yalnızca CSS değişkenleri (`src/app.css`, Figma "Renk"/M3 koleksiyonu); koyu/açık/sistem tema; `prefers-reduced-motion`'da animasyon yok, boşta sürekli animasyon yok.
- Aynı ekranda aynı eylem iki kez durmaz.
- adb: ayrıca `adb usb` ve `adb tcpip` de kullanıcı istemeden çalışmaz. Tek bir adb yolu çözülür (önce ayar, sonra PATH) ve scrcpy'ye `ADB=<o yol>` ile verilir (iki adb sürümü sunucuyu yeniden başlatır).
- Dış komutlar yalnızca argüman dizisiyle (kabuk yok, metin birleştirme yok).
- Lisans AGPL-3.0-or-later; bağımlılık MIT/BSD/ISC/Apache-2.0.
