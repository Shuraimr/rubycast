# Görev 10 · Pencere telefona sarılır, launcher paletleri, eski profil göçü

> Bu bilgisayarda DERLEME YASAK (`cargo`, `tauri`, `npm run build`). Tek yerel denetim: `nix develop -c npm run check`.
> Rust'ı derleyemezsin: dikkatli yaz, birim testi ekle; CI doğrular.
> Önce `CLAUDE.md`'deki "Ne okunur" tablosu. Tasarım: Figma `0EhZpFo5rAmuzjcFG5DROp`, sayfa 06, **G2** çerçeveleri
> (`20:1232` ana, `20:1328` not, alt satırda 8 palet kopyası). G1 artık geçersiz.

Kullanıcının sözleri (2026-12-18): "kenarlarda çok absürt boşluk var, çok daha temiz ve küçük tasarla",
"uygulama rubylauncher'ın renk seçeneklerini de desteklesin", "bağlanınca telefonumun ekranını kapatıyor ve görüntü donuyor".

## 1. Eski profil göçü (önce bu)

Telefonda donmanın nedeni (logcat ile doğrulandı): eski sürümden kalan profil `ekraniKapat: true` taşıyor. Ekran kararıyor,
kullanıcı telefonun güç tuşuna basıyor, Android 16 cihazı uyutuyor ve scrcpy'nin sanal ekranı da kapanıyor (`VirtualDisplayAdapter:
Changing state of virtual display scrcpy from ON to OFF`). Görüntü böyle donuyor.
- `depo.rs`: ayar dosyasına `surum` alanı (yoksa 1). 1 → 2 göçünde her profilin **yansıtma** `ekrani_kapat` değeri `false` olur
  (kamera ayarı `ekrani_kapat` dokunulmaz). Göç bir kez çalışır, sonra `surum: 2` yazılır. Birim testi: eski JSON → false, surum 2.
- Ayrıntı bölmesindeki "Telefon ekranını kapat" satırının altına ipucu (`tr.ts`): "Açıkken telefonun güç tuşuna basma: telefon uyur
  ve görüntü durur."

## 2. Pencere telefona sarılır (G2)

- Yansıtma görünümünde **üst uygulama çubuğu yok**. Cihaz adı ve bağlantı bilgisi ("USB · 864×1920 · 60 fps · 9 ms"), şeridin en
  üstündeki "cihazlara dön" düğmesinin ipucunda.
- İlk görüntü boyutu gelince pencere görüntünün en-boy oranına göre yeniden boyutlanır (Tauri `getCurrentWindow().setSize`):
  yükseklik = mevcut pencere yüksekliği (ekranın %90'ını geçmez), genişlik = görüntü genişliği + 4 + 44 + 4 + 4. Döndürmede
  (görüntü yatay olunca) yeniden hesaplanır. Yansıtmadan çıkınca önceki pencere boyutu geri gelir. Tam ekranda boyut değişmez.
- Görüntü çevresinde 4 px, şerit görüntüden 4 px uzakta, 44 px genişliğinde, tam yükseklikte, köşe 10. Düğme 36 px, simge 20 px,
  aralık 2 px, ayırıcı 5 px yüksekliğinde (içinde 24×1 çizgi).
- Şerit sırası: cihazlara dön · ayırıcı · geri, ana, son · ayırıcı · ses+, ses−, güç · ayırıcı · klavye, ekran görüntüsü, kısayollar ·
  (esnek boşluk) · tam ekran · Durdur. Kısayollar açıkken `ton` zemin + `ton-ustu` simge. Durdur: `kritik` simge, zemini
  `kritik`in zemine %30 karışımı.

## 3. Renk paletleri (RUBY launcher ile aynı)

Kaynak: `~/Projeler/ruby-launcher/core/designsystem/src/main/kotlin/com/shurai/ruby/core/designsystem/theme/RubyColors.kt`
(koyu ve açık değerler, yorumlarıyla). Değerleri oradan aynen al, kendin uydurma.
- Paletler: **RUBY** (renk şeması: Tela [varsayılan], Yakut, Gece, Lavanta, Kehribar), Everforest, Catppuccin (koyu tat: Frappé,
  Macchiato, Mocha; açıkta Latte), Gruvbox, Nord, Rosé Pine, Tokyo Night. Tema: Sistem / Koyu / Açık (bugünkü gibi).
- Token adları launcher'la aynı: `--zemin`, `--yuzey-1..3`, `--kenar`, `--yazi`, `--yazi-2`, `--ton`, `--ton-ustu`, `--vurgu`,
  `--vurgu-ustu`, `--uyari`, `--kritik`. Tek dosya `src/lib/paletler.ts` (palet → koyu/açık token haritası) + kökte
  `data-palet` ve `data-tema` öznitelikleri. Bugünkü sabit renkler bu tokenlara bağlanır; bileşenlerde ham renk kalmaz.
- Ayarlar: `ayarlar.palet` (varsayılan `ruby`), `ayarlar.rubySema` (varsayılan `tela`), `ayarlar.catppuccinTadi` (`mocha`).
  Ayarlar ekranında "Görünüm" grubu: tema (üç bölümlü düğme) ve palet kartları (her kartta zemin/yüzey/vurgu renk örneği,
  seçili kartta `vurgu` çerçeve). RUBY seçiliyken altında şema çipleri, Catppuccin seçiliyken tat çipleri.
- Paletler MIT lisanslı (launcher'daki notla aynı); README'nin teşekkür bölümüne bir satır.

## Bitti sayılır

- `nix develop -c npm run check` 0 hata; Rust göç testi yazılmış.
- Türkçe kısa özet: değişen dosyalar, pencere boyutlandırmanın nasıl hesaplandığı, emin olmadığın noktalar.
