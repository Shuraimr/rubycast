<script module lang="ts">
  // Remember devices for which the Turkish keyboard layout card already auto-opened once in this run.
  // Bu çalışmada Türkçe klavye düzeni kartının kendiliğinden bir kez açıldığı cihazları hatırla.
  const otomatikKlavyeAcildi = new Set<string>();
</script>

<script lang="ts">
  // In-app screen mirroring view: renders the phone's H.264 stream on a WebCodecs <canvas>, forwards
  // mouse/touch/scroll/UHID keyboard input over the scrcpy control socket, and provides the floating
  // Material 3 vertical toolbar (9 buttons), fullscreen mode (H), portrait (G1) and landscape layouts.
  //
  // Uygulama içi ekran yansıtma görünümü: telefonun H.264 akışını WebCodecs <canvas> üzerinde çizer,
  // fare/dokunma/kaydırma/UHID klavye girdilerini scrcpy kontrol soketinden iletir; yüzen Material 3
  // dikey araç şeridi (9 düğme), tam ekran (H), dikey (G1) ve yatay yerleşimlerini sunar.
  import { onDestroy, onMount } from "svelte";
  import {
    akisBaslat,
    akisDurumuAl,
    akisKanaliAyir,
    akisTusGonder,
    Channel,
    dokunmaGonder,
    ekranGoruntusuAl,
    geriVeyaEkranAc,
    hataMetni,
    kaydirmaGonder,
    klavyeAyariAc,
    klavyeRaporuGonder,
    tamEkranAyarla,
    type AkisDurumu,
    type Cihaz,
    type Profil,
  } from "../api";
  import { degistiriciBitiBul, HidKlavyeDurumu, hidKoduBul } from "../klavyeHid";
  import { degistiriciKodlari, kisayolEylemiBul, tekrarlanabilirMi, type KisayolEylemi } from "../kisayollar";
  import { tr } from "../metin/tr";
  import { VideoCozucu } from "../videoCozucu";
  import Ikon from "../ikonlar/Ikon.svelte";
  import Dugme from "../bilesenler/Dugme.svelte";
  import IkonDugmesi from "../bilesenler/IkonDugmesi.svelte";
  import Kart from "../bilesenler/Kart.svelte";

  interface Props {
    cihaz: Cihaz;
    profil: Profil;
    profilHazir: boolean;
    akisDurumu: AkisDurumu | null;
    ondurdur: () => void;
    ongeriDon: () => void;
    onprofilDegis: (yeni: Profil) => void;
    onbildir: (metin: string, tur?: "bilgi" | "hata") => void;
    ondisPencereAc: () => void;
  }

  let {
    cihaz,
    profil,
    profilHazir,
    akisDurumu,
    ondurdur,
    ongeriDon,
    onprofilDegis,
    onbildir,
    ondisPencereAc,
  }: Props = $props();

  // DOM refs / DOM referansları
  let sahneEl = $state<HTMLDivElement | null>(null);
  let canvasEl = $state<HTMLCanvasElement | null>(null);
  let klavyeDugme = $state<HTMLButtonElement | null>(null);

  // Stage & video geometry / Sahne ve video ölçüleri
  let sahneG = $state(960);
  let sahneY = $state(720);
  let ekranG = $state(0);
  let ekranY = $state(0);
  let canliFps = $state(0);
  let ilkKareGeldi = $state(false);
  let cozucuHatasi = $state(false);

  // View & toolbar state / Görünüm ve araç şeridi durumu
  let tamEkran = $state(false);
  let tamEkranIpucu = $state(false);
  let seritSoluk = $state(false);
  let seritUzerinde = $state(false);

  let klavyeKartiAcik = $state(false);
  let klavyeAciliyor = $state(false);

  // Top bar subtitle: "USB · 2400×1080 · 60 fps" (omits unknown metrics).
  // Üst çubuk alt satırı: "USB · 2400×1080 · 60 fps" (henüz bilinmeyen ölçüleri yazmaz).
  const ustBilgi = $derived.by(() => {
    const parcalar: string[] = [cihaz.baglanti === "usb" ? tr.baglanti.usb : tr.baglanti.wifi];
    if (ekranG > 0 && ekranY > 0) {
      parcalar.push(`${ekranG}×${ekranY}`);
    }
    if (canliFps > 0) {
      parcalar.push(tr.panel.canliFps(canliFps));
    }
    return parcalar.join(" · ");
  });

  // Exact canvas & floating toolbar layout matching G1-yansitma, landscape and fullscreen.
  // G1-yansitma, yatay ve tam ekran tasarımlarıyla birebir eşleşen canvas ve araç şeridi yerleşimi.
  const yerlesim = $derived.by(() => {
    const vw = ekranG > 0 ? ekranG : 1080;
    const vh = ekranY > 0 ? ekranY : 2400;

    if (tamEkran) {
      const olcek = Math.min(sahneG / vw, sahneY / vh);
      const canvasG = Math.max(1, Math.floor(vw * olcek));
      const canvasY = Math.max(1, Math.floor(vh * olcek));
      return {
        canvasG,
        canvasY,
        canvasSol: Math.round((sahneG - canvasG) / 2),
        canvasUst: Math.round((sahneY - canvasY) / 2),
        seritSol: 0,
      };
    }

    // Tight layout: video 4px from the top bar / window bottom, toolbar glued 8px to the video's right edge.
    // Sıkı yerleşim: video üst çubuğa / pencere altına 4px, araç şeridi videonun sağ kenarına 8px yapışık.
    const kenar = 4;
    const aralik = 8;
    const seritG = 44; // 36px button + 4px padding each side / 36px düğme + iki yanda 4px dolgu
    const maksG = Math.max(120, sahneG - kenar * 2 - aralik - seritG);
    const maksY = Math.max(120, sahneY - kenar * 2);
    const olcek = Math.min(maksG / vw, maksY / vh);
    const canvasG = Math.max(1, Math.floor(vw * olcek));
    const canvasY = Math.max(1, Math.floor(vh * olcek));
    const canvasUst = Math.round((sahneY - canvasY) / 2);

    // Center the canvas in portrait (G1); shift left only when landscape needs room for the toolbar.
    // Dikeyde görüntüyü ortala (G1); yalnızca yatayda şeride yer açmak gerektiğinde sola kaydır.
    const ortaSol = Math.round((sahneG - canvasG) / 2);
    const canvasSol =
      ortaSol + canvasG + aralik + seritG <= sahneG - kenar
        ? ortaSol
        : Math.max(kenar, Math.round((sahneG - (canvasG + aralik + seritG)) / 2));

    return {
      canvasG,
      canvasY,
      canvasSol,
      canvasUst,
      seritSol: canvasSol + canvasG + aralik,
    };
  });

  // Non-reactive runtime helpers / Tepkisel olmayan çalışma zamanı yardımcıları
  let cozucu: VideoCozucu | null = null;
  const hid = new HidKlavyeDurumu();
  let solBasili = false;
  let aktifPointerId: number | null = null;
  let bekleyenHareket: { x: number; y: number } | null = null;
  let hareketRaf: number | null = null;
  let ipucuZamanlayici: number | null = null;
  let solmaZamanlayici: number | null = null;

  function akisiKur(kimlik: string) {
    if (!canvasEl) return;
    cozucu?.kapat();
    cozucuHatasi = false;
    ilkKareGeldi = false;
    canliFps = 0;

    cozucu = new VideoCozucu(canvasEl, {
      onBoyut: (g, y) => {
        ekranG = g;
        ekranY = y;
      },
      onFps: (fps) => {
        canliFps = fps;
      },
      onIlkKare: () => {
        ilkKareGeldi = true;
      },
      onHata: () => {
        cozucuHatasi = true;
      },
    });

    const kanal = new Channel<ArrayBuffer>((tampon) => {
      cozucu?.paketIsle(tampon);
    });

    void akisBaslat(kimlik, kanal)
      .then(() => akisDurumuAl(kimlik))
      .then((ozet) => {
        if (ozet.genislik && ozet.yukseklik) {
          ekranG = ozet.genislik;
          ekranY = ozet.yukseklik;
        }
      })
      .catch((e) => {
        onbildir(hataMetni(e), "hata");
      });
  }

  function yenidenBaslat() {
    akisiKur(cihaz.kimlik);
  }

  // Start or re-attach stream whenever the viewed device changes.
  // Görüntülenen cihaz değiştikçe akışı başlat veya yeniden bağla.
  $effect(() => {
    const kimlik = cihaz.kimlik;
    if (!canvasEl) return;
    akisiKur(kimlik);
    return () => {
      klavyeyiSifirla(kimlik);
      cozucu?.kapat();
      cozucu = null;
      void akisKanaliAyir(kimlik);
    };
  });

  // Auto-open the Turkish keyboard layout card once on the first mirror if not yet confirmed.
  // `klavyeAyarlandi` false ise ilk yansıtmada klavye düzeni kartını kendiliğinden bir kez aç.
  $effect(() => {
    if (
      profilHazir &&
      !profil.klavyeAyarlandi &&
      !otomatikKlavyeAcildi.has(cihaz.kimlik) &&
      (ilkKareGeldi || akisDurumu?.asama === "bagli")
    ) {
      otomatikKlavyeAcildi.add(cihaz.kimlik);
      klavyeKartiAcik = true;
    }
  });

  // Observe stage dimensions so canvas + toolbar stay aligned on every window resize.
  // Her pencere boyutlanmasında canvas ve araç şeridinin hizalı kalması için sahneyi izle.
  onMount(() => {
    if (!sahneEl) return;
    const guncelle = () => {
      if (!sahneEl) return;
      sahneG = sahneEl.clientWidth;
      sahneY = sahneEl.clientHeight;
    };
    guncelle();
    const gozlemci = new ResizeObserver(guncelle);
    gozlemci.observe(sahneEl);
    return () => gozlemci.disconnect();
  });

  onDestroy(() => {
    if (hareketRaf !== null) cancelAnimationFrame(hareketRaf);
    if (ipucuZamanlayici !== null) window.clearTimeout(ipucuZamanlayici);
    if (solmaZamanlayici !== null) window.clearTimeout(solmaZamanlayici);
    if (tamEkran) {
      void tamEkranAyarla(false);
    }
  });

  // --- Fullscreen mode & toolbar auto-fade (H-tam-ekran) / Tam ekran ve şerit solması ---

  function solmayiPlanla() {
    if (solmaZamanlayici !== null) {
      window.clearTimeout(solmaZamanlayici);
      solmaZamanlayici = null;
    }
    if (!tamEkran) {
      seritSoluk = false;
      return;
    }
    if (seritUzerinde || klavyeKartiAcik) {
      seritSoluk = false;
      return;
    }
    solmaZamanlayici = window.setTimeout(() => {
      solmaZamanlayici = null;
      if (tamEkran && !seritUzerinde && !klavyeKartiAcik) {
        seritSoluk = true;
      }
    }, 2000);
  }

  $effect(() => {
    void tamEkran;
    void seritUzerinde;
    void klavyeKartiAcik;
    if (tamEkran) {
      if (seritUzerinde || klavyeKartiAcik) {
        seritSoluk = false;
      }
      solmayiPlanla();
    } else {
      seritSoluk = false;
      if (solmaZamanlayici !== null) {
        window.clearTimeout(solmaZamanlayici);
        solmaZamanlayici = null;
      }
    }
  });

  async function tamEkranDegistir(hedef = !tamEkran) {
    try {
      await tamEkranAyarla(hedef);
      tamEkran = hedef;
      if (ipucuZamanlayici !== null) {
        window.clearTimeout(ipucuZamanlayici);
        ipucuZamanlayici = null;
      }
      if (hedef) {
        seritSoluk = false;
        tamEkranIpucu = true;
        ipucuZamanlayici = window.setTimeout(() => {
          tamEkranIpucu = false;
          ipucuZamanlayici = null;
        }, 3000);
        solmayiPlanla();
      } else {
        tamEkranIpucu = false;
        seritSoluk = false;
      }
    } catch (e) {
      onbildir(hataMetni(e), "hata");
    }
  }

  function sahneFareHareket(olay: PointerEvent) {
    if (!tamEkran) return;
    // Show the floating toolbar when pointer approaches the right edge; otherwise fade after 2 s idle.
    // Tam ekranda fare sağ kenara gelince araç şeridini göster; 2 sn hareketsiz kalınca soldur.
    if (olay.clientX >= window.innerWidth - 84) {
      seritSoluk = false;
    }
    solmayiPlanla();
  }

  // --- Pointer, wheel & UHID keyboard input / İşaretçi, tekerlek ve UHID klavye girdisi ---

  function telefonKoordinati(olay: { clientX: number; clientY: number }): { x: number; y: number } | null {
    if (!canvasEl || ekranG <= 0 || ekranY <= 0) return null;
    const r = canvasEl.getBoundingClientRect();
    if (r.width <= 0 || r.height <= 0) return null;
    const nx = Math.max(0, Math.min(1, (olay.clientX - r.left) / r.width));
    const ny = Math.max(0, Math.min(1, (olay.clientY - r.top) / r.height));
    return {
      x: Math.round(nx * ekranG),
      y: Math.round(ny * ekranY),
    };
  }

  function pointerDown(olay: PointerEvent) {
    canvasEl?.focus({ preventScroll: true });

    // Right click = Back (or wake screen), Middle click = Home (matching scrcpy desktop defaults).
    // Sağ tık = Geri (ya da ekranı aç), orta tık = Ana ekran (scrcpy masaüstü davranışıyla aynı).
    if (olay.button === 2) {
      olay.preventDefault();
      void geriVeyaEkranAc(cihaz.kimlik, 0).catch(() => {});
      return;
    }
    if (olay.button === 1) {
      olay.preventDefault();
      void akisTusGonder(cihaz.kimlik, 0, 3).catch(() => {});
      return;
    }
    if (olay.button !== 0) return;

    const p = telefonKoordinati(olay);
    if (!p) return;
    solBasili = true;
    aktifPointerId = olay.pointerId;
    try {
      canvasEl?.setPointerCapture(olay.pointerId);
    } catch {
      // ignore if capture unavailable / yakalama desteklenmiyorsa yok say
    }
    void dokunmaGonder(cihaz.kimlik, 0, p.x, p.y, 0xffff, 1, 1).catch(() => {});
  }

  function pointerMove(olay: PointerEvent) {
    if (!solBasili || (aktifPointerId !== null && olay.pointerId !== aktifPointerId)) return;
    const p = telefonKoordinati(olay);
    if (!p) return;
    // Coalesce high-frequency pointer moves to once per animation frame so IPC stays smooth.
    // Yüksek frekanslı fare hareketlerini kare başına bir kez birleştir ki IPC akıcı kalsın.
    bekleyenHareket = p;
    if (hareketRaf === null) {
      hareketRaf = requestAnimationFrame(() => {
        hareketRaf = null;
        if (!solBasili || !bekleyenHareket) return;
        const son = bekleyenHareket;
        bekleyenHareket = null;
        void dokunmaGonder(cihaz.kimlik, 2, son.x, son.y, 0xffff, 0, 1).catch(() => {});
      });
    }
  }

  function pointerUp(olay: PointerEvent) {
    if (olay.button === 2) {
      olay.preventDefault();
      void geriVeyaEkranAc(cihaz.kimlik, 1).catch(() => {});
      return;
    }
    if (olay.button === 1) {
      olay.preventDefault();
      void akisTusGonder(cihaz.kimlik, 1, 3).catch(() => {});
      return;
    }
    if (!solBasili || (aktifPointerId !== null && olay.pointerId !== aktifPointerId)) return;

    solBasili = false;
    aktifPointerId = null;
    bekleyenHareket = null;
    if (hareketRaf !== null) {
      cancelAnimationFrame(hareketRaf);
      hareketRaf = null;
    }
    try {
      if (canvasEl?.hasPointerCapture(olay.pointerId)) {
        canvasEl.releasePointerCapture(olay.pointerId);
      }
    } catch {
      // ignore / yok say
    }
    const p = telefonKoordinati(olay);
    if (!p) return;
    void dokunmaGonder(cihaz.kimlik, 1, p.x, p.y, 0, 1, 0).catch(() => {});
  }

  function tekerlek(olay: WheelEvent) {
    olay.preventDefault();
    const p = telefonKoordinati(olay);
    if (!p) return;
    // Convert DOM wheel delta to scrcpy wheel notches (1.0 = one notch; Android positive VSCROLL = up).
    // DOM tekerlek değerini scrcpy adımlarına çevir (1.0 = bir adım; Android'de pozitif VSCROLL = yukarı).
    const bolen =
      olay.deltaMode === WheelEvent.DOM_DELTA_PIXEL
        ? 100
        : olay.deltaMode === WheelEvent.DOM_DELTA_LINE
          ? 3
          : 0.25;
    const hscroll = -olay.deltaX / bolen;
    const vscroll = -olay.deltaY / bolen;
    if (hscroll === 0 && vscroll === 0) return;
    void kaydirmaGonder(cihaz.kimlik, p.x, p.y, hscroll, vscroll, solBasili ? 1 : 0).catch(() => {});
  }

  function klavyeyiSifirla(kimlik = cihaz.kimlik) {
    const bos = hid.sifirla();
    if (bos) {
      void klavyeRaporuGonder(kimlik, bos).catch(() => {});
    }
  }

  function pencereTusuAsagi(olay: KeyboardEvent) {
    // App shortcuts win over phone keyboard forwarding. / Uygulama kısayolları önce yakalanır.
    if (olay.key === "F11") {
      olay.preventDefault();
      olay.stopPropagation();
      void tamEkranDegistir();
      return;
    }

    if (olay.key === "Escape" && tamEkran && !klavyeKartiAcik) {
      olay.preventDefault();
      olay.stopPropagation();
      void tamEkranDegistir(false);
      return;
    }

    const hedef = olay.target as HTMLElement | null;
    const girdiIci =
      hedef?.tagName === "INPUT" ||
      hedef?.tagName === "TEXTAREA" ||
      hedef?.tagName === "SELECT" ||
      hedef?.isContentEditable;

    if ((olay.ctrlKey || olay.metaKey) && !olay.altKey && olay.key.toLowerCase() === "s" && !girdiIci) {
      olay.preventDefault();
      olay.stopPropagation();
      void ekranGoruntusuAlIslem();
      return;
    }

    // Modifier + key shortcuts (Alt or Super + B/H/S/arrows/P) become phone actions and never reach the phone as keys.
    // The chosen modifier key itself is also kept off the phone while shortcuts are on (AltGr is not affected).
    // Değiştirici + tuş kısayolları (Alt ya da Super + B/H/S/oklar/P) telefon eylemine dönüşür, telefona tuş olarak
    // gitmez. Kısayollar açıkken seçili değiştirici tuşun kendisi de telefona gönderilmez (AltGr etkilenmez).
    if (profil.klavyeKisayollari && !klavyeKartiAcik && !girdiIci) {
      const eylem = kisayolEylemiBul(
        {
          code: olay.code,
          altKey: olay.altKey,
          metaKey: olay.metaKey,
          ctrlKey: olay.ctrlKey,
          shiftKey: olay.shiftKey,
          altGr: olay.getModifierState("AltGraph"),
        },
        profil.kisayolTusu,
      );
      if (eylem) {
        olay.preventDefault();
        olay.stopPropagation();
        if (!olay.repeat || tekrarlanabilirMi(eylem)) {
          void kisayolCalistir(eylem);
        }
        return;
      }
      if (degistiriciKodlari(profil.kisayolTusu).includes(olay.code)) {
        olay.preventDefault();
        return;
      }
    }

    // Forward physical keys to the phone via UHID only when the video canvas has focus.
    // Fiziksel tuşları telefona UHID üzerinden yalnızca video canvas odaktayken ilet.
    if (klavyeKartiAcik || document.activeElement !== canvasEl) return;

    const bilinen = degistiriciBitiBul(olay.code) !== 0 || hidKoduBul(olay.code) !== undefined;
    if (!bilinen) return;

    olay.preventDefault();
    olay.stopPropagation();
    const rapor = hid.bas(olay.code);
    if (rapor) {
      void klavyeRaporuGonder(cihaz.kimlik, rapor).catch(() => {});
    }
  }

  function pencereTusuYukari(olay: KeyboardEvent) {
    const rapor = hid.birak(olay.code);
    if (rapor) {
      olay.preventDefault();
      olay.stopPropagation();
      void klavyeRaporuGonder(cihaz.kimlik, rapor).catch(() => {});
    }
  }

  // --- Toolbar actions / Araç şeridi eylemleri ---

  async function geriBas() {
    try {
      await geriVeyaEkranAc(cihaz.kimlik, 0);
      await geriVeyaEkranAc(cihaz.kimlik, 1);
    } catch (e) {
      onbildir(hataMetni(e), "hata");
    }
  }

  async function tusBas(kod: number) {
    try {
      await akisTusGonder(cihaz.kimlik, 0, kod);
      await akisTusGonder(cihaz.kimlik, 1, kod);
    } catch (e) {
      onbildir(hataMetni(e), "hata");
    }
  }

  // Android key codes: HOME 3, VOLUME_UP 24, VOLUME_DOWN 25, POWER 26, APP_SWITCH 187.
  // Android tuş kodları: HOME 3, VOLUME_UP 24, VOLUME_DOWN 25, POWER 26, APP_SWITCH 187.
  function kisayolCalistir(eylem: KisayolEylemi) {
    switch (eylem) {
      case "geri":
        return geriBas();
      case "ana":
        return tusBas(3);
      case "son":
        return tusBas(187);
      case "sesArti":
        return tusBas(24);
      case "sesEksi":
        return tusBas(25);
      case "guc":
        return tusBas(26);
    }
  }

  function kisayollariDegistir() {
    // Release any held keys so the phone never sees a stuck modifier after the switch.
    // Anahtardan sonra telefon takılı değiştirici görmesin diye basılı tuşları bırak.
    klavyeyiSifirla();
    onprofilDegis({ ...profil, klavyeKisayollari: !profil.klavyeKisayollari });
  }

  const kisayolIpucu = $derived(
    tr.yansitma.araclar.kisayollarIpucu(profil.kisayolTusu === "alt" ? "Alt" : "Super"),
  );

  async function klavyeAyariniAc() {
    if (klavyeAciliyor) return;
    klavyeAciliyor = true;
    try {
      await klavyeAyariAc(cihaz.kimlik);
    } catch (e) {
      onbildir(hataMetni(e), "hata");
    } finally {
      klavyeAciliyor = false;
    }
  }

  async function ekranGoruntusuAlIslem() {
    try {
      const yol = await ekranGoruntusuAl(cihaz.kimlik);
      onbildir(tr.bildirim.ekranGoruntusuAlindi(yol));
    } catch (e) {
      onbildir(hataMetni(e), "hata");
    }
  }
