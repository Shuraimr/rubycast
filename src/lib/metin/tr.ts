/**
 * All user-facing Turkish copy lives in this single file so an English translation can be added later without hunting
 * through components.
 * Bütün kullanıcı arayüzü metinleri bu tek dosyada durur; ileride İngilizce çeviri bileşenleri tek tek aramadan
 * eklenebilsin diye.
 */

export const tr = {
  uygulamaAdi: "rubycast",

  ustCubuk: {
    agTaraniyor: "Ağ taranıyor",
    agTaraniyorCihaz: (sayi: number) => `Ağ taranıyor · ${sayi} cihaz`,
    mdnsKapali: "mDNS kapalı · yalnızca adb",
    aracEksik: "Araç eksik",
    yenile: "Yenile",
    cihazlaraDon: "Cihazlar",
    cihazEkle: "Cihaz ekle",
    ayarlar: "Ayarlar",
  },

  aracUyari: {
    baslik: "Gerekli araç bulunamadı",
    adbEksik: "adb bulunamadı",
    scrcpyEksik: "scrcpy bulunamadı",
    ikisiEksik: "adb ve scrcpy bulunamadı",
    aciklama:
      "rubycast telefonlarla konuşmak için adb, ekranı yansıtmak için scrcpy kullanır. Kurulumdan sonra Yenile’ye bas ya da Ayarlar’dan yolunu göster.",
    fedoraEtiket: "Fedora",
    fedoraKomut: "sudo dnf install android-tools scrcpy",
    nixEtiket: "Nix",
    nixKomut: "nix develop -c npm run tauri dev",
    ayarlariAc: "Yolları ayarla",
    yenidenDenetle: "Yeniden denetle",
  },

  bolumler: {
    usbIleBagli: "USB ile bağlı",
    agdaBulunanlar: "Ağda bulunanlar",
    sonKullanilanlar: "Son kullanılanlar",
  },

  baglanti: {
    wifi: "Wi-Fi",
    usb: "USB",
    ilkKezGoruluyor: "eşleştirme bekliyor",
    sonGorulme: (zaman: string) => `son görülme ${zaman}`,
    bugun: (saat: string) => `bugün ${saat}`,
    dun: (saat: string) => `dün ${saat}`,
  },

  durum: {
    hazir: "Hazır",
    eslesmemis: "Eşleşmemiş",
    eslestirmeBekliyor: "Eşleştirme bekliyor",
    baglaniyor: "Bağlanıyor",
    yetkisiz: "İzin bekliyor",
    ulasilamiyor: "Ulaşılamıyor",
    yansitiliyor: "Yansıtılıyor",
    kamerada: "Kamerada",
  },

  eylem: {
    yansit: "Yansıt",
    goruntuyeDon: "Görüntüye dön",
    kamerayiDurdur: "Kamerayı durdur",
    durdur: "Durdur",
    eslestir: "Eşleştir",
    baglan: "Bağlan",
    vazgec: "Vazgeç",
    kapat: "Kapat",
    dahaFazla: "Diğer işlemler",
    ayrintilar: "Ayrıntıları göster",
  },

  mod: {
    secimEtiket: "Kullanım kipi",
    ekran: "Ekranı yansıt",
    kamera: "Kamera olarak kullan",
  },

  listeAlt: {
    listedeYokMu: "Listede yok mu?",
    ipIleBaglan: "IP adresiyle bağlan",
  },

  panel: {
    androidSurum: (surum: string) => `Android ${surum}`,
    bilgiYukleniyor: "Telefon bilgisi okunuyor…",
    yetkisizNotu: "Telefondaki “USB / Kablosuz hata ayıklamaya izin ver” uyarısını onayla.",
    eslesmemisNotu: "Bu telefon henüz bu bilgisayarla eşleşmedi. Önce eşleştir.",
    ulasilamiyorNotu: "Telefon şu an ağda görünmüyor. Kablosuz hata ayıklama açıksa Bağlan’ı dene.",
    goruntu: "Görüntü",
    cozunurluk: "Çözünürlük",
    onerilen: (deger: number) => `${deger} (önerilen)`,
    sinirsiz: "Sınırsız",
    kareHizi: "Kare hızı",
    davranis: "Davranış",
    sesiAktar: "Sesi aktar",
    ekraniKapat: "Telefon ekranını kapat",
    // Why: with the screen off, pressing the phone's own power button puts Android to sleep and the stream stops.
    // Neden: ekran kapalıyken telefonun güç tuşuna basmak Android'i uyutur ve akış durur.
    ekraniKapatIpucu: "Açıkken telefonun güç tuşuna basma: telefon uyur ve görüntü durur.",
    uyanikTut: "Uyanık tut",
    uyanikTutIpucu: "Sonraki yansıtmada geçerli",
    pencereyiSigdir: "Pencereyi telefona sığdır",
    pencereyiSigdirIpucu: "Pencere yöneticin izin vermezse pencereyi elle daralt.",
    kisayolTusu: "Kısayol tuşu",
    kisayolTusuAlt: "Alt",
    kisayolTusuSuper: "Super",
    canliFps: (fps: number) => `${fps} fps`,
    klavye: {
      baslik: "Türkçe harfler için klavye düzenini seç",
      aciklama:
        "Telefon bilgisayar klavyesini İngilizce sanıyor; ğ, ş, ı yerine [ ; ' gibi işaretler çıkar. Telefonda açılan sayfada rubycast klavyesine dokunup Türkçe Q’yu seç. Bunu bir kez yapman yeterli.",
      ayariAc: "Telefonda ayarı aç",
      ayarladim: "Ayarladım",
      ayarSatiri: "Türkçe klavye ayarı",
      yenidenGoster: "Yeniden göster",
    },
  },

  kamera: {
    baslat: "Kamerayı başlat",
    durdur: "Kamerayı durdur",
    aciklama:
      'Başlatınca bilgisayarda "rubycast" adında bir kamera ve "rubycast mikrofon" adında bir mikrofon belirir. Zoom, Discord, OBS ya da tarayıcıda bunları seç.',
    bolumKamera: "Kamera",
    hangiKamera: "Hangi kamera",
    yonOn: "Ön",
    yonArka: "Arka",
    cozunurluk: "Çözünürlük",
    cozunurlukOnerilen: "1280×720 (önerilen)",
    kareHizi: "Kare hızı",
    bolumSes: "Ses",
    telefonMikrofonu: "Telefon mikrofonu",
    ekraniKapat: "Telefon ekranını kapat",
    canliEtiket: (ozet: string) => `Canlı · ${ozet}`,
    baslatiliyor: "Kamera başlatılıyor…",
    onizlemeBekleniyor: "Önizleme bekleniyor…",
    onizlemeYok: "Önizleme yok · kamera yine de çalışıyor",
    baglantiKoptu: "Bağlantı koptu",
    yenidenBaglaniyor: (deneme: number, maks: number) =>
      `Yeniden bağlanılıyor (${deneme}/${maks}) · görüşmeye son kare gidiyor`,
    cevir: "Kamerayı çevir",
    fenerAc: "Feneri aç",
    fenerKapat: "Feneri kapat",
    mikrofonSustur: "Mikrofonu sustur",
    mikrofonAc: "Mikrofonu aç",
    yakinlastirma: "Yakınlaştırma",
    ipucu: "Görüntülü görüşmede kamera: rubycast · mikrofon: rubycast mikrofon",
    onizlemeEtiketi: (ad: string) => `${ad} kamera önizlemesi`,
    androidEski: {
      baslik: "Bu telefon kamera olarak kullanılamıyor",
      aciklama: (surum: string) =>
        `Telefon kamerası bilgisayara Android 12 ve üstünde aktarılabiliyor; bu telefon Android ${surum}. Eski telefonlar için yardımcı bir uygulama planlanıyor. Ekranı yansıtma bu telefonda da çalışır.`,
    },
    surucuEksik: {
      baslik: "Önce sanal kamera sürücüsü gerekiyor",
      aciklama:
        "Linux’ta programların telefonu kamera olarak görmesi için v4l2loopback çekirdek modülü kurulmalı. Bir kez yapılır; RPM Fusion deposu açık olmalı.",
      komutlar: `sudo dnf install akmod-v4l2loopback
echo 'options v4l2loopback video_nr=10 \\
  card_label="rubycast" exclusive_caps=1' \\
  | sudo tee /etc/modprobe.d/rubycast.conf
echo v4l2loopback | sudo tee \\
  /etc/modules-load.d/rubycast.conf
sudo modprobe v4l2loopback`,
      kopyala: "Komutları kopyala",
      kopyalandi: "Komutlar panoya kopyalandı",
      yenidenDenetle: "Yeniden denetle",
      surucuBulundu: "Sanal kamera sürücüsü hazır",
      surucuHalaYok: "Sanal kamera sürücüsü henüz bulunamadı",
    },
  },

  yansitma: {
    listeyeDon: "Cihaz listesine dön",
    // Device name and link info live in the tooltip of the "back to devices" button (the mirror view has no top bar).
    // Cihaz adı ve bağlantı bilgisi "cihazlara dön" düğmesinin ipucunda durur (yansıtma görünümünde üst çubuk yok).
    listeyeDonBilgili: (ad: string, bilgi: string) => `Cihaz listesine dön · ${ad} · ${bilgi}`,
    baglaniyor: "Bağlanıyor…",
    goruntuBekleniyor: "Görüntü bekleniyor…",
    baglantiKoptuYeniden: (deneme: number, maks: number) =>
      `Bağlantı koptu · yeniden bağlanılıyor (${deneme}/${maks})`,
    baglantiKoptu: "Bağlantı koptu",
    yenidenDene: "Yeniden dene",
    cozucuHatasiBaslik: "Bu bilgisayar görüntüyü çözemedi",
    cozucuHatasiAciklama:
      "Görüntü çözücü H.264 akışını oynatamadı. İstersen görüntüyü doğrudan scrcpy penceresinde açabilirsin.",
    scrcpyPenceresindeAc: "scrcpy penceresinde aç",
    tamEkranIpucu: "Çıkmak için Esc ya da F11 · araçlar sağ kenarda",
    canvasEtiketi: (ad: string) => `${ad} ekranı`,
    aracSeridiEtiketi: "Yansıtma araçları",
    araclar: {
      geri: "Geri",
      ana: "Ana ekran",
      son: "Son uygulamalar",
      sesArti: "Sesi artır",
      sesEksi: "Sesi azalt",
      guc: "Güç / Ekran",
      klavyeDuzeni: "Klavye düzeni",
      // Tooltip shows the chosen modifier so it never disagrees with the setting.
      // İpucu seçili değiştiriciyi gösterir; ayarla çelişmez.
      kisayollarIpucu: (m: string) =>
        `Klavye kısayolları (${m}+B geri, ${m}+H ana ekran, ${m}+S son uygulamalar, ${m}+↑/↓ ses, ${m}+P güç)`,
      kisayollarKapaliIpucu: "Klavye kısayolları kapalı · açmak için tıkla",
      kisayollarAcildi: (m: string) =>
        `Klavye kısayolları açık (${m}+B geri, ${m}+H ana ekran, ${m}+S son uygulamalar)`,
      kisayollarKapandi: "Klavye kısayolları kapalı",
      kisayollarKapaliUyari: "Kısayollar kapalı, ⌘ ile aç",
      ekranGoruntusu: "Ekran görüntüsü",
      ekranGoruntusuKisayol: "Ctrl+S",
      tamEkran: "Tam ekran",
      tamEkrandanCik: "Tam ekrandan çık",
      tamEkranKisayol: "F11",
    },
  },

  cihazEkle: {
    baslik: "Telefon ekle",
    sekmeQr: "QR kod",
    sekmeKod: "Eşleştirme kodu",
    sekmeIp: "IP adresi",
    qrAdimlar: [
      "Telefonda Geliştirici seçenekleri › Kablosuz hata ayıklama",
      "“QR kodla cihaz eşle”ye dokun",
      "Bu kodu tara",
    ],
    qrBekliyor: "Telefon bekleniyor…",
    qrKalanSure: (sure: string) => `Kod ${sure} sonra yenilenir`,
    qrEslestiriliyor: "Kod okutuldu · eşleştiriliyor…",
    qrBaglaniyor: "Eşleşti · telefona bağlanıyor…",
    qrTamam: "Eşleştirildi ve bağlandı",
    qrYenile: "Kodu yenile",
    kodCihazYokBaslik: "Eşleşmeyi bekleyen telefon görünmüyor",
    kodCihazYokAciklama:
      "Telefonda Ayarlar › Geliştirici seçenekleri › Kablosuz hata ayıklama’yı aç ve “Eşleştirme koduyla cihaz eşleştir”e dokun. Telefon ağda görününce burada seçebilirsin.",
    kodCihazSec: "Telefon",
    ipAciklama: "Telefonun kablosuz hata ayıklama ekranında görünen IP adresi ve portu yaz. Port yazmazsan 5555 kullanılır.",
    ipEtiket: "IP adresi ve port",
    ipYerTutucu: "192.168.1.42:5555",
  },

  eslestirme: {
    baslik: (ad: string) => `${ad} cihazını eşleştir`,
    aciklama:
      "Telefonun kablosuz hata ayıklaması açık ama bu bilgisayarla eşleşmemiş. Telefonda “Eşleştirme koduyla cihaz eşleştir”e dokun, çıkan 6 haneli kodu yaz.",
    portBulundu: (port: number) => `Telefon eşleştirme penceresini açtı · port ${port} bulundu`,
    portBekleniyor: "Telefonda “Eşleştirme koduyla cihaz eşleştir”e dokun",
    kodEtiket: "Eşleştirme kodu",
    haneEtiketi: (n: number) => `Eşleştirme kodu ${n}. hane`,
  },

  bosDurum: {
    baslik: "Ağda telefon bulunamadı",
    aciklama:
      "Telefonda Kablosuz hata ayıklamayı aç ya da USB ile bağla. Telefon ve bilgisayar aynı Wi-Fi'de olmalı.",
    yardim: "Yardım",
    yardimBaslik: "Nasıl bağlanılır?",
    adimlar: [
      "Telefon ve bilgisayar aynı Wi-Fi ağında olsun",
      "Ayarlar › Telefon hakkında › Yapım numarası’na 7 kez dokun",
      "Geliştirici seçenekleri › Kablosuz hata ayıklama’yı aç",
      "İlk kez bağlanıyorsan sağ üstteki Cihaz ekle ile eşleştir",
    ],
    eskiAndroid: "Android 10 veya daha eski mi? Önce USB ile tak.",
  },

  ayarlar: {
    baslik: "Ayarlar",
    gorunum: "Görünüm",
    tema: "Tema",
    palet: "Renk paleti",
    paletler: {
      ruby: "RUBY",
      everforest: "Everforest",
      catppuccin: "Catppuccin",
      gruvbox: "Gruvbox",
      nord: "Nord",
      rosepine: "Rosé Pine",
      tokyonight: "Tokyo Night",
    },
    rubySema: "RUBY renk şeması",
    rubySemalari: {
      tela: "Tela",
      yakut: "Yakut",
      gece: "Gece",
      lavanta: "Lavanta",
      kehribar: "Kehribar",
    },
    catppuccinTadi: "Catppuccin tadı",
    catppuccinTatlari: {
      frappe: "Frappé",
      macchiato: "Macchiato",
      mocha: "Mocha",
    },
    catppuccinAcikNotu: "Açık temada her zaman Latte kullanılır.",
    temaSistem: "Sistem",
    temaKoyu: "Koyu",
    temaAcik: "Açık",
    otomatikBaglan: "Ağda görünce kendiliğinden bağlan",
    yenidenBaglan: "Bağlantı koparsa yeniden dene",
    adbYolu: "adb yolu",
    scrcpyYolu: "scrcpy yolu",
    yolYerTutucu: "Varsayılan (PATH)",
    yolIpucu: "Boş bırakırsan sistem PATH’indeki araç kullanılır. Değişiklik anında kaydedilir.",
    araclarBaslik: "Bulunan araçlar",
    bulunamadi: "Bulunamadı",
  },

  bildirim: {
    ekranGoruntusuAlindi: (yol: string) => `Ekran görüntüsü kaydedildi · ${yol}`,
    baglandi: "Telefona bağlandı",
    eslestirildi: "Telefon eşleştirildi ve bağlandı",
    yansitmaBittiHata: (hata: string) => `Yansıtma sona erdi · ${hata}`,
    yansitmaAcik: "Yansıtma penceresi açık",
  },

  hatalar: {
    adbYok: "adb bulunamadı",
    scrcpyYok: "scrcpy bulunamadı",
    zamanAsimi: "Telefon zamanında yanıt vermedi",
    kodYanlis: "Kod yanlış ya da süresi doldu",
    agdaYok: "Telefon aynı ağda görünmüyor",
    baglanamadi: "Telefona bağlanılamadı",
    eslesmemis: "Bu bilgisayar telefonla eşleşmemiş; önce eşleştir",
    yetkisiz: "Telefonda hata ayıklama iznini onayla",
    eslestirmePortuYok: "Telefonda “Eşleştirme koduyla cihaz eşleştir”e dokun",
    baglantiPortuYok: "Eşleşti ama telefonun bağlantı portu bulunamadı",
    cihazYok: "Cihaz bulunamadı",
    cihazHazirDegil: "Cihaz bağlı değil",
    adresGecersiz: "Adres geçersiz",
    zatenYansitiliyor: "Bu cihaz zaten yansıtılıyor",
    kamerada: "Bu cihaz şu an kamera olarak kullanılıyor",
    surucuYok: "Sanal kamera sürücüsü bulunamadı",
    dosyaYok: "Dosya bulunamadı",
    ekranGoruntusu: "Ekran görüntüsü alınamadı",
    dosya: "Dosya yazılamadı",
    kayit: "Ayarlar kaydedilemedi",
    adb: "adb hatası",
    scrcpy: "scrcpy başlatılamadı",
    ic: "Beklenmeyen hata",
  } as Record<string, string>,
} as const;
