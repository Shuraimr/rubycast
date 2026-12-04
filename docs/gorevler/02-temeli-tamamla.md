# Görev 02 · Temeli tamamla (görev 01'in kalanı)

Görev 01'i (`docs/gorevler/01-temel.md`) önceki ajan yarıda bıraktı. Önce `CLAUDE.md` ve `docs/gorevler/01-temel.md`'yi oku, `docs/tasarim/*.png` görsellerine bak.

**Hazır olanlar (yeniden yazma, gerekirse düzelt):** `flake.nix`, `package.json`, `vite.config.ts`, `svelte.config.js`, `tsconfig.json`, `index.html`, `src-tauri/` altında `Cargo.toml`, `build.rs`, `tauri.conf.json`, `capabilities/default.json`, `src/adb.rs`, `src/depo.rs`, `src/eslestirme.rs`, `src/tarama.rs`, `src/yansitma.rs`, `src/lib.rs`, `src/main.rs`.

**Eksikler (senin işin):**
1. `src-tauri/src/komutlar.rs` — `lib.rs`'teki `generate_handler!` listesindeki bütün komutlar; diğer modüllerin gerçek fonksiyon imzalarına uy (önce onları oku). Görev 01 §2 "komutlar.rs".
2. Bütün arayüz: `src/main.ts`, `src/App.svelte`, `src/app.css`, `src/lib/metin/tr.ts`, `src/lib/ikonlar/`, `src/lib/bilesenler/`, `src/lib/ekranlar/`, Tauri çağrı katmanı (`src/lib/api.ts`: komut ve olay adları Rust'takilerle birebir aynı, tipler Rust serde modelleriyle aynı camelCase). Görev 01 §3'ün tamamı.
3. `README.md` (İngilizce) + `README.tr.md` (Türkçe). Görev 01 §4.

**Serbestlik:** Önceki kararlardan biri (dosya yapısı, Rust modelleri, olay adları vb.) işi zorlaştırıyor ya da kötü bir sonuç doğuruyorsa değiştirebilirsin; neyi neden değiştirdiğini özette yaz. Yalnızca CLAUDE.md'deki adb güvenliği kuralı ve tasarımın onaylı görünümü sabit.

**Kabuk komutları sende kapalı.** Derleme/denemeyi ben yapacağım. Bitince Türkçe özet: yazdığın dosyalar, değiştirdiğin eski kararlar, emin olmadığın yerler.
