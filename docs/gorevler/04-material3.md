# Görev 04 · Arayüzü Material 3'e geçir

Kabuk komutları sende kapalı; derleme ve denemeyi ben yapacağım. Önce `CLAUDE.md`'yi oku, sonra `docs/tasarim/m3/*.png` görsellerine bak:
`A-cihazlar`, `B-cihaz-ekle`, `D-bos`, `F-acik`. Bunlar kullanıcının onayladığı yeni tasarım (Figma `0EhZpFo5rAmuzjcFG5DROp`, sayfa
"04 · Material 3 bileşenleri" ve "05 · Material 3 ekranlar"). Eski görseller (`docs/tasarim/*.png`) ARTIK GEÇERSİZ.
Yansıtma ekranları (`G-yansitma`, `H-tam-ekran`, `G2-yatay`) bu görevin DIŞINDA (görev 05); yalnızca bileşenleri onlarda da
kullanılacak biçimde yaz.

Kullanıcının şikâyeti: "çok fazla padding var". Yeni tasarım sıkı: kenar boşlukları 16px, satırlar 64px, üst çubuk 64px.

## 1. Belirteçler (`src/app.css`)

Eski `--zemin/--yuzey-*/--vurgu/...` değişkenlerini Material 3 rol adlarıyla DEĞİŞTİR (bütün bileşenlerde güncelle, eski adlar kalmasın):

| rol | koyu | açık |
|---|---|---|
| --m3-primary | #ffb2b9 | #a8253d |
| --m3-on-primary | #67001f | #ffffff |
| --m3-primary-container | #8c1830 | #ffdadb |
| --m3-on-primary-container | #ffdadb | #40000f |
| --m3-secondary-container | #5d3f42 | #ffdadb |
| --m3-on-secondary-container | #ffdadb | #2c1516 |
| --m3-tertiary | #e8c08e | #775a2f |
| --m3-error | #ffb4ab | #ba1a1a |
| --m3-on-error | #690005 | #ffffff |
| --m3-error-container | #93000a | #ffdad6 |
| --m3-on-error-container | #ffdad6 | #410002 |
| --m3-success | #8fd5a6 | #1f6c3f |
| --m3-surface | #1a1112 | #fff8f7 |
| --m3-on-surface | #f0dedf | #22191a |
| --m3-on-surface-variant | #d7c1c3 | #524345 |
| --m3-surface-container-lowest | #140c0d | #ffffff |
| --m3-surface-container-low | #22191a | #fff0f0 |
| --m3-surface-container | #271d1e | #fceaea |
| --m3-surface-container-high | #322828 | #f6e4e4 |
| --m3-surface-container-highest | #3d3233 | #f0dedf |
| --m3-outline | #a08c8e | #857374 |
| --m3-outline-variant | #524345 | #d7c1c3 |
| --m3-inverse-surface | #f0dedf | #382e2f |
| --m3-inverse-on-surface | #382e2f | #feeded |

- Durum katmanları (state layer): hover = içerik renginin %8'i, odak/basılı = %10–12 (`color-mix(in srgb, currentColor 8%, transparent)` ile bir `::before` katmanı). Odak halkası: 2px `--m3-primary`, 2px dışarıda.
- Şekil ölçeği: `--sekil-xs: 4px; --sekil-s: 8px; --sekil-m: 12px; --sekil-l: 16px; --sekil-xl: 28px; --sekil-tam: 999px`.
- Yükseklik: yalnızca 2 gölge belirteci (`--kat-1`, `--kat-2`); kartlar/menüler `--kat-2`.
- Yazı: `font-family: Roboto, system-ui, sans-serif` (Roboto sistemde kurulu; paket EKLEME). M3 tip ölçeği sınıf ya da değişken olarak:
  Headline S 24/32 400 · Title L 22/28 400 · Title M 16/24 500 · Title S 14/20 500 · Body L 16/24 400 · Body M 14/20 400 ·
  Body S 12/16 400 · Label L 14/20 500 · Label M 12/16 500.
- Hareket: M3 standart eğri `cubic-bezier(0.2,0,0,1)`, kısa 100ms, orta 250ms; `prefers-reduced-motion`'da yok. Boşta sürekli animasyon yok
  (tarama göstergesi yalnızca tarama sürerken döner — bu bir "iş sürüyor" göstergesi, boşta değil).
- Tema: koyu, açık, sistem (mevcut `data-tema` mantığını koru).

## 2. Bileşenler (`src/lib/bilesenler/`) — Figma 04 sayfasıyla birebir

- **Dugme**: stiller `dolu` (primary/on-primary), `ton` (secondary-container), `cizgi` (1px outline-variant, metin primary), `metin`
  (yalnız primary metin), `hata` (error-container). Yükseklik 40, köşe tam yuvarlak, yatay dolgu 24 (ikonluysa sol 16), ikon 18, Label L.
