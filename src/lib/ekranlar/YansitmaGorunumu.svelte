<script module lang="ts">
  // Remember devices for which the Turkish keyboard layout card already auto-opened once in this run.
  // Bu çalışmada Türkçe klavye düzeni kartının kendiliğinden bir kez açıldığı cihazları hatırla.
  const otomatikKlavyeAcildi = new Set<string>();
</script>

<script lang="ts">
  // In-app screen mirroring view: renders the phone's H.264 stream on a WebCodecs <canvas>, forwards
  // mouse/touch/scroll/UHID keyboard input over the scrcpy control socket, and provides the floating
  // Material 3 vertical toolbar, fullscreen mode (H), portrait (G) and landscape (G2) layouts.
  //
  // Uygulama içi ekran yansıtma görünümü: telefonun H.264 akışını WebCodecs <canvas> üzerinde çizer,
  // fare/dokunma/kaydırma/UHID klavye girdilerini scrcpy kontrol soketinden iletir; yüzen Material 3
  // dikey araç şeridi, tam ekran (H), dikey (G) ve yatay (G2) yerleşimlerini sunar.
  import { onDestroy, onMount, untrack } from "svelte";
  import {
    akisBaslat,
    akisDurumuAl,
    akisKanaliAyir,
    akisTusGonder,
    Channel,
    dokunmaGonder,
    dokunuslariAyarla,
    ekranDondur,
    ekranGoruntusuAl,
    ekranGucuAyarla,
    geriVeyaEkranAc,
    hataMetni,
    kaydirmaGonder,
    kayitBaslat,
    kayitDurdur,
    klavyeAyariAc,
    klavyeRaporuGonder,
    panoOku,
    panoYapistir,
    tamEkranAyarla,
    type AkisDurumu,
    type Cihaz,
    type Profil,
  } from "../api";
  import { degistiriciBitiBul, HidKlavyeDurumu, hidKoduBul } from "../klavyeHid";
  import { tr } from "../metin/tr";
  import { VideoCozucu } from "../videoCozucu";
  import Ikon from "../ikonlar/Ikon.svelte";
  import Dugme from "../bilesenler/Dugme.svelte";
  import IkonDugmesi from "../bilesenler/IkonDugmesi.svelte";
  import Kart from "../bilesenler/Kart.svelte";
  import MetinAlani from "../bilesenler/MetinAlani.svelte";

  interface Props {
    cihaz: Cihaz;
    profil: Profil;
    profilHazir: boolean;
    akisDurumu: AkisDurumu | null;
    kayitBaslangici: number | null;
    ondurdur: () => void;
    ongeriDon: () => void;
    onprofilDegis: (yeni: Profil) => void;
    onbildir: (metin: string, tur?: "bilgi" | "hata") => void;
    ondosyaGonder: (yol: string) => Promise<boolean>;
    ondisPencereAc: () => void;
  }

  let {
    cihaz,
    profil,
    profilHazir,
    akisDurumu,
    kayitBaslangici,
    ondurdur,
    ongeriDon,
    onprofilDegis,
    onbildir,
    ondosyaGonder,
    ondisPencereAc,
  }: Props = $props();

  // DOM refs / DOM referansları
  let sahneEl = $state<HTMLDivElement | null>(null);
  let canvasEl = $state<HTMLCanvasElement | null>(null);
  let klavyeDugme = $state<HTMLButtonElement | null>(null);
  let dosyaDugme = $state<HTMLButtonElement | null>(null);
  let dahaFazlaDugme = $state<HTMLButtonElement | null>(null);
  let menuEl = $state<HTMLDivElement | null>(null);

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

  let ekranKapali = $state(false);
  let klavyeKartiAcik = $state(false);
  let klavyeAciliyor = $state(false);
  let dosyaKartiAcik = $state(false);
  let dosyaYolu = $state("");
  let dosyaGonderiliyor = $state(false);
  let menuAcik = $state(false);
  let menuUst = $state(0);
  let menuSol = $state(0);

  // Recording elapsed clock / Kayıt geçen süre sayacı
  let simdiMs = $state(Date.now());

  const kayitSuruyor = $derived(kayitBaslangici !== null);
  const herhangiAcikKutu = $derived(klavyeKartiAcik || dosyaKartiAcik || menuAcik);

  const kayitSureMetni = $derived.by(() => {
    if (kayitBaslangici === null) return "";
    const sn = Math.max(0, Math.floor((simdiMs - kayitBaslangici) / 1000));
    const dk = Math.floor(sn / 60);
    const kal = sn % 60;
    return `${String(dk).padStart(2, "0")}:${String(kal).padStart(2, "0")}`;
  });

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

  // Exact canvas & floating toolbar layout matching G-yansitma, G2-yatay and H-tam-ekran.
  // G-yansitma, G2-yatay ve H-tam-ekran tasarımlarıyla birebir eşleşen canvas ve araç şeridi yerleşimi.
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

    const kenar = 8;
    const aralik = 8;
    const seritG = 48; // 40px button + 4px padding each side / 40px düğme + iki yanda 4px dolgu
    const maksG = Math.max(120, sahneG - kenar * 2 - aralik - seritG);
    const maksY = Math.max(120, sahneY - kenar * 2);
    const olcek = Math.min(maksG / vw, maksY / vh);
    const canvasG = Math.max(1, Math.floor(vw * olcek));
    const canvasY = Math.max(1, Math.floor(vh * olcek));
    const canvasUst = Math.round((sahneY - canvasY) / 2);

    // Center the canvas in portrait (G-yansitma); shift left only when landscape needs room for the toolbar (G2-yatay).
    // Dikeyde görüntüyü ortala (G-yansitma); yalnızca yatayda şeride yer açmak gerektiğinde sola kaydır (G2-yatay).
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
        ekranKapali = ozet.ekranKapali;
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
    ekranKapali = untrack(() => profil.ekraniKapat);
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

  // Tick the recording timer every second only while recording is active (no idle timer).
  // Kayıt sürerken her saniye sayacı güncelle (boşta zamanlayıcı çalışmaz).
  $effect(() => {
    if (kayitBaslangici === null) return;
    simdiMs = Date.now();
    const id = window.setInterval(() => {
      simdiMs = Date.now();
    }, 1000);
    return () => window.clearInterval(id);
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
    if (seritUzerinde || herhangiAcikKutu) {
      seritSoluk = false;
      return;
    }
    solmaZamanlayici = window.setTimeout(() => {
      solmaZamanlayici = null;
      if (tamEkran && !seritUzerinde && !herhangiAcikKutu) {
        seritSoluk = true;
      }
    }, 2000);
  }

  $effect(() => {
    void tamEkran;
    void seritUzerinde;
    void herhangiAcikKutu;
    if (tamEkran) {
      if (seritUzerinde || herhangiAcikKutu) {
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

  // --- Overflow (⋮) menu positioning / Diğer işlemler (⋮) menü konumu ---

  function menuKonumla() {
    if (!dahaFazlaDugme) return;
    const kenar = 12;
    const r = dahaFazlaDugme.getBoundingClientRect();
    const w = menuEl?.offsetWidth ?? 232;
    const h = menuEl?.offsetHeight ?? 140;
    const vw = window.innerWidth;
    const vh = window.innerHeight;

    let sol = r.left - 12 - w;
    if (sol < kenar && r.right + 12 + w <= vw - kenar) {
      sol = r.right + 12;
    }
    menuSol = Math.round(Math.max(kenar, Math.min(sol, vw - w - kenar)));
    menuUst = Math.round(Math.max(kenar, Math.min(r.bottom - h, vh - h - kenar)));
  }

  $effect(() => {
    if (!menuAcik) return;
    menuKonumla();
    const raf = requestAnimationFrame(menuKonumla);
    const disari = (olay: PointerEvent) => {
      const hedef = olay.target as Node | null;
      if (!hedef) return;
      if (menuEl?.contains(hedef) || dahaFazlaDugme?.contains(hedef)) return;
      menuAcik = false;
    };
    const tus = (olay: KeyboardEvent) => {
      if (olay.key === "Escape") {
        olay.stopPropagation();
        menuAcik = false;
      }
    };
    window.addEventListener("pointerdown", disari, true);
    window.addEventListener("keydown", tus, true);
    window.addEventListener("resize", menuKonumla);
    return () => {
      cancelAnimationFrame(raf);
      window.removeEventListener("pointerdown", disari, true);
      window.removeEventListener("keydown", tus, true);
      window.removeEventListener("resize", menuKonumla);
    };
  });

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

    if (olay.key === "Escape" && tamEkran && !herhangiAcikKutu) {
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

    // Forward physical keys to the phone via UHID only when the video canvas has focus.
    // Fiziksel tuşları telefona UHID üzerinden yalnızca video canvas odaktayken ilet.
    if (herhangiAcikKutu || document.activeElement !== canvasEl) return;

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

  async function dondur() {
    try {
      await ekranDondur(cihaz.kimlik);
    } catch (e) {
      onbildir(hataMetni(e), "hata");
    }
  }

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

  async function kayitDegistir() {
    try {
      if (kayitSuruyor) {
        await kayitDurdur(cihaz.kimlik);
      } else {
        await kayitBaslat(cihaz.kimlik);
      }
    } catch (e) {
      onbildir(hataMetni(e), "hata");
    }
  }

  async function panoYapistirIslem() {
    let metin = "";
    try {
      metin = await navigator.clipboard.readText();
    } catch {
      // WebKitGTK may block navigator.clipboard.readText(); fall back to wl-paste / xclip in Rust.
      // WebKitGTK navigator.clipboard.readText()'i engelleyebilir; Rust'ta wl-paste / xclip yedeğine düş.
      try {
        metin = await panoOku();
      } catch {
        metin = "";
      }
    }
    if (!metin) {
      onbildir(tr.yansitma.pano.bos);
      return;
    }
    try {
      await panoYapistir(cihaz.kimlik, metin);
      onbildir(tr.yansitma.pano.yapistirildi);
    } catch (e) {
      onbildir(hataMetni(e), "hata");
    }
  }

  async function ekranGucuDegistir() {
    menuAcik = false;
    const sonrakiAcik = ekranKapali;
    try {
      await ekranGucuAyarla(cihaz.kimlik, sonrakiAcik);
      ekranKapali = !sonrakiAcik;
    } catch (e) {
      onbildir(hataMetni(e), "hata");
    }
  }

  async function dokunuslariDegistir() {
    menuAcik = false;
    const sonraki = !profil.dokunuslar;
    onprofilDegis({ ...profil, dokunuslar: sonraki });
    try {
      await dokunuslariAyarla(cihaz.kimlik, sonraki);
    } catch (e) {
      onbildir(hataMetni(e), "hata");
    }
  }

  async function dosyaFormGonder(olay: SubmitEvent) {
    olay.preventDefault();
    const temiz = dosyaYolu.trim();
    if (!temiz || dosyaGonderiliyor) return;
    dosyaGonderiliyor = true;
    const tamam = await ondosyaGonder(temiz);
    dosyaGonderiliyor = false;
    if (tamam) {
      dosyaYolu = "";
      dosyaKartiAcik = false;
    }
  }

  function kutulariKapat() {
    klavyeKartiAcik = false;
    dosyaKartiAcik = false;
    menuAcik = false;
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
        {#if kayitSuruyor}
          <div class="kayit-gosterge m3-label-m" role="status" aria-label={tr.yansitma.kayitSuruyor(kayitSureMetni)}>
            <span class="kayit-nokta" aria-hidden="true"></span>
            <span>{kayitSureMetni}</span>
          </div>
        {/if}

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
        <Dugme tur="metin" onclick={ondisPencereAc}>{tr.yansitma.scrcpyPenceresindeAc}</Dugme>
      </div>
    {/if}

    <!-- Decoder error fallback card / Çözücü hatası yedek kartı -->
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

    <!-- Floating vertical M3 toolbar / Yüzen dikey M3 araç şeridi -->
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
      <IkonDugmesi ikon="geri" etiket={tr.yansitma.araclar.geri} ipucuKonum="sag" onclick={geriBas} />
      <IkonDugmesi ikon="ana" etiket={tr.yansitma.araclar.ana} ipucuKonum="sag" onclick={() => tusBas(3)} />
      <IkonDugmesi ikon="son" etiket={tr.yansitma.araclar.son} ipucuKonum="sag" onclick={() => tusBas(187)} />

      <div class="ayrac" role="separator"></div>

      <!-- Group 2: Hardware keys / Grup 2: Donanım tuşları -->
      <IkonDugmesi ikon="sesArti" etiket={tr.yansitma.araclar.sesArti} ipucuKonum="sag" onclick={() => tusBas(24)} />
      <IkonDugmesi ikon="sesEksi" etiket={tr.yansitma.araclar.sesEksi} ipucuKonum="sag" onclick={() => tusBas(25)} />
      <IkonDugmesi ikon="guc" etiket={tr.yansitma.araclar.guc} ipucuKonum="sag" onclick={() => tusBas(26)} />

      <div class="ayrac" role="separator"></div>

      <!-- Group 3: Device tools / Grup 3: Cihaz araçları -->
      <IkonDugmesi ikon="dondur" etiket={tr.yansitma.araclar.dondur} ipucuKonum="sag" onclick={dondur} />
      <IkonDugmesi
        bind:el={klavyeDugme}
        ikon="klavye"
        etiket={tr.yansitma.araclar.klavyeDuzeni}
        ipucuKonum="sag"
        etkin={klavyeKartiAcik}
        onclick={() => {
          const sonraki = !klavyeKartiAcik;
          kutulariKapat();
          klavyeKartiAcik = sonraki;
        }}
      />
      <IkonDugmesi
        ikon="kamera"
        etiket={tr.yansitma.araclar.ekranGoruntusu}
        kisayol={tr.yansitma.araclar.ekranGoruntusuKisayol}
        ipucuKonum="sag"
        onclick={ekranGoruntusuAlIslem}
      />
      <IkonDugmesi
        ikon="kayit"
        etiket={kayitSuruyor ? tr.yansitma.araclar.kayitDurdur : tr.yansitma.araclar.kayitBaslat}
        ipucuKonum="sag"
        etkin={kayitSuruyor}
        onclick={kayitDegistir}
      />
      <IkonDugmesi
        bind:el={dosyaDugme}
        ikon="yukle"
        etiket={tr.yansitma.araclar.dosyaGonder}
        ipucuKonum="sag"
        etkin={dosyaKartiAcik}
        onclick={() => {
          const sonraki = !dosyaKartiAcik;
          kutulariKapat();
          dosyaKartiAcik = sonraki;
        }}
      />
      <IkonDugmesi ikon="pano" etiket={tr.yansitma.araclar.pano} ipucuKonum="sag" onclick={panoYapistirIslem} />

      <div class="ayrac" role="separator"></div>

      <!-- Group 4: View & More / Grup 4: Görünüm ve Diğer -->
      <IkonDugmesi
        ikon="tamEkran"
        etiket={tamEkran ? tr.yansitma.araclar.tamEkrandanCik : tr.yansitma.araclar.tamEkran}
        kisayol={tr.yansitma.araclar.tamEkranKisayol}
        ipucuKonum="sag"
        etkin={tamEkran}
        onclick={() => tamEkranDegistir()}
      />
      <IkonDugmesi
        bind:el={dahaFazlaDugme}
        ikon="dahaFazla"
        etiket={tr.yansitma.araclar.dahaFazla}
        ipucuKonum="sag"
        etkin={menuAcik}
        onclick={() => {
          const sonraki = !menuAcik;
          kutulariKapat();
          menuAcik = sonraki;
        }}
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

<!-- Anchored file-send card beside the upload toolbar icon -->
<!-- Dosya gönder araç düğmesinin yanında açılan kart -->
<Kart
  acik={dosyaKartiAcik}
  tetik={dosyaDugme}
  yerlesim="yan"
  genislik={372}
  etiket={tr.panel.dosyaGonderKart.baslik}
  kapat={() => (dosyaKartiAcik = false)}
>
  <div class="kart-ic">
    <div class="kart-ust">
      <h3 class="m3-title-m">{tr.panel.dosyaGonderKart.baslik}</h3>
      <IkonDugmesi ikon="kapat" etiket={tr.eylem.kapat} onclick={() => (dosyaKartiAcik = false)} />
    </div>
    <p class="kart-aciklama m3-body-m">{tr.panel.dosyaGonderKart.aciklama}</p>
    <form class="dosya-form" onsubmit={dosyaFormGonder}>
      <MetinAlani
        etiket={tr.panel.dosyaGonderKart.yolEtiket}
        yerTutucu={tr.panel.dosyaGonderKart.yolYerTutucu}
        kodTipi
        devreDisi={dosyaGonderiliyor}
        bind:deger={dosyaYolu}
      />
      <div class="kart-eylemler">
        <Dugme tur="metin" onclick={() => (dosyaKartiAcik = false)}>{tr.eylem.vazgec}</Dugme>
        <Dugme tur="dolu" tip="submit" ikon="yukle" devreDisi={!dosyaYolu.trim() || dosyaGonderiliyor}>
          {tr.eylem.gonder}
        </Dugme>
      </div>
    </form>
  </div>
</Kart>

<!-- Anchored M3 overflow menu beside the ⋮ toolbar button -->
<!-- ⋮ araç düğmesinin yanında açılan M3 menü -->
{#if menuAcik}
  <div
    bind:this={menuEl}
    class="menu"
    role="menu"
    aria-label={tr.yansitma.araclar.dahaFazla}
    style="top: {menuUst}px; left: {menuSol}px;"
  >
    <button type="button" role="menuitem" class="menu-oge m3-body-m" onclick={ekranGucuDegistir}>
      <Ikon ad="ekranKapat" boyut={18} />
      <span>{ekranKapali ? tr.yansitma.menu.ekraniAc : tr.yansitma.menu.ekraniKapat}</span>
    </button>

    <button
      type="button"
      role="menuitemcheckbox"
      aria-checked={profil.dokunuslar}
      class="menu-oge m3-body-m"
      onclick={dokunuslariDegistir}
    >
      <span class="menu-isaret" aria-hidden="true">
        {#if profil.dokunuslar}
          <Ikon ad="tamam" boyut={18} />
        {/if}
      </span>
      <span>{tr.yansitma.menu.dokunuslariGoster}</span>
    </button>

    <div class="menu-ayrac" role="separator"></div>

    <button
      type="button"
      role="menuitem"
      class="menu-oge m3-body-m"
      onclick={() => {
        menuAcik = false;
        ondisPencereAc();
      }}
    >
      <Ikon ad="oynat" boyut={18} />
      <span>{tr.yansitma.menu.scrcpyPenceresindeAc}</span>
    </button>
  </div>
{/if}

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
    height: 56px;
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 0 12px 0 8px;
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

  .kayit-gosterge {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 32px;
    padding: 0 12px;
    border-radius: var(--sekil-tam);
    background: var(--m3-error-container);
    color: var(--m3-on-error-container);
    font-variant-numeric: tabular-nums;
  }

  .kayit-nokta {
    width: 8px;
    height: 8px;
    border-radius: var(--sekil-tam);
    background: var(--m3-error);
    flex-shrink: 0;
  }

  .sahne {
    flex: 1;
    min-height: 0;
    position: relative;
    overflow: hidden;
    background: var(--m3-surface-container-lowest);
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
    padding: 4px;
    border-radius: 24px;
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

  .dosya-form {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .kart-eylemler {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 8px;
  }

  .menu {
    position: fixed;
    z-index: 70;
    min-width: 224px;
    padding: 4px 0;
    border-radius: var(--sekil-xs);
    background: var(--m3-surface-container-high);
    box-shadow: var(--kat-2);
    display: flex;
    flex-direction: column;
  }

  .menu-oge {
    position: relative;
    display: flex;
    align-items: center;
    gap: 12px;
    width: 100%;
    min-height: 44px;
    padding: 0 16px;
    color: var(--m3-on-surface);
    text-align: left;
    white-space: nowrap;
  }

  .menu-oge::before {
    content: "";
    position: absolute;
    inset: 0;
    pointer-events: none;
    background: transparent;
    transition: background-color var(--sure-kisa) var(--egri-standart);
  }

  .menu-oge:hover::before {
    background: color-mix(in srgb, currentColor 8%, transparent);
  }

  .menu-oge:focus-visible {
    outline-offset: -2px;
  }

  .menu-oge:focus-visible::before {
    background: color-mix(in srgb, currentColor 10%, transparent);
  }

  .menu-oge:active::before {
    background: color-mix(in srgb, currentColor 12%, transparent);
  }

  .menu-isaret {
    width: 18px;
    height: 18px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--m3-primary);
    flex-shrink: 0;
  }

  .menu-ayrac {
    height: 1px;
    margin: 4px 0;
    background: var(--m3-outline-variant);
  }
</style>
