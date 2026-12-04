# Görev 03 · Türkçe klavye düzeni uyarısı

Önce `CLAUDE.md`'yi oku. Kabuk komutları sende kapalı; derleme/denemeyi ben yapacağım.

## Durum

`src-tauri/src/yansitma.rs` scrcpy'yi `--keyboard=uhid` ile başlatıyor: telefon bilgisayar klavyesini "scrcpy" adlı gerçek bir
fiziksel klavye olarak görüyor. Telefon bu klavyenin düzenini bilmediği için İngilizce (ABD) varsayıyor: Türkçe klavyede ğ/ü'ye
basınca `[` `]`, ş/i'ye basınca `;` `'` çıkıyor. Çözüm telefonda bir kez: Ayarlar › Fiziksel klavye › scrcpy › **Türkçe (Q)**
(ya da F). Telefon bunu hatırlıyor. Kullanıcı bunu kendisi denedi, çalışıyor; şimdi uygulama bunu kullanıcıya söylemeli.

Düzenin seçilip seçilmediği adb'den güvenilir biçimde OKUNAMIYOR (`dumpsys input` her zaman `<not set>` diyor), bu yüzden
algılama yok: kullanıcı "Ayarladım" diyene kadar ipucu gösterilir.

## İstenen

1. **Rust:** `adb.rs`'e `klavye_ayari_ac(&self, seri)` → `adb -s <seri> shell am start -a android.settings.HARD_KEYBOARD_SETTINGS`
   (argüman dizisi; diğer yöntemler gibi). `komutlar.rs`'e `klavye_ayari_ac(kimlik)` komutu (yalnızca cihaz yansıtılırken
   anlamlı; `hazir_seri` gibi bir denetimle; yansıtılan cihazın seri numarası `Yansitiliyor` durumunda da alınabilmeli — gerekirse
   yardımcıyı genişlet). `lib.rs`'teki `generate_handler!` listesine ekle.
2. **Profil:** `depo.rs` `Profil`'e `klavye_ayarlandi: bool` (varsayılan false; serde default olduğu için eski dosyalar bozulmaz).
   `api.ts` tipini güncelle.
3. **Arayüz (`CihazPaneli.svelte`):** cihaz yansıtılırken ve `klavyeAyarlandi` false iken, araç şeridinin altında küçük bir bilgi
   satırı/kartı (mevcut bileşenlerle ve CSS değişkenleriyle; yeni renk yok, uyarı sarısı değil sakin bilgi tonu):
   - Başlık: "Türkçe harfler için klavye düzenini seç"
   - Açıklama: "Telefon bilgisayar klavyesini İngilizce sanıyor; ğ, ş, ı yerine [ ; ' gibi işaretler çıkar. Telefonda açılan
     sayfada scrcpy klavyesine dokunup Türkçe Q'yu seç. Bunu bir kez yapman yeterli."
   - Düğmeler: "Telefonda ayarı aç" (komutu çağırır; hata olursa mevcut bildirim/toast yoluyla göster) ve "Ayarladım"
     (profilde `klavyeAyarlandi = true` kaydeder, satır kaybolur).
   - Ayrıca küçük not: "Kısayol: scrcpy penceresinde Alt+K".
   - Ayarlar kartında (profil ayarları neredeyse orada) "Türkçe klavye ayarı" satırı: `klavyeAyarlandi` true ise ipucunu geri
     getirmek için "Yeniden göster" bağlantısı/düğmesi. Aynı eylem aynı ekranda iki kez durmasın.
   - Bütün metinler `src/lib/metin/tr.ts`'e.
4. Kod yorumları önce İngilizce sonra Türkçe, "neden"i anlatsın (UHID neden, neden algılama yok).

Bitince Türkçe kısa özet: değişen dosyalar, emin olmadığın yerler.
