# Görev 09 · Yansıtma: ses kalitesi, canlı ayarlar, klavye kısayolları, sıkı yerleşim

> Bu bilgisayarda DERLEME YASAK (`cargo`, `tauri`, `npm run build`). Tek yerel denetim: `nix develop -c npm run check`.
> Rust tarafını derleyemezsin: dikkatli yaz, `cargo test`'e girecek birim testlerini ekle; CI derleyip doğrular.
> Önce `CLAUDE.md`'deki "Ne okunur" tablosu. Açılacak dosyalar: `src-tauri/src/yansitma.rs`, `src-tauri/src/akis.rs`,
> `src-tauri/src/komutlar.rs`, `src-tauri/src/depo.rs`, `src/lib/ekranlar/YansitmaGorunumu.svelte`,
> `src/lib/ekranlar/CihazPaneli.svelte`, `src/lib/api.ts`, `src/lib/metin/tr.ts`.

Kullanıcının sözleri (2026-12-18): "sesler berbat", "telefondan gelen ses boğuk ve bozuk", "ses vb seçenekleri çalışmıyor",
"klavye kısayolunu açıp kapayabileceğimiz bir anahtar, Super + bir şey geri olsun", "neden bu kadar padding var".

## 1. Ses kalitesi (`yansitma.rs` › `ses_baslat`)

Şu an yalnız-ses scrcpy süreci varsayılanlarla açılıyor (Opus 128 kbit, 50 ms tampon) → boğuk ve kesik.
- USB bağlantısında `--audio-codec=raw` (kayıpsız PCM; USB bant genişliği yeter). Wi-Fi'de `--audio-codec=opus --audio-bit-rate=256K`.
  Bağlantı türü zaten biliniyor (ayrıntı başlığında "USB · 864×1920"); fonksiyona parametre olarak geçir.
- `--audio-buffer=80` (kesilmeleri önler; 30–50 ms gecikme farkı yansıtmada fark edilmez).
- Argüman dizisini üreten saf bir fonksiyon yaz (`ses_argumanlari(baglanti) -> Vec<String>`) ve iki birim testi ekle (USB, Wi-Fi).

## 2. Ayarlar oturum sürerken çalışsın

Şu an profil (`ses`, `ekrani_kapat`, `uyanik_tut`) yalnızca yansıtma başlarken okunuyor (`akis.rs` ~780–790); oturum açıkken
değiştirmek etkisiz.
- **Sesi aktar** değişince: açıldıysa `ses_baslat`, kapandıysa var olan `YardimciSurec::durdur()`. Süreç tutamacı oturumda saklanır.
- **Telefon ekranını kapat** değişince: kontrol kanalına `kodla_ekran_gucu(!kapat)` gönder (başlangıçta zaten kullanılıyor).
- **Uyanık tut** scrcpy sunucusu parametresi: canlı değişemez. Arayüzde bu satırın altında küçük ipucu: "Sonraki yansıtmada geçerli"
  (metin `tr.ts`'e).
- Bunun için yeni bir Tauri komutu (`yansitma_ayari_degisti(kimlik, ayar)`) ya da profil kaydetme komutunun içinden çağrı;
  hangisi daha az dokunuyorsa onu seç ve özette gerekçesini yaz.

## 3. Klavye kısayolları (araç şeridine anahtar)

Kullanıcı kararı: kısayollar kompozitör (niri) ayarına bağlı olmaz; uygulama, yansıtma görünümü açıkken tuşları kendisi
dinler (tarayıcı kısayolları gibi), her Wayland masaüstünde çalışır. Super çoğu masaüstünde yutulduğu için varsayılan
değiştirici (M) **Alt**.

- Araç şeridinin en altına (tam ekran düğmesinin üstüne, ayırıcıyla) **klavye kısayolları anahtarı**: ikon düğmesi, açıkken
  `ton` vurgulu. İpucu seçili değiştiriciyi gösterir ("Alt+B geri, Alt+H ana ekran, Alt+S son uygulamalar, Alt+↑/↓ ses, Alt+P güç").
  Profilde saklanır (`klavyeKisayollari`), varsayılan **açık**.
- Cihaz ayrıntı bölmesi, Davranış grubu: "Kısayol tuşu: Alt | Super" iki bölümlü düğme (`kisayolTusu`, varsayılan Alt).
- Tablo (scrcpy ile aynı, tek sabit tablo `src/lib/kisayollar.ts`):

  | Kısayol | Eylem |
  |---|---|
  | M+B / M+Backspace | Geri |
  | M+H | Ana ekran |
  | M+S | Son uygulamalar |
  | M+↑ | Ses + |
  | M+↓ | Ses − |
  | M+P | Güç (tek basış) |

- Değiştiricili kombinasyon eyleme dönüşür, telefona tuş olarak gitmez; seçili değiştirici tuşun kendisi de kısayollar
  açıkken telefona gitmez. Değiştiricisiz tuşlar bugünkü gibi UHID ile telefona gider. Ctrl/Shift/AltGr ile birleşenler
  kısayol sayılmaz (Türkçe Q simgeleri bozulmasın). Kapalıyken hiçbir kısayol çalışmaz.
- İpucu/aria metinleri `tr.ts`'e.

## 4. Sıkı yerleşim ("hayvan gibi padding")

Kullanıcı eski M3 tasarımını da "çok padding" diye reddetmişti. Hedef: görüntü olabildiğince büyük, boşluk yok denecek kadar az.
- Video alanının etrafındaki kart çerçevesi/zemini ve iç dolgusu kalksın; görüntü üst çubuğun hemen altından pencerenin altına
  kadar uzansın (üstte ve altta en çok 8px). Yatayda görüntü en-boy oranıyla ortalanır.
- Araç şeridi görüntünün sağ kenarına 8px mesafede yapışık durur (şimdi araya boş alan giriyor). Düğmeler 36px, şerit iç dolgusu
  4px, düğmeler arası 2px, ayırıcılar 4px. `seritG` sabitini buna göre güncelle.
- Üst uygulama çubuğu: yükseklik 48px, yatay dolgu 8px.
- Tam ekran kipini bozma. Renk/süre yalnızca CSS değişkenleri; `prefers-reduced-motion` korunur.

## Bitti sayılır

- `nix develop -c npm run check` 0 hata. Rust için yeni birim testleri yazılmış (CI çalıştıracak).
- Türkçe kısa özet: değişen dosyalar, kısayol tablosu, emin olmadığın noktalar (özellikle derlenemeyen Rust kodu).
