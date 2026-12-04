<script lang="ts">
  // Root rubycast application shell: coordinates Tauri events, device selection, anchored popovers,
  // file drag-and-drop and keyboard navigation.
  // rubycast kök uygulama kabuğu: Tauri olaylarını, cihaz seçimini, düğmeye bağlı kartları,
  // dosya sürükle-bırakı ve klavye kısayollarını yönetir.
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
    dosyaBirakmaDinle,
    dosyaGonder,
    ekranGoruntusuAl,
    hataMetni,
    kayitDurumuDinle,
    profilAl,
    profilKaydet,
    qrDurumuDinle,
    tusGonder,
    yansit,
    yansitmaBittiDinle,
    yansitmaDurumuDinle,
    yansitmayiDurdur,
    type AkisDurumu,
    type AracDurumu,
    type Ayarlar,
    type Cihaz,
    type CihazBilgisi,
    type Profil,
    type QrDurumu,
    type YansitmaDurumu,
  } from "./lib/api";
  import { tr } from "./lib/metin/tr";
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
    otomatikBaglan: true,
    yenidenBaglan: true,
  };

  const VARSAYILAN_PROFIL: Profil = {
    maksBoyut: 1920,
    fps: 60,
    bitHizi: 8,
    kodek: "h264",
    ses: true,
    ekraniKapat: true,
    uyanikTut: true,
    dokunuslar: false,
    hepUstte: false,
    kayit: false,
    klavyeAyarlandi: false,
  };

  // Core data / Ana veriler
  let cihazlar = $state<Cihaz[]>([]);
  let seciliKimlik = $state<string | null>(null);
  let beklenenSecim = $state<string | null>(null);
  let ayarlar = $state<Ayarlar>({ ...VARSAYILAN_AYARLAR });
  let araclar = $state<AracDurumu | null>(null);
  let yenileniyor = $state(false);

  // Selected device inspector state / Seçili cihaz panel durumu
  let profil = $state<Profil>({ ...VARSAYILAN_PROFIL });
  let profilKimlik = $state<string | null>(null);
  let cihazBilgisi = $state<CihazBilgisi | null>(null);
  let bilgiYukleniyor = $state(false);

  // Live mirroring telemetry per device ID / Cihaz kimliği başına canlı yansıtma bilgisi
  let yansitmaDurumlari = $state<Record<string, YansitmaDurumu>>({});
  // In-app mirror view state: which phone is currently shown full-body, stream status, and recording start times.
  // Uygulama içi yansıtma durumu: şu an gövdede gösterilen telefon, akış durumu ve kayıt başlangıç zamanları.
  let gorunenYansitmaKimlik = $state<string | null>(null);
  let sonGorunenCihaz = $state<Cihaz | null>(null);
  let akisDurumlari = $state<Record<string, AkisDurumu>>({});
  let kayitBaslangiclari = $state<Record<string, number>>({});
  let disYansitmalar = $state<Record<string, boolean>>({});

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

  // Drag-over visual cue & toast / Sürükleme göstergesi ve bildirim
  let dosyaSurukleniyor = $state(false);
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

  // Keep `<html data-tema="...">` in sync with settings. / `<html data-tema="...">` niteliğini ayarlarla eşitle.
  $effect(() => {
    document.documentElement.dataset.tema = ayarlar.tema;
  });

  // Load the selected device's saved profile whenever selection changes.
  // Seçim değiştikçe seçili cihazın kayıtlı profilini yükle.
  $effect(() => {
    const kimlik = seciliKimlik;
    if (!kimlik) {
      profil = { ...VARSAYILAN_PROFIL };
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
          profil = { ...VARSAYILAN_PROFIL };
          profilKimlik = kimlik;
        }
      });
    return () => {
      iptal = true;
    };
  });

  // Fetch phone metadata (Android version, battery, screen size) when the selected phone is ready or mirroring.
  // Seçili telefon hazır ya da yansıtılıyorken telefon bilgisini (Android sürümü, pil, ekran boyutu) çek.
  $effect(() => {
    const kimlik = seciliCihaz?.kimlik;
    const durum = seciliCihaz?.durum;
    if (!kimlik || (durum !== "hazir" && durum !== "yansitiliyor")) {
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
      yansitmaDurumuDinle((durum) => {
        yansitmaDurumlari = { ...yansitmaDurumlari, [durum.kimlik]: durum };
      }),
    );

    ekle(
      yansitmaBittiDinle((sonuc) => {
        const kopya = { ...yansitmaDurumlari };
        delete kopya[sonuc.kimlik];
        yansitmaDurumlari = kopya;

        const disKopya = { ...disYansitmalar };
        delete disKopya[sonuc.kimlik];
        disYansitmalar = disKopya;

        if (sonuc.kayit) {
          bildir(tr.bildirim.kayitKaydedildi(sonuc.kayit));
        } else if (sonuc.kod !== null && sonuc.kod !== 0 && sonuc.hata) {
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
          const kayitKopya = { ...kayitBaslangiclari };
          delete kayitKopya[durum.kimlik];
          kayitBaslangiclari = kayitKopya;
          if (gorunenYansitmaKimlik === durum.kimlik) {
            gorunenYansitmaKimlik = null;
          }
          return;
        }
        akisDurumlari = { ...akisDurumlari, [durum.kimlik]: durum };
      }),
    );

    ekle(
      kayitDurumuDinle((durum) => {
        if (durum.etkin && durum.baslangicMs !== undefined) {
          kayitBaslangiclari = { ...kayitBaslangiclari, [durum.kimlik]: durum.baslangicMs };
          return;
        }
        const kopya = { ...kayitBaslangiclari };
        delete kopya[durum.kimlik];
        kayitBaslangiclari = kopya;
        if (durum.dosya) {
          bildir(tr.bildirim.kayitKaydedildi(durum.dosya));
        } else if (durum.hata) {
          bildir(durum.hata, "hata");
        }
      }),
    );

    ekle(
      dosyaBirakmaDinle(
        (yollar) => {
          dosyaSurukleniyor = false;
          if (yollar.length === 0) return;
          void birakilanDosyalariGonder(yollar);
        },
        (uzerinde) => {
          dosyaSurukleniyor = uzerinde;
        },
      ),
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
      const [liste, arac] = await Promise.all([cihazlariAl(), araclariDenetle()]);
      listeGuncelle(liste);
      araclar = arac;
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
    tumKartlariKapat();
    seciliKimlik = kimlik;
    sonGorunenCihaz = cihazlar.find((c) => c.kimlik === kimlik) ?? sonGorunenCihaz;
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

  async function cihazaBaglan(kimlik: string) {
    try {
      await baglan(kimlik);
      bildir(tr.bildirim.baglandi);
    } catch (e) {
      bildir(hataMetni(e), "hata");
    }
  }

  async function tusBas(kod: number) {
    if (!seciliKimlik) return;
    try {
      await tusGonder(seciliKimlik, kod);
    } catch (e) {
      bildir(hataMetni(e), "hata");
    }
  }

  async function ekranGoruntusu() {
    if (!seciliKimlik) return;
    try {
      const yol = await ekranGoruntusuAl(seciliKimlik);
      bildir(tr.bildirim.ekranGoruntusuAlindi(yol));
    } catch (e) {
      bildir(hataMetni(e), "hata");
    }
  }

  async function dosyaAktar(yol: string): Promise<boolean> {
    const hedefCihaz = gorunenYansitmaCihaz ?? seciliCihaz;
    if (!hedefCihaz || (hedefCihaz.durum !== "hazir" && hedefCihaz.durum !== "yansitiliyor")) {
      bildir(tr.bildirim.surukleBirakHazirDegil, "hata");
      return false;
    }
    try {
      await dosyaGonder(hedefCihaz.kimlik, yol);
      const dosyaAdi = yol.split(/[/\\]/).pop() || yol;
      bildir(tr.bildirim.dosyaGonderildi(dosyaAdi));
      return true;
    } catch (e) {
      bildir(hataMetni(e), "hata");
      return false;
    }
  }

  async function birakilanDosyalariGonder(yollar: string[]) {
    const hedefCihaz = gorunenYansitmaCihaz ?? seciliCihaz;
    if (!hedefCihaz || (hedefCihaz.durum !== "hazir" && hedefCihaz.durum !== "yansitiliyor")) {
      bildir(tr.bildirim.surukleBirakHazirDegil, "hata");
      return;
    }
    for (const yol of yollar) {
      await dosyaAktar(yol);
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
  // Ctrl+N = Add device, ArrowUp/ArrowDown = navigate list, Enter = mirror selected ready phone.
  // Ctrl+N = Cihaz ekle, ↑/↓ = listede gez, Enter = seçili hazır telefonu yansıt.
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
      if (seciliCihaz?.durum === "hazir") {
        olay.preventDefault();
        yansitBaslat(seciliCihaz.kimlik);
      }
    }
  }
</script>

<svelte:window onkeydown={klavye} />

<div class="kabuk" class:surukleniyor={dosyaSurukleniyor}>
  {#if gorunenYansitmaCihaz}
    <YansitmaGorunumu
      cihaz={gorunenYansitmaCihaz}
      {profil}
      profilHazir={profilKimlik === gorunenYansitmaCihaz.kimlik}
      akisDurumu={akisDurumlari[gorunenYansitmaCihaz.kimlik] ?? null}
      kayitBaslangici={kayitBaslangiclari[gorunenYansitmaCihaz.kimlik] ?? null}
      ondurdur={() => yansitDurdur(gorunenYansitmaCihaz.kimlik)}
      ongeriDon={() => (gorunenYansitmaKimlik = null)}
      onprofilDegis={profilGuncelle}
      onbildir={bildir}
      ondosyaGonder={dosyaAktar}
      ondisPencereAc={() => disPencereAc(gorunenYansitmaCihaz.kimlik)}
    />
  {:else}
    <UstCubuk
      {araclar}
      cihazSayisi={bulunanSayisi}
      {yenileniyor}
      {ayarlarAcik}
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
      <main class="govde">
        <CihazListesi
          {cihazlar}
          {seciliKimlik}
          onsec={(kimlik) => (seciliKimlik = kimlik)}
          onyansit={yansitBaslat}
          ongoruntuAc={goruntuyuAc}
          ondurdur={yansitDurdur}
          oneslestir={eslestirmeAc}
          onbaglan={cihazaBaglan}
        />

        {#if seciliCihaz}
          <CihazPaneli
            cihaz={seciliCihaz}
            bilgi={cihazBilgisi}
            {bilgiYukleniyor}
            {profil}
            yansitmaDurumu={yansitmaDurumlari[seciliCihaz.kimlik] ?? null}
            onprofilDegis={profilGuncelle}
            onyansit={() => yansitBaslat(seciliCihaz.kimlik)}
            ongoruntuAc={() => goruntuyuAc(seciliCihaz.kimlik)}
            ondurdur={() => yansitDurdur(seciliCihaz.kimlik)}
            oneslestir={(tetik) => eslestirmeAc(seciliCihaz, tetik)}
            onbaglan={() => cihazaBaglan(seciliCihaz.kimlik)}
            ontus={tusBas}
            onekranGoruntusu={ekranGoruntusu}
            ondosyaGonder={dosyaAktar}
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

  .kabuk.surukleniyor::after {
    content: "";
    position: fixed;
    inset: 8px;
    border-radius: var(--sekil-l);
    border: 2px dashed var(--m3-primary);
    pointer-events: none;
    z-index: 90;
  }

  .govde {
    flex: 1;
    min-height: 0;
    display: flex;
    gap: 16px;
    padding: 0 16px 16px 16px;
  }
</style>