- **IkonDugmesi** (eski AracDugmesi'nin yerine; adını değiştir): 40×40 kap, 24 ikon, stiller `standart` (on-surface-variant),
  `dolu`, `ton`, `cizgi`, `secili` (açık/kapalı durumlu düğmeler için: inverse-surface). Her zaman `aria-label` + M3 ipucu.
- **Ipucu** (yeni): M3 sade ipucu — inverse-surface zemin, inverse-on-surface metin, köşe 4, dolgu 4/8, Body S; isteğe bağlı kısayol
  (%70 opaklık). 500ms bekleyip açılır, düğmenin YANINDA (dikey şeritte sağda, yatay çubukta altta) konumlanır; ekran kenarına taşmaz.
- **DurumCipi**: 32 yükseklik, köşe 8, 1px outline-variant çerçeve, solda 8px renkli nokta, Label L. Yansıtılıyor = primary-container
  zemin, çerçevesiz. Noktalar: hazır success, eşleşmemiş tertiary, yansıtılıyor primary, ulaşılamıyor outline, yetkisiz error.
- **CihazSatiri**: 64 yükseklik, köşe 12, dolgu 8/12, aralık 12. Solda 40×40 köşe-12 kapta 24 ikon (seçiliyse primary zemin), başlık
  Body L, alt satır Body M on-surface-variant, sağda durum çipi + ⋮ ikon düğmesi. Seçili = secondary-container zemin.
- **Anahtar**: M3 switch 52×32, açıkken primary iz + 24px on-primary tutamak, kapalıyken surface-container-highest iz + 2px outline
  çerçeve + 16px outline tutamak.
- **BolumluDugme** (yeni; QR / Eşleştirme kodu / IP adresi için): 40 yükseklik, 1px outline çerçeve, tam yuvarlak; seçili bölüm
  secondary-container + ✓ ikonu.
- **Secici**, **KodGirdisi**: M3 çizgili metin alanı (56 yükseklik, köşe 4, 1px outline, odakta 2px primary, etiket çerçevenin üstünde).
- **Kart**: surface-container-high, köşe 16, dolgu 16, `--kat-2`. Düğmesinin yanında/altında açılır (CLAUDE.md kuralı).
- `Ikon.svelte`'e `solOk` (geri ok, ← yönünde) ekle.

## 3. Ekranlar

- **UstCubuk**: 64px, surface zemin, dolgu 8/12/8/16. Solda 32px köşe-8 primary logo kutusu (içinde on-primary `baglanti` ikonu) +
  "rubycast" Title L; sağda tarama göstergesi (16px dönen yay + "Ağ taranıyor · N cihaz" Body M), yenile ikon düğmesi, "Cihaz ekle"
  dolu düğme, ayarlar ikon düğmesi.
- **Gövde**: dolgu 0/16/16/16, iki bölme arası 16. Sol **liste bölmesi** (zeminsiz): bölüm başlıkları ("USB ile bağlı", "Ağda
  bulunanlar", "Son kullanılanlar") Title S primary, dolgu 16/12/8/12. Sağ **ayrıntı bölmesi** 400px, surface-container, köşe 16,
  dolgu 16, aralık 16: üstte 54×120 önizleme + ad (Headline S) + "Marka · Android N · çözünürlük" (Body M) + durum çipi; altında tam
  genişlik "Yansıt" dolu düğme (yansıtılıyorsa "Görüntüyü aç" + yanında "Durdur" ton düğmesi); sonra "Görüntü" (Çözünürlük,
  Kare hızı, Bit hızı — seçici satırları 48px) ve "Davranış" (anahtar satırları 48px) bölümleri. Satırlar arasında çizgi YOK.
- **CihazEkleKarti / EslestirmeKarti**: "Cihaz ekle" düğmesinin ALTINDA açılan kart (görsel B): başlık "Telefon ekle" Title M,
  BolumluDugme (QR kod / Eşleştirme kodu / IP adresi), içerik: QR (168px, köşe 12, beyaz zemin) + yanında numaralı adımlar (Body M
  on-surface-variant) + "Telefon bekleniyor…" (Label L primary, küçük dönen yay). Diğer sekmelerde mevcut kod/IP alanları M3 metin
  alanıyla.
- **BosDurum** (görsel D): ortada 80px köşe-28 secondary-container kapta 40px wifi ikonu, "Ağda telefon bulunamadı" Title L, açıklama
  Body M (360px, ortalı), "Cihaz ekle" dolu + "Yardım" metin düğmesi.
- **AyarlarKarti**, **AracUyari**, **Bildirim**: aynı belirteçlerle (Bildirim = M3 snackbar: inverse-surface, köşe 4, Body M, sağda
  primary-inverse metin düğmesi).
- Görev 03'ün klavye ipucu kartı şimdilik yerinde kalsın ama M3 belirteçleriyle (görev 05'te araç şeridine taşınacak).

## Kurallar

Metinler yalnız `src/lib/metin/tr.ts`. Yorumlar İngilizce + Türkçe. Yeni npm paketi YOK. Aynı ekranda aynı eylem iki kez durmaz.
Mevcut davranışı (komutlar, olaylar, klavye kısayolları) bozma; bu görev görünüm görevi.

Bitince Türkçe kısa özet: değişen/yeni/silinen dosyalar, emin olmadığın yerler.
