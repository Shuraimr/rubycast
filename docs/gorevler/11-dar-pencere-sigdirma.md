# Görev 11 · Dar pencere düzeni, "pencereyi telefona sığdır" seçeneği, kısayol geri bildirimi

> Bu bilgisayarda DERLEME YASAK (`cargo`, `tauri`, `npm run build`, `npm run dev`). Tek yerel denetim: `nix develop -c npm run check`.
> Rust'ı derleyemezsin: dikkatli yaz, birim testi ekle; CI doğrular.
> Önce `CLAUDE.md`'deki "Ne okunur" tablosu. Tasarım: Figma `0EhZpFo5rAmuzjcFG5DROp`, sayfa 06: **N1** `21:1484`, **N2** `21:1642`,
> not `21:1758`. G2 (`20:1232`) geçerli kalır.

Kullanıcının sözleri (2026-12-19): "klavye kısayolları çalışmıyor", "masaüstü arayüzü mobil penceresine sığmıyor",
"kenar boşluklarını ayarlayıp ayarlamamasını seçebileceğimiz bir seçenek; otomatik boyutlandırma isteğe bağlı gelsin".

## 1. Dar pencere (< 640 px)

Yansıtmadan dönünce pencere telefon genişliğinde kalabiliyor; bugün liste ve ayrıntı yan yana sıkışıp taşıyor.
- 640 px altında tek sütun: önce cihaz listesi (N1). Cihaza tıklayınca ayrıntı tam genişlikte açılır, üstte `← Cihazlar` (N2).
  Geri ok ve Escape listeye döner. 640 px ve üstünde bugünkü iki bölmeli düzen aynen kalır.
- Dar üst çubuk: logo + ad, sağda yalnız simge düğmeler (yenile, cihaz ekle, ayarlar). "Ağ taranıyor · 1 cihaz" yazısı gizlenir
  (yenile simgesinin ipucuna taşınır). "Cihaz ekle" simge düğme olur, etiket ipucuna gider.
- Ayrıntıdaki satırlar dar genişlikte taşmaz: değer metinleri `text-overflow: ellipsis`, iki bölümlü düğmeler (mod seçimi,
  Alt | Super) satıra sığmazsa ayarın altına iner. Yatay kaydırma çubuğu hiçbir genişlikte çıkmaz.
- Eşik tek sabit (`DAR_PENCERE_PX = 640`), CSS'te `@container` ya da `@media (max-width: 639px)`.

## 2. "Pencereyi telefona sığdır" (isteğe bağlı)

- Profile `pencereyi_sigdir: bool` (JSON `pencereyiSigdir`), varsayılan **true**, eski dosyada yoksa true. Birim testi.
- Davranış grubunda, "Sesi aktar"ın üstünde anahtar. Altında ipucu (`tr.ts`): "Pencere yöneticin izin vermezse pencereyi elle daralt."
- Açıkken bugünkü sarma (görev 10, `pencere.ts`) çalışır. Kapalıyken `setSize` / `setMinSize` hiç çağrılmaz; görüntü pencerede
  en-boy oranıyla ortalanır, şerit görüntünün 4 px sağında kalır (bugünkü yerleşim).
- Canlı: oturum sürerken açılırsa hemen sarar; kapanırsa önceki pencere boyutunu ve alt sınırı geri yükler.

## 3. Kısayol geri bildirimi

Kullanıcının kayıtlı profilinde `klavyeKisayollari: false` çıktı: anahtarın kapalı olduğu fark edilmiyor.
- Şeritteki ⌘ düğmesine basınca kısa bildirim: "Klavye kısayolları açık (Alt+B geri …)" / "Klavye kısayolları kapalı".
- İpucu durumu da söylesin: kapalıyken "Klavye kısayolları kapalı · açmak için tıkla".
- Kısayollar kapalıyken Alt+B/H/S/P'ye basılırsa (yansıtma odakta) oturum başına bir kez bildirim: "Kısayollar kapalı, ⌘ ile aç".

## Bitti sayılır

- `nix develop -c npm run check` 0 hata 0 uyarı; Rust testi yazılmış; `tests/` altındaki node testleri geçiyor.
- Türkçe kısa özet: değişen dosyalar, dar düzenin nasıl seçildiği, emin olmadığın noktalar.
