<script lang="ts">
  // Root rubycast application shell: coordinates Tauri events, device selection, anchored popovers,
  // screen mirroring / webcam mode state, and keyboard navigation.
  // rubycast kök uygulama kabuğu: Tauri olaylarını, cihaz seçimini, düğmeye bağlı kartları,
  // ekran yansıtma / web kamerası durumlarını ve klavye kısayollarını yönetir.
  import { onMount } from "svelte";
  import type { UnlistenFn } from "@tauri-apps/api/event";
  import {
    akisDurumuDinle,
    araclariDenetle,
    ayarlarAl,
    ayarlarKaydet,
    baglan,
    cihazBilgisiAl,
    cihazlariAl,
    cihazlariDinle,
    hataMetni,
    kameraDurdur,
    kameraDurumuAl,
    kameraDurumuDinle,
    kameraSurucuDenetle,
    profilAl,
    profilKaydet,
    qrDurumuDinle,
    yansit,
    yansitmaBittiDinle,
    yansitmayiDurdur,
    type AkisDurumu,
    type AracDurumu,
    type Ayarlar,
    type Cihaz,
    type CihazBilgisi,
    type KameraDurumu,
    type Profil,
    type QrDurumu,
  } from "./lib/api";
  import { tr } from "./lib/metin/tr";
  import { paletiUygula } from "./lib/paletler";
  import { darPencereMi } from "./lib/pencere";
  import UstCubuk from "./lib/ekranlar/UstCubuk.svelte";
  import AracUyari from "./lib/ekranlar/AracUyari.svelte";
  import CihazListesi from "./lib/ekranlar/CihazListesi.svelte";
  import CihazPaneli from "./lib/ekranlar/CihazPaneli.svelte";
  import YansitmaGorunumu from "./lib/ekranlar/YansitmaGorunumu.svelte";
  import BosDurum from "./lib/ekranlar/BosDurum.svelte";
  import CihazEkleKarti, { type EkleSekmesi } from "./lib/ekranlar/CihazEkleKarti.svelte";
  import EslestirmeKarti from "./lib/ekranlar/EslestirmeKarti.svelte";
  import AyarlarKarti from "./lib/ekranlar/AyarlarKarti.svelte";
  import Bildirim from "./lib/ekranlar/Bildirim.svelte";

  const VARSAYILAN_AYARLAR: Ayarlar = {
    tema: "sistem",
    palet: "ruby",
    rubySema: "tela",
    catppuccinTadi: "mocha",
    otomatikBaglan: true,
    yenidenBaglan: true,
  };

  function varsayilanProfil(): Profil {
    return {
      mod: "ekran",
      maksBoyut: 1920,
      fps: 60,
      ses: true,
      ekraniKapat: false,
      uyanikTut: true,
      klavyeAyarlandi: false,
      klavyeKisayollari: true,
      kisayolTusu: "alt",
      pencereyiSigdir: true,
      kamera: {
        yon: "front",
        boyut: "1280x720",
        fps: 30,
        mikrofon: true,
        ekraniKapat: true,
      },
    };
  }

  // Core data / Ana veriler
  let cihazlar = $state<Cihaz[]>([]);
  let seciliKimlik = $state<string | null>(null);
  let beklenenSecim = $state<string | null>(null);
  let ayarlar = $state<Ayarlar>({ ...VARSAYILAN_AYARLAR });
  let araclar = $state<AracDurumu | null>(null);
  let yenileniyor = $state(false);

  // Selected device inspector state / Seçili cihaz panel durumu
  let profil = $state<Profil>(varsayilanProfil());
  let profilKimlik = $state<string | null>(null);
  let cihazBilgisi = $state<CihazBilgisi | null>(null);
  let bilgiYukleniyor = $state(false);

  // In-app mirror & webcam state / Uygulama içi yansıtma ve web kamerası durumları
  let gorunenYansitmaKimlik = $state<string | null>(null);
  let sonGorunenCihaz = $state<Cihaz | null>(null);
  let akisDurumlari = $state<Record<string, AkisDurumu>>({});
  let disYansitmalar = $state<Record<string, boolean>>({});
  let kameraDurumlari = $state<Record<string, KameraDurumu>>({});
  let kameraSurucuYolu = $state<string | null>(null);
  let kameraSurucuDenetlendi = $state(false);

  // Popover state & anchor buttons / Kart durumları ve tetik düğmeleri
  let cihazEkleDugme = $state<HTMLButtonElement | null>(null);
  let ayarlarDugme = $state<HTMLButtonElement | null>(null);

  let cihazEkleAcik = $state(false);
  let cihazEkleTetik = $state<HTMLElement | null>(null);
  let cihazEkleSekme = $state<EkleSekmesi>("qr");
  let qrDurum = $state<QrDurumu | null>(null);

  // Store ID instead of snapshot so live mDNS port updates flow straight into the pairing card.
  // Anlık kopya yerine kimlik sakla ki canlı mDNS port güncellemeleri eşleştirme kartına anında aksın.
  let eslestirmeKimlik = $state<string | null>(null);
  let eslestirmeTetik = $state<HTMLElement | null>(null);

  let ayarlarAcik = $state(false);

  // Narrow layout (< DAR_PENCERE_PX): one column. The list comes first; tapping a device opens the detail full width
  // (N2) with a back button. `darAyrintiAcik` is only that "detail is showing" flag; the device selection itself is
  // shared with the wide layout. The width is the window's own `innerWidth`, so no resize observer is needed.
  // Dar düzen (< DAR_PENCERE_PX): tek sütun. Önce liste gelir; cihaza dokununca ayrıntı tam genişlikte açılır (N2),
  // üstte geri düğmesiyle. `darAyrintiAcik` yalnızca "ayrıntı görünüyor" bayrağıdır; cihaz seçimi geniş düzenle ortaktır.
  // Genişlik pencerenin kendi `innerWidth` değeridir, ayrı bir boyut gözlemcisi gerekmez.
  let pencereGenislik = $state(window.innerWidth);
  let darAyrintiAcik = $state(false);
  const dar = $derived(darPencereMi(pencereGenislik));

  // Toast notification / Bildirim
  let bildirim = $state<{ metin: string; tur: "bilgi" | "hata" } | null>(null);
  let bildirimZamanlayici: number | null = null;

  const seciliCihaz = $derived(cihazlar.find((c) => c.kimlik === seciliKimlik) ?? null);
  const gorunenYansitmaCihaz = $derived.by(() => {
    if (!gorunenYansitmaKimlik) return null;
    const canli = cihazlar.find((c) => c.kimlik === gorunenYansitmaKimlik);
    if (canli) return canli;
    return sonGorunenCihaz?.kimlik === gorunenYansitmaKimlik ? sonGorunenCihaz : null;
  });
  const bulunanSayisi = $derived(cihazlar.filter((c) => c.durum !== "ulasilamiyor").length);
  const eslestirmeCihaz = $derived(
    eslestirmeKimlik ? (cihazlar.find((c) => c.kimlik === eslestirmeKimlik) ?? null) : null,
  );
  const aracEksik = $derived(araclar !== null && (!araclar.adb.bulundu || !araclar.scrcpy.bulundu));
  // The detail pane shows alone only in the narrow layout, and only for a device that still exists.
  // Ayrıntı bölmesi yalnızca dar düzende ve hâlâ var olan bir cihaz için tek başına görünür.
  const darAyrintiGorunur = $derived(dar && darAyrintiAcik && seciliCihaz !== null);
  const herhangiKartAcik = $derived(cihazEkleAcik || eslestirmeCihaz !== null || ayarlarAcik);

  function bildir(metin: string, tur: "bilgi" | "hata" = "bilgi") {
    bildirim = { metin, tur };
    if (bildirimZamanlayici !== null) {
      window.clearTimeout(bildirimZamanlayici);
    }
    bildirimZamanlayici = window.setTimeout(
      () => {
        bildirim = null;
        bildirimZamanlayici = null;
      },
      tur === "hata" ? 6000 : 4500,
    );
  }

  function bildirimKapat() {
    bildirim = null;
    if (bildirimZamanlayici !== null) {
      window.clearTimeout(bildirimZamanlayici);
      bildirimZamanlayici = null;
    }
  }

  function tumKartlariKapat() {
    cihazEkleAcik = false;
    eslestirmeKimlik = null;
    ayarlarAcik = false;
  }

  function listeGuncelle(yeniListe: Cihaz[]) {
    cihazlar = yeniListe;
    if (beklenenSecim && yeniListe.some((c) => c.kimlik === beklenenSecim)) {
      seciliKimlik = beklenenSecim;
      beklenenSecim = null;
    } else if (yeniListe.length === 0) {
      seciliKimlik = null;
    } else if (!seciliKimlik || !yeniListe.some((c) => c.kimlik === seciliKimlik)) {
      seciliKimlik = yeniListe[0].kimlik;
    }

    if (eslestirmeKimlik && !yeniListe.some((c) => c.kimlik === eslestirmeKimlik)) {
      eslestirmeKimlik = null;
    }
  }

  // The OS dark/light preference, needed when the theme is "Sistem". / "Sistem" temasında gereken işletim sistemi koyu/açık tercihi.
  let sistemKoyu = $state(window.matchMedia("(prefers-color-scheme: dark)").matches);

  $effect(() => {
    const sorgu = window.matchMedia("(prefers-color-scheme: dark)");
    const degisti = (olay: MediaQueryListEvent) => {
      sistemKoyu = olay.matches;
    };
    sorgu.addEventListener("change", degisti);
    return () => sorgu.removeEventListener("change", degisti);
  });

  // Write the chosen palette's tokens plus `data-palet` / `data-tema` onto <html> whenever a setting or the OS
  // preference changes. / Ayar ya da işletim sistemi tercihi değiştikçe seçili paletin token'larını ve `data-palet` /
  // `data-tema` niteliklerini <html> üstüne yaz.
  $effect(() => {
    paletiUygula(
      document.documentElement,
      {
        tema: ayarlar.tema,
        palet: ayarlar.palet,
        rubySema: ayarlar.rubySema,
        catppuccinTadi: ayarlar.catppuccinTadi,
      },
      sistemKoyu,
    );
  });

  // Load the selected device's saved profile and any active webcam status whenever selection changes.
  // Seçim değiştikçe seçili cihazın kayıtlı profilini ve varsa etkin kamera durumunu yükle.
  $effect(() => {
    const kimlik = seciliKimlik;
    if (!kimlik) {
      profil = varsayilanProfil();
      profilKimlik = null;
      return;
    }
    let iptal = false;
    profilAl(kimlik)
      .then((p) => {
        if (!iptal) {
          profil = p;
          profilKimlik = kimlik;
        }
      })
      .catch(() => {
        if (!iptal) {
          profil = varsayilanProfil();
          profilKimlik = kimlik;
        }
      });
    kameraDurumuAl(kimlik)
      .then((durum) => {
        if (!iptal && durum) {
          kameraDurumlari = { ...kameraDurumlari, [kimlik]: durum };
        }
      })
      .catch(() => {});
    return () => {
      iptal = true;
    };
  });

  // Fetch phone metadata (manufacturer, Android version) when the selected phone is connected.
  // Seçili telefon bağlıyken telefon bilgisini (üretici, Android sürümü) çek.
  $effect(() => {
    const kimlik = seciliCihaz?.kimlik;
    const durum = seciliCihaz?.durum;
    if (!kimlik || (durum !== "hazir" && durum !== "yansitiliyor" && durum !== "kamerada")) {
      cihazBilgisi = null;
      bilgiYukleniyor = false;
      return;
    }
    let iptal = false;
    bilgiYukleniyor = true;
    cihazBilgisiAl(kimlik)
      .then((b) => {
        if (!iptal) cihazBilgisi = b;
      })
      .catch(() => {
        if (!iptal) cihazBilgisi = null;
      })
      .finally(() => {
        if (!iptal) bilgiYukleniyor = false;
      });
    return () => {
      iptal = true;
    };
  });

  onMount(() => {
    const dinleyiciler: UnlistenFn[] = [];
    let kapandi = false;

    const ekle = (p: Promise<UnlistenFn>) => {
      p.then((u) => {
        if (kapandi) u();
        else dinleyiciler.push(u);
      }).catch(() => {});
    };

    ekle(cihazlariDinle(listeGuncelle));

    ekle(
      qrDurumuDinle((durum) => {
        qrDurum = durum;
        if (durum.asama === "tamam") {
          cihazEkleAcik = false;
          if (durum.kimlik) {
            beklenenSecim = durum.kimlik;
            if (cihazlar.some((c) => c.kimlik === durum.kimlik)) {
              seciliKimlik = durum.kimlik;
              beklenenSecim = null;
            }
          }
          bildir(tr.bildirim.eslestirildi);
        }
      }),
    );

    ekle(
      yansitmaBittiDinle((sonuc) => {
        const disKopya = { ...disYansitmalar };
        delete disKopya[sonuc.kimlik];
        disYansitmalar = disKopya;

        if (sonuc.kod !== null && sonuc.kod !== 0 && sonuc.hata) {
          bildir(tr.bildirim.yansitmaBittiHata(sonuc.hata), "hata");
        }
      }),
    );

    ekle(
      akisDurumuDinle((durum) => {
        if (durum.asama === "bitti") {
          const kopya = { ...akisDurumlari };
          delete kopya[durum.kimlik];
          akisDurumlari = kopya;
          if (gorunenYansitmaKimlik === durum.kimlik) {
            gorunenYansitmaKimlik = null;
          }
          return;
        }
        akisDurumlari = { ...akisDurumlari, [durum.kimlik]: durum };
      }),
    );

    ekle(
      kameraDurumuDinle((durum) => {
        if (durum.durum === "kapali") {
          const kopya = { ...kameraDurumlari };
          delete kopya[durum.kimlik];
          kameraDurumlari = kopya;
          return;
        }
        if (durum.durum === "hata") {
          const kopya = { ...kameraDurumlari };
          delete kopya[durum.kimlik];
          kameraDurumlari = kopya;
          if (durum.hata) {
            bildir(durum.hata, "hata");
          }
          return;
        }
        kameraDurumlari = { ...kameraDurumlari, [durum.kimlik]: durum };
      }),
    );

    // Initial state load / İlk durum yüklemesi
    void Promise.all([
      ayarlarAl()
        .then((a) => (ayarlar = a))
        .catch(() => {}),
      araclariDenetle()
        .then((d) => (araclar = d))
        .catch(() => {}),
      cihazlariAl()
        .then(listeGuncelle)
        .catch(() => {}),
      kameraSurucuDenetle()
        .then((yol) => {
          kameraSurucuYolu = yol;
          kameraSurucuDenetlendi = true;
        })
        .catch(() => {
          kameraSurucuYolu = null;
          kameraSurucuDenetlendi = true;
        }),
    ]);

    return () => {
      kapandi = true;
      if (bildirimZamanlayici !== null) window.clearTimeout(bildirimZamanlayici);
      for (const u of dinleyiciler) u();
    };
  });

  // --- Actions / Eylemler ---

  async function yenile() {
    if (yenileniyor) return;
    yenileniyor = true;
    try {
      const [liste, arac, surucu] = await Promise.all([
        cihazlariAl(),
        araclariDenetle(),
        kameraSurucuDenetle(),
      ]);
      listeGuncelle(liste);
      araclar = arac;
      kameraSurucuYolu = surucu;
      kameraSurucuDenetlendi = true;
    } catch (e) {
      bildir(hataMetni(e), "hata");
    } finally {
      yenileniyor = false;
    }
  }

  async function aracDenetle() {
    try {
      araclar = await araclariDenetle();
      if (araclar.adb.bulundu) {
        listeGuncelle(await cihazlariAl());
      }
    } catch (e) {
      bildir(hataMetni(e), "hata");
    }
  }

  async function surucuDenetle(): Promise<string | null> {
    const yol = await kameraSurucuDenetle();
    kameraSurucuYolu = yol;
    kameraSurucuDenetlendi = true;
    return yol;
  }

  function cihazSec(kimlik: string) {
    seciliKimlik = kimlik;
    // Tapping a row in the narrow layout opens its detail. / Dar düzende satıra dokunmak ayrıntıyı açar.
    darAyrintiAcik = true;
  }

  function cihazEkleAc(sekme: EkleSekmesi = "qr", tetik: HTMLElement | null = cihazEkleDugme) {
    if (cihazEkleAcik && cihazEkleSekme === sekme && cihazEkleTetik === tetik) {
      cihazEkleAcik = false;
      return;
    }
    tumKartlariKapat();
    qrDurum = null;
    cihazEkleSekme = sekme;
    cihazEkleTetik = tetik ?? cihazEkleDugme;
    cihazEkleAcik = true;
  }

  function eslestirmeAc(cihaz: Cihaz, tetik: HTMLElement | null) {
    if (eslestirmeKimlik === cihaz.kimlik) {
      eslestirmeKimlik = null;
      return;
    }
    tumKartlariKapat();
    eslestirmeKimlik = cihaz.kimlik;
    eslestirmeTetik = tetik;
  }

  function ayarlarToggle() {
    const sonraki = !ayarlarAcik;
    tumKartlariKapat();
    ayarlarAcik = sonraki;
  }

  async function ayarKaydet(yeni: Ayarlar) {
    const yolDegisti = yeni.adbYolu !== ayarlar.adbYolu || yeni.scrcpyYolu !== ayarlar.scrcpyYolu;
    ayarlar = yeni;
    try {
      await ayarlarKaydet(yeni);
      if (yolDegisti) {
        await aracDenetle();
      }
    } catch (e) {
      bildir(hataMetni(e), "hata");
    }
  }

  async function profilGuncelle(yeni: Profil) {
    if (!seciliKimlik) return;
    profil = yeni;
    try {
      await profilKaydet(seciliKimlik, yeni);
    } catch (e) {
      bildir(hataMetni(e), "hata");
    }
  }

  function yansitBaslat(kimlik: string) {
    const hedef = cihazlar.find((c) => c.kimlik === kimlik);
    if (hedef?.durum === "kamerada") return;
    tumKartlariKapat();
    seciliKimlik = kimlik;
    sonGorunenCihaz = hedef ?? sonGorunenCihaz;
    const kopya = { ...akisDurumlari };
    delete kopya[kimlik];
    akisDurumlari = kopya;
    gorunenYansitmaKimlik = kimlik;
  }

  function goruntuyuAc(kimlik: string) {
    if (disYansitmalar[kimlik]) {
      bildir(tr.bildirim.yansitmaAcik);
      return;
    }
    tumKartlariKapat();
    seciliKimlik = kimlik;
    sonGorunenCihaz = cihazlar.find((c) => c.kimlik === kimlik) ?? sonGorunenCihaz;
    gorunenYansitmaKimlik = kimlik;
  }

  async function disPencereAc(kimlik: string) {
    gorunenYansitmaKimlik = null;
    try {
      await yansit(kimlik);
      disYansitmalar = { ...disYansitmalar, [kimlik]: true };
    } catch (e) {
      bildir(hataMetni(e), "hata");
    }
  }

  async function yansitDurdur(kimlik: string) {
    if (gorunenYansitmaKimlik === kimlik) {
      gorunenYansitmaKimlik = null;
    }
    try {
      await yansitmayiDurdur(kimlik);
    } catch (e) {
      bildir(hataMetni(e), "hata");
    }
  }

  async function kamerayiDurdur(kimlik: string) {
    try {
      await kameraDurdur(kimlik);
    } catch (e) {
      bildir(hataMetni(e), "hata");
    }
  }

  async function cihazaBaglan(kimlik: string) {
    try {
      await baglan(kimlik);
      bildir(tr.bildirim.baglandi);
    } catch (e) {
      bildir(hataMetni(e), "hata");
    }
  }

  function cihazEklendi(kimlik: string, mesaj: string) {
    tumKartlariKapat();
    beklenenSecim = kimlik;
    if (cihazlar.some((c) => c.kimlik === kimlik)) {
      seciliKimlik = kimlik;
      beklenenSecim = null;
    }
    bildir(mesaj);
  }

  // --- Global keyboard shortcuts / Genel klavye kısayolları ---
  // Ctrl+N = Add device, ArrowUp/ArrowDown = navigate list, Enter = mirror selected ready phone in screen mode.
  // Ctrl+N = Cihaz ekle, ↑/↓ = listede gez, Enter = ekran kipindeki seçili hazır telefonu yansıt.
  function klavye(olay: KeyboardEvent) {
    // While the in-app mirror view is open, keyboard events belong exclusively to YansitmaGorunumu.
    // Uygulama içi yansıtma görünümü açıkken klavye olayları yalnızca YansitmaGorunumu'na aittir.
    if (gorunenYansitmaCihaz !== null) return;

    if ((olay.ctrlKey || olay.metaKey) && olay.key.toLowerCase() === "n") {
      olay.preventDefault();
      cihazEkleAc("qr", cihazEkleDugme);
      return;
    }

    if (herhangiKartAcik) return;

    // Escape goes back from the narrow detail to the list. / Escape dar düzende ayrıntıdan listeye döner.
    if (olay.key === "Escape" && darAyrintiGorunur) {
      olay.preventDefault();
      darAyrintiAcik = false;
      return;
    }

    const hedef = olay.target as HTMLElement | null;
    const girdiIci =
      hedef?.tagName === "INPUT" ||
      hedef?.tagName === "TEXTAREA" ||
      hedef?.tagName === "SELECT" ||
      hedef?.isContentEditable;
    if (girdiIci) return;

    if (olay.key === "ArrowDown" || olay.key === "ArrowUp") {
      if (cihazlar.length === 0) return;
      olay.preventDefault();
      const simdiki = cihazlar.findIndex((c) => c.kimlik === seciliKimlik);
      const adim = olay.key === "ArrowDown" ? 1 : -1;
      const sonraki = simdiki < 0 ? 0 : (simdiki + adim + cihazlar.length) % cihazlar.length;
      seciliKimlik = cihazlar[sonraki].kimlik;
      return;
    }

    if (olay.key === "Enter") {
      // Do not hijack Enter when focus is explicitly on a button (let the button run its own click).
      // Odak bir düğmenin üzerindeyken Enter'ı çalma (düğme kendi tıklamasını çalıştırsın).
      if (hedef?.tagName === "BUTTON") return;
      if (seciliCihaz?.durum === "hazir" && profil.mod === "ekran") {
        olay.preventDefault();
        yansitBaslat(seciliCihaz.kimlik);
      }
    }
  }