</script>

<svelte:window
  onkeydown={pencereTusuAsagi}
  onkeyup={pencereTusuYukari}
  onblur={() => klavyeyiSifirla()}
/>

<div class="yansitma-kok" class:tam-ekran={tamEkran}>
  {#if !tamEkran}
    <header class="ust-cubuk">
      <div class="ust-sol">
        <IkonDugmesi
          ikon="solOk"
          etiket={tr.yansitma.listeyeDon}
          ipucuKonum="alt"
          onclick={ongeriDon}
        />
        <div class="baslik-meta">
          <h1 class="cihaz-ad m3-title-m">{cihaz.ad}</h1>
          <div class="cihaz-alt m3-body-s">{ustBilgi}</div>
        </div>
      </div>

      <div class="ust-sag">
        <Dugme tur="ton" ikon="kapat" onclick={ondurdur}>
          {tr.eylem.durdur}
        </Dugme>
      </div>
    </header>
  {/if}

  <div
    bind:this={sahneEl}
    class="sahne"
    class:tam-ekran={tamEkran}
    role="presentation"
    onpointermove={sahneFareHareket}
  >
    <!-- Video canvas / Video tuvali -->
    <canvas
      bind:this={canvasEl}
      class="tuval"
      class:tam-ekran={tamEkran}
      tabindex="0"
      aria-label={tr.yansitma.canvasEtiketi(cihaz.ad)}
      style="width: {yerlesim.canvasG}px; height: {yerlesim.canvasY}px; left: {yerlesim.canvasSol}px; top: {yerlesim.canvasUst}px;"
      onpointerdown={pointerDown}
      onpointermove={pointerMove}
      onpointerup={pointerUp}
      onpointercancel={pointerUp}
      onwheel={tekerlek}
      oncontextmenu={(e) => e.preventDefault()}
      onblur={() => klavyeyiSifirla()}
    ></canvas>

    <!-- Connecting placeholder until the first frame draws / İlk kare çizilene dek bağlanıyor göstergesi -->
    {#if !ilkKareGeldi && !cozucuHatasi && akisDurumu?.asama !== "koptu" && akisDurumu?.asama !== "yenidenBaglaniyor"}
      <div class="bekleme-kaplama" aria-live="polite">
        <svg class="m3-donen-yay yay" width="28" height="28" viewBox="0 0 24 24" fill="none" aria-hidden="true">
          <path d="M21 12a9 9 0 1 1-9-9" stroke="currentColor" stroke-width="2" stroke-linecap="round" />
        </svg>
        <span class="m3-body-m">
          {akisDurumu?.asama === "bagli" ? tr.yansitma.goruntuBekleniyor : tr.yansitma.baglaniyor}
        </span>
      </div>
    {/if}

    <!-- Reconnecting / Disconnected M3 banner above the video / Görüntü üstünde M3 bağlantı kopma şeridi -->
    {#if akisDurumu?.asama === "yenidenBaglaniyor"}
      <div class="durum-seridi" role="status" aria-live="polite">
        <svg class="m3-donen-yay yay-kucuk" width="16" height="16" viewBox="0 0 16 16" fill="none" aria-hidden="true">
          <path d="M14 8a6 6 0 1 1-6-6" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" />
        </svg>
        <span class="m3-body-m">
          {tr.yansitma.baglantiKoptuYeniden(akisDurumu.deneme ?? 1, akisDurumu.maksDeneme ?? 3)}
        </span>
      </div>
    {:else if akisDurumu?.asama === "koptu"}
      <div class="durum-seridi hata" role="alert">
        <span class="uyari-ikon" aria-hidden="true">
          <Ikon ad="uyari" boyut={18} />
        </span>
        <span class="m3-body-m">{tr.yansitma.baglantiKoptu}</span>
        <Dugme tur="dolu" onclick={yenidenBaslat}>{tr.yansitma.yenidenDene}</Dugme>
      </div>
    {/if}

    <!-- Decoder error fallback card (only place external scrcpy window is offered) -->
    <!-- Çözücü hatası yedek kartı (dış scrcpy penceresinin sunulduğu tek yer) -->
    {#if cozucuHatasi}
      <div class="hata-kart-kap" role="alert">
        <div class="hata-kart">
          <div class="hata-baslik-satir">
            <span class="uyari-ikon" aria-hidden="true">
              <Ikon ad="uyari" boyut={22} />
            </span>
            <h2 class="m3-title-m">{tr.yansitma.cozucuHatasiBaslik}</h2>
          </div>
          <p class="m3-body-m hata-aciklama">{tr.yansitma.cozucuHatasiAciklama}</p>
          <div class="hata-eylemler">
            <Dugme tur="dolu" ikon="oynat" onclick={ondisPencereAc}>
              {tr.yansitma.scrcpyPenceresindeAc}
            </Dugme>
          </div>
        </div>
      </div>
    {/if}

    <!-- Fullscreen 3-second entry hint pill (H-tam-ekran) / Tam ekran 3 sn giriş ipucu -->
    {#if tamEkran && tamEkranIpucu}
      <div class="tam-ekran-ipucu m3-body-s" role="status">
        {tr.yansitma.tamEkranIpucu}
      </div>
    {/if}

    <!-- Invisible right-edge hover trigger to wake the faded toolbar in fullscreen -->
    <!-- Tam ekranda solmuş araç şeridini uyandıran görünmez sağ kenar tetik şeridi -->
    {#if tamEkran}
      <div
        class="sag-kenar-tetik"
        aria-hidden="true"
        onpointerenter={() => {
          seritSoluk = false;
          solmayiPlanla();
        }}
      ></div>
    {/if}

    <!-- Floating vertical M3 toolbar (9 buttons) / Yüzen dikey M3 araç şeridi (9 düğme) -->
    <nav
      class="arac-seridi"
      class:tam-ekran={tamEkran}
      class:soluk={tamEkran && seritSoluk}
      aria-label={tr.yansitma.aracSeridiEtiketi}
      style={tamEkran ? "" : `left: ${yerlesim.seritSol}px;`}
      onpointerenter={() => {
        seritUzerinde = true;
        seritSoluk = false;
      }}
      onpointerleave={() => {
        seritUzerinde = false;
        solmayiPlanla();
      }}
    >
      <!-- Group 1: Navigation / Grup 1: Gezinme -->
      <IkonDugmesi kucuk ikon="geri" etiket={tr.yansitma.araclar.geri} ipucuKonum="sag" onclick={geriBas} />
      <IkonDugmesi kucuk ikon="ana" etiket={tr.yansitma.araclar.ana} ipucuKonum="sag" onclick={() => tusBas(3)} />
      <IkonDugmesi kucuk ikon="son" etiket={tr.yansitma.araclar.son} ipucuKonum="sag" onclick={() => tusBas(187)} />

      <div class="ayrac" role="separator"></div>

      <!-- Group 2: Hardware keys / Grup 2: Donanım tuşları -->
      <IkonDugmesi kucuk ikon="sesArti" etiket={tr.yansitma.araclar.sesArti} ipucuKonum="sag" onclick={() => tusBas(24)} />
      <IkonDugmesi kucuk ikon="sesEksi" etiket={tr.yansitma.araclar.sesEksi} ipucuKonum="sag" onclick={() => tusBas(25)} />
      <IkonDugmesi kucuk ikon="guc" etiket={tr.yansitma.araclar.guc} ipucuKonum="sag" onclick={() => tusBas(26)} />

      <div class="ayrac" role="separator"></div>

      <!-- Group 3: Keyboard & Screenshot / Grup 3: Klavye ve Ekran görüntüsü -->
      <IkonDugmesi
        kucuk
        bind:el={klavyeDugme}
        ikon="klavye"
        etiket={tr.yansitma.araclar.klavyeDuzeni}
        ipucuKonum="sag"
        etkin={klavyeKartiAcik}
        onclick={() => (klavyeKartiAcik = !klavyeKartiAcik)}
      />
      <IkonDugmesi
        kucuk
        ikon="kamera"
        etiket={tr.yansitma.araclar.ekranGoruntusu}
        kisayol={tr.yansitma.araclar.ekranGoruntusuKisayol}
        ipucuKonum="sag"
        onclick={ekranGoruntusuAlIslem}
      />

      <div class="ayrac" role="separator"></div>

      <!-- Group 4: Shortcut switch (on = selected tonal style) / Grup 4: Kısayol anahtarı (açık = seçili ton stili) -->
      <IkonDugmesi
        kucuk
        ikon="kisayol"
        tur="ton"
        etiket={kisayolIpucu}
        ipucuKonum="sag"
        etkin={profil.klavyeKisayollari}
        onclick={kisayollariDegistir}
      />

      <div class="ayrac" role="separator"></div>

      <!-- Group 5: Fullscreen / Grup 5: Tam ekran -->
      <IkonDugmesi
        kucuk
        ikon="tamEkran"
        etiket={tamEkran ? tr.yansitma.araclar.tamEkrandanCik : tr.yansitma.araclar.tamEkran}
        kisayol={tr.yansitma.araclar.tamEkranKisayol}
        ipucuKonum="sag"
        etkin={tamEkran}
        onclick={() => tamEkranDegistir()}
      />
    </nav>
  </div>
</div>

<!-- Anchored Turkish keyboard layout card beside the keyboard toolbar icon -->
<!-- Klavye araç düğmesinin yanında açılan Türkçe klavye düzeni kartı -->
<Kart
  acik={klavyeKartiAcik}
  tetik={klavyeDugme}
  yerlesim="yan"
  genislik={356}
  etiket={tr.panel.klavye.baslik}
  kapat={() => (klavyeKartiAcik = false)}
>
  <div class="kart-ic">
    <div class="kart-ust">
      <div class="kart-baslik-ikonlu">
        <span class="vurgu-ikon" aria-hidden="true">
          <Ikon ad="klavye" boyut={20} />
        </span>
        <h3 class="m3-title-m">{tr.panel.klavye.baslik}</h3>
      </div>
      <IkonDugmesi ikon="kapat" etiket={tr.eylem.kapat} onclick={() => (klavyeKartiAcik = false)} />
    </div>
    <p class="kart-aciklama m3-body-m">{tr.panel.klavye.aciklama}</p>
    <div class="kart-eylemler">
      <Dugme tur="ton" devreDisi={klavyeAciliyor} onclick={klavyeAyariniAc}>
        {tr.panel.klavye.ayariAc}
      </Dugme>
      <Dugme
        tur="metin"
        onclick={() => {
          if (!profil.klavyeAyarlandi) {
            onprofilDegis({ ...profil, klavyeAyarlandi: true });
          }
          klavyeKartiAcik = false;
        }}
      >
        {tr.panel.klavye.ayarladim}
      </Dugme>
    </div>
  </div>
</Kart>

<style>
  .yansitma-kok {
    flex: 1;
    min-height: 0;
    height: 100%;
    display: flex;
    flex-direction: column;
    background: var(--m3-surface);
    color: var(--m3-on-surface);
  }

  .yansitma-kok.tam-ekran {
    background: #000000;
  }

  .ust-cubuk {
    height: 48px;
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 0 8px;
    background: var(--m3-surface);
  }

  .ust-sol {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }

  .baslik-meta {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .cihaz-ad {
    margin: 0;
    color: var(--m3-on-surface);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .cihaz-alt {
    color: var(--m3-on-surface-variant);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    font-variant-numeric: tabular-nums;
  }

  .ust-sag {
    display: flex;
    align-items: center;
    gap: 12px;
    flex-shrink: 0;
  }

  .sahne {
    flex: 1;
    min-height: 0;
    position: relative;
    overflow: hidden;
    /* Same surface as the top bar: no card or frame around the video. / Üst çubukla aynı yüzey: videonun çevresinde kart/çerçeve yok. */
    background: var(--m3-surface);
  }

  .sahne.tam-ekran {
    background: #000000;
  }

  .tuval {
    position: absolute;
    display: block;
    border-radius: var(--sekil-m);
    background: #000000;
    touch-action: none;
    outline: none;
    cursor: default;
  }

  .tuval.tam-ekran {
    border-radius: 0;
  }

  .bekleme-kaplama {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 12px;
    color: var(--m3-on-surface-variant);
    pointer-events: none;
    z-index: 5;
  }

  .yay {
    color: var(--m3-primary);
  }

  .yay-kucuk {
    color: var(--m3-primary);
    flex-shrink: 0;
  }

  .durum-seridi {
    position: absolute;
    top: 16px;
    left: 50%;
    transform: translateX(-50%);
    z-index: 30;
    display: inline-flex;
    align-items: center;
    gap: 10px;
    max-width: calc(100% - 32px);
    padding: 8px 14px;
    border-radius: var(--sekil-m);
    background: var(--m3-surface-container-high);
    color: var(--m3-on-surface);
    box-shadow: var(--kat-2);
  }

  .durum-seridi.hata {
    padding: 8px 10px 8px 14px;
  }

  .uyari-ikon {
    display: inline-flex;
    color: var(--m3-error);
    flex-shrink: 0;
  }

  .hata-kart-kap {
    position: absolute;
    inset: 0;
    z-index: 35;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 24px;
    background: color-mix(in srgb, var(--m3-surface-container-lowest) 78%, transparent);
  }

  .hata-kart {
    width: min(400px, 100%);
    padding: 20px;
    border-radius: var(--sekil-l);
    background: var(--m3-surface-container-high);
    color: var(--m3-on-surface);
    box-shadow: var(--kat-2);
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .hata-baslik-satir {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .hata-baslik-satir h2 {
    margin: 0;
  }

  .hata-aciklama {
    margin: 0;
    color: var(--m3-on-surface-variant);
  }

  .hata-eylemler {
    display: flex;
    justify-content: flex-end;
    padding-top: 4px;
  }

  .tam-ekran-ipucu {
    position: fixed;
    top: 12px;
    left: 12px;
    z-index: 40;
    pointer-events: none;
    padding: 6px 12px;
    border-radius: var(--sekil-xs);
    background: var(--m3-inverse-surface);
    color: var(--m3-inverse-on-surface);
    box-shadow: var(--kat-1);
  }

  .sag-kenar-tetik {
    position: fixed;
    top: 0;
    right: 0;
    bottom: 0;
    width: 24px;
    z-index: 25;
  }

  .arac-seridi {
    position: absolute;
    top: 50%;
    transform: translateY(-50%);
    z-index: 28;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    padding: 4px;
    border-radius: 22px;
    background: var(--m3-surface-container-high);
    box-shadow: var(--kat-2);
    max-height: calc(100% - 16px);
    overflow-y: auto;
    scrollbar-width: none;
    transition: opacity var(--sure-orta) var(--egri-standart);
  }

  .arac-seridi::-webkit-scrollbar {
    display: none;
  }

  .arac-seridi.tam-ekran {
    position: fixed;
    right: 12px;
  }

  .arac-seridi.soluk {
    opacity: 0;
    pointer-events: none;
  }

  .ayrac {
    width: 24px;
    height: 1px;
    margin: 4px 0;
    background: var(--m3-outline-variant);
    flex-shrink: 0;
  }

  .kart-ic {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .kart-ust {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .kart-ust h3 {
    margin: 0;
    color: var(--m3-on-surface);
  }

  .kart-baslik-ikonlu {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }

  .vurgu-ikon {
    display: inline-flex;
    color: var(--m3-primary);
    flex-shrink: 0;
  }

  .kart-aciklama {
    margin: 0;
    color: var(--m3-on-surface-variant);
  }

  .kart-eylemler {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 8px;
  }
</style>