</script>

<svelte:window onkeydown={klavye} bind:innerWidth={pencereGenislik} />

<div class="kabuk">
  {#if gorunenYansitmaCihaz}
    <YansitmaGorunumu
      cihaz={gorunenYansitmaCihaz}
      {profil}
      profilHazir={profilKimlik === gorunenYansitmaCihaz.kimlik}
      akisDurumu={akisDurumlari[gorunenYansitmaCihaz.kimlik] ?? null}
      ondurdur={() => yansitDurdur(gorunenYansitmaCihaz.kimlik)}
      ongeriDon={() => (gorunenYansitmaKimlik = null)}
      onprofilDegis={profilGuncelle}
      onbildir={bildir}
      ondisPencereAc={() => disPencereAc(gorunenYansitmaCihaz.kimlik)}
    />
  {:else}
    <UstCubuk
      {araclar}
      cihazSayisi={bulunanSayisi}
      {yenileniyor}
      {ayarlarAcik}
      {dar}
      bind:cihazEkleEl={cihazEkleDugme}
      bind:ayarlarEl={ayarlarDugme}
      onyenile={yenile}
      oncihazEkle={() => cihazEkleAc("qr", cihazEkleDugme)}
      onayarlar={ayarlarToggle}
    />

    {#if aracEksik && araclar}
      <AracUyari {araclar} onayarlarAc={ayarlarToggle} ondenetle={aracDenetle} />
    {/if}

    {#if cihazlar.length === 0}
      <BosDurum
        oncihazEkle={(tetik) => cihazEkleAc("qr", tetik)}
        onipIleBaglan={(tetik) => cihazEkleAc("ip", tetik)}
      />
    {:else}
      <main class="govde" class:dar>
        {#if !darAyrintiGorunur}
        <CihazListesi
          {cihazlar}
          {seciliKimlik}
          onsec={cihazSec}
          onyansit={yansitBaslat}
          ongoruntuAc={goruntuyuAc}
          ondurdur={yansitDurdur}
          onkameraDurdur={kamerayiDurdur}
          oneslestir={eslestirmeAc}
          onbaglan={cihazaBaglan}
        />
        {/if}

        {#if seciliCihaz && (!dar || darAyrintiGorunur)}
          <CihazPaneli
            cihaz={seciliCihaz}
            bilgi={cihazBilgisi}
            {bilgiYukleniyor}
            {profil}
            kameraDurumu={kameraDurumlari[seciliCihaz.kimlik] ?? null}
            {kameraSurucuYolu}
            {kameraSurucuDenetlendi}
            onprofilDegis={profilGuncelle}
            onyansit={() => yansitBaslat(seciliCihaz.kimlik)}
            ongoruntuAc={() => goruntuyuAc(seciliCihaz.kimlik)}
            oneslestir={(tetik) => eslestirmeAc(seciliCihaz, tetik)}
            onbaglan={() => cihazaBaglan(seciliCihaz.kimlik)}
            onkameraSurucuDenetle={surucuDenetle}
            onbildir={bildir}
            {dar}
            ongeri={() => (darAyrintiAcik = false)}
          />
        {/if}
      </main>
    {/if}

    <CihazEkleKarti
      acik={cihazEkleAcik}
      tetik={cihazEkleTetik}
      sekme={cihazEkleSekme}
      {cihazlar}
      {qrDurum}
      kapat={() => (cihazEkleAcik = false)}
      onsekmeDegis={(s) => (cihazEkleSekme = s)}
      ontamam={cihazEklendi}
    />

    <EslestirmeKarti
      cihaz={eslestirmeCihaz}
      tetik={eslestirmeTetik}
      kapat={() => (eslestirmeKimlik = null)}
      ontamam={(kimlik) => cihazEklendi(kimlik, tr.bildirim.eslestirildi)}
    />

    <AyarlarKarti
      acik={ayarlarAcik}
      tetik={ayarlarDugme}
      {ayarlar}
      {araclar}
      {sistemKoyu}
      kapat={() => (ayarlarAcik = false)}
      onkaydet={ayarKaydet}
    />
  {/if}

  {#if bildirim}
    <Bildirim metin={bildirim.metin} tur={bildirim.tur} onkapat={bildirimKapat} />
  {/if}
</div>

<style>
  .kabuk {
    height: 100%;
    display: flex;
    flex-direction: column;
    background: var(--m3-surface);
    color: var(--m3-on-surface);
    position: relative;
  }

  .govde {
    flex: 1;
    min-height: 0;
    display: flex;
    gap: 16px;
    padding: 0 16px 16px 16px;
  }

  /* Narrow window: one column and tighter side padding; nothing may scroll sideways.
     Dar pencere: tek sütun ve daha dar yan dolgu; hiçbir şey yana kaymaz. */
  .govde.dar {
    gap: 0;
    padding: 0 8px 8px 8px;
    min-width: 0;
  }
</style>
