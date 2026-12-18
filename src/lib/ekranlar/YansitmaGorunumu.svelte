<script module lang="ts">
  // Remember devices for which the Turkish keyboard layout card already auto-opened once in this run.
  // Bu çalışmada Türkçe klavye düzeni kartının kendiliğinden bir kez açıldığı cihazları hatırla.
  const otomatikKlavyeAcildi = new Set<string>();
</script>

<script lang="ts">
  // In-app screen mirroring view (Figma G2): renders the phone's H.264 stream on a WebCodecs <canvas>, forwards
  // mouse/touch/scroll/UHID keyboard input over the scrcpy control socket, and provides the vertical toolbar that
  // also carries "back to devices" and "Stop" (there is no top app bar). The window itself wraps around the phone:
  // once the picture size is known it is resized to the picture's aspect ratio (see `pencere.ts`) and restored on exit.
  //
  // Uygulama içi ekran yansıtma görünümü (Figma G2): telefonun H.264 akışını WebCodecs <canvas> üzerinde çizer,
  // fare/dokunma/kaydırma/UHID klavye girdilerini scrcpy kontrol soketinden iletir; "cihazlara dön" ve "Durdur"u da
  // taşıyan dikey araç şeridini sunar (üst uygulama çubuğu yok). Pencerenin kendisi telefona sarılır: görüntü boyutu
  // bilinince pencere görüntünün en-boy oranına göre boyutlanır (bkz. `pencere.ts`) ve çıkışta geri yüklenir.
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
  import {
    KENAR,
    SERIT_GENISLIGI,
    YAN_PAYI,
    pencereyiGeriYukle,
    pencereyiTelefonaSar,
    type PencereHatirasi,
  } from "../pencere";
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

  // Link info for the "back to devices" tooltip: "USB · 2400×1080 · 60 fps" (omits unknown metrics).
  // "Cihazlara dön" ipucundaki bağlantı bilgisi: "USB · 2400×1080 · 60 fps" (henüz bilinmeyen ölçüleri yazmaz).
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

  // Canvas & toolbar layout (G2): picture 4px from the window edges, toolbar 4px to the picture's right, full height.
  // When the window already hugs the phone the picture fills it exactly; if the user drags the window to another shape
  // the picture keeps its aspect ratio and the picture+toolbar group is centered.
  // Tuval ve araç şeridi yerleşimi (G2): görüntü pencere kenarlarına 4px, şerit görüntünün sağında 4px, tam yükseklik.
  // Pencere zaten telefona sarılıysa görüntü onu tam doldurur; kullanıcı pencereyi başka bir biçime sürüklerse görüntü
  // en-boy oranını korur ve görüntü+şerit grubu ortalanır.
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

    const maksG = Math.max(120, sahneG - YAN_PAYI);
    const maksY = Math.max(120, sahneY - KENAR * 2);
    const olcek = Math.min(maksG / vw, maksY / vh);
    const canvasG = Math.max(1, Math.floor(vw * olcek));
    const canvasY = Math.max(1, Math.floor(vh * olcek));
    const grupG = canvasG + KENAR + SERIT_GENISLIGI;
    const canvasSol = Math.max(KENAR, Math.round((sahneG - grupG) / 2));

    return {
      canvasG,
      canvasY,
      canvasSol,
      canvasUst: Math.round((sahneY - canvasY) / 2),
      seritSol: canvasSol + canvasG + KENAR,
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

  // Wrap the window around the phone. Runs when the picture size first arrives and again when its aspect ratio really
  // changes (rotation); never in fullscreen (the size must not change there). Calls are chained so a rotation during a
  // resize cannot overlap it, and the same chain restores the old size on exit after any pending resize has finished.
  // Pencereyi telefona sar. Görüntü boyutu ilk geldiğinde ve en-boy oranı gerçekten değiştiğinde (döndürme) çalışır;
  // tam ekranda asla (orada boyut değişmemeli). Çağrılar zincirlenir, böylece boyutlanırken gelen döndürme üst üste
  // binmez ve çıkışta eski boyut, bekleyen boyutlama bittikten sonra aynı zincirle geri yüklenir.
  let pencereHatirasi: PencereHatirasi | null = null;
  let sonSarilanEnBoy = 0;
  let pencereZinciri: Promise<void> = Promise.resolve();

  // The whole wrap is optional (`profil.pencereyiSigdir`). Turning it off mid-session puts the remembered size back;
  // turning it on again wraps at once (`sonSarilanEnBoy` is reset so the aspect-ratio guard does not skip it).
  // We wait for `profilHazir` so a saved `false` is never overridden by the default `true` while the profile loads.
  // Sarma işinin tamamı isteğe bağlıdır (`profil.pencereyiSigdir`). Oturum sürerken kapatılırsa hatırlanan boyut geri
  // konur; yeniden açılırsa hemen sarar (`sonSarilanEnBoy` sıfırlanır, en-boy oranı bekçisi atlamasın diye).
  // Profil yüklenirken kayıtlı `false` değerini varsayılan `true` ezmesin diye `profilHazir` beklenir.
  $effect(() => {
    const g = ekranG;
    const y = ekranY;
    if (!profilHazir || tamEkran) return;
    if (!profil.pencereyiSigdir) {
      sonSarilanEnBoy = 0;
      if (pencereHatirasi) {
        const eski = pencereHatirasi;
        pencereHatirasi = null;
        pencereZinciri = pencereZinciri.then(() => pencereyiGeriYukle(eski)).catch(() => {});
      }
      return;
    }
    if (g <= 0 || y <= 0) return;
    const enBoy = g / y;
    if (sonSarilanEnBoy > 0 && Math.abs(enBoy - sonSarilanEnBoy) < sonSarilanEnBoy * 0.01) return;
    sonSarilanEnBoy = enBoy;
    pencereZinciri = pencereZinciri
      .then(() => pencereyiTelefonaSar(g, y, pencereHatirasi))
      .then((hatira) => {
        pencereHatirasi = hatira;
      })
      .catch(() => {
        // Some window managers refuse programmatic resizes (tiling); the layout still works at any size.
        // Bazı pencere yöneticileri (döşemeli) kodla boyutlandırmayı reddeder; yerleşim her boyutta yine çalışır.
      });
  });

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
    // Leave fullscreen first, then put the old window size back (both after any resize still in flight).
    // Önce tam ekrandan çık, sonra eski pencere boyutunu geri koy (ikisi de süren boyutlamadan sonra).
    const tamEkrandaydi = tamEkran;
    pencereZinciri = pencereZinciri
      .then(async () => {
        if (tamEkrandaydi) await tamEkranAyarla(false);
        if (pencereHatirasi) await pencereyiGeriYukle(pencereHatirasi);
      })
      .catch(() => {});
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

    if (!profil.klavyeKisayollari && !kapaliKisayolUyarildi && !klavyeKartiAcik && !girdiIci && document.activeElement === canvasEl) {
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
      // Only the four letter shortcuts (B/H/S/P) trigger the hint, not volume arrows. / Yalnızca dört harf kısayolu uyarır.
      if (eylem === "geri" || eylem === "ana" || eylem === "son" || eylem === "guc") {
        kapaliKisayolUyarildi = true;
        onbildir(tr.yansitma.araclar.kisayollarKapaliUyari);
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
    const yeni = !profil.klavyeKisayollari;
    onprofilDegis({ ...profil, klavyeKisayollari: yeni });
    // Say the new state out loud: a silently-off switch looked like "shortcuts do not work".
    // Yeni durumu söyle: sessizce kapalı kalan anahtar "kısayollar çalışmıyor" gibi görünüyordu.
    onbildir(yeni ? tr.yansitma.araclar.kisayollarAcildi(kisayolMetni) : tr.yansitma.araclar.kisayollarKapandi);
  }

  const kisayolMetni = $derived(profil.kisayolTusu === "alt" ? "Alt" : "Super");
  // Tooltip also tells the current state, so a disabled switch is visible without clicking it.
  // İpucu güncel durumu da söyler; kapalı anahtar tıklamadan anlaşılır.
  const kisayolIpucu = $derived(
    profil.klavyeKisayollari
      ? tr.yansitma.araclar.kisayollarIpucu(kisayolMetni)
      : tr.yansitma.araclar.kisayollarKapaliIpucu,
  );

  // Once per mirror session: the user pressed a shortcut combo while shortcuts are off, so point at the switch.
  // Oturum başına bir kez: kullanıcı kısayollar kapalıyken kısayol tuşlarına bastı; anahtarı göster.
  let kapaliKisayolUyarildi = false;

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

    <!-- Vertical M3 toolbar, full window height (G2): back to devices, system keys, volume/power, tools, fullscreen, Stop -->
    <!-- Dikey M3 araç şeridi, tam pencere yüksekliği (G2): cihazlara dön, sistem tuşları, ses/güç, araçlar, tam ekran, Durdur -->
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
      <!-- Back to devices; its tooltip carries the device name and link info (no top bar any more) -->
      <!-- Cihazlara dön; ipucu cihaz adını ve bağlantı bilgisini taşır (artık üst çubuk yok) -->
      <IkonDugmesi
        kucuk
        ikon="solOk"
        etiket={tr.yansitma.listeyeDonBilgili(cihaz.ad, ustBilgi)}
        ipucuKonum="sag"
        onclick={ongeriDon}
      />

      <div class="ayrac" role="separator"></div>

      <!-- Navigation / Gezinme -->
      <IkonDugmesi kucuk ikon="geri" etiket={tr.yansitma.araclar.geri} ipucuKonum="sag" onclick={geriBas} />
      <IkonDugmesi kucuk ikon="ana" etiket={tr.yansitma.araclar.ana} ipucuKonum="sag" onclick={() => tusBas(3)} />
      <IkonDugmesi kucuk ikon="son" etiket={tr.yansitma.araclar.son} ipucuKonum="sag" onclick={() => tusBas(187)} />

      <div class="ayrac" role="separator"></div>

      <!-- Hardware keys / Donanım tuşları -->
      <IkonDugmesi kucuk ikon="sesArti" etiket={tr.yansitma.araclar.sesArti} ipucuKonum="sag" onclick={() => tusBas(24)} />
      <IkonDugmesi kucuk ikon="sesEksi" etiket={tr.yansitma.araclar.sesEksi} ipucuKonum="sag" onclick={() => tusBas(25)} />
      <IkonDugmesi kucuk ikon="guc" etiket={tr.yansitma.araclar.guc} ipucuKonum="sag" onclick={() => tusBas(26)} />

      <div class="ayrac" role="separator"></div>

      <!-- Keyboard, screenshot, shortcut switch (on = tonal style) / Klavye, ekran görüntüsü, kısayol anahtarı (açık = ton stili) -->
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
      <IkonDugmesi
        kucuk
        ikon="kisayol"
        tur={profil.klavyeKisayollari ? "ton" : "standart"}
        etiket={kisayolIpucu}
        ipucuKonum="sag"
        etkin={profil.klavyeKisayollari}
        onclick={kisayollariDegistir}
      />

      <!-- Flexible gap pushes the last two buttons to the bottom / Esnek boşluk son iki düğmeyi alta iter -->
      <div class="esnek"></div>

      <IkonDugmesi
        kucuk
        ikon="tamEkran"
        etiket={tamEkran ? tr.yansitma.araclar.tamEkrandanCik : tr.yansitma.araclar.tamEkran}
        kisayol={tr.yansitma.araclar.tamEkranKisayol}
        ipucuKonum="sag"
        etkin={tamEkran}
        onclick={() => tamEkranDegistir()}
      />
      <IkonDugmesi kucuk ikon="durdur" tur="kritik" etiket={tr.eylem.durdur} ipucuKonum="sag" onclick={ondurdur} />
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
    background: var(--video-zemin);
  }

  .sahne {
    flex: 1;
    min-height: 0;
    position: relative;
    overflow: hidden;
    /* Plain window surface: no card or frame around the video. / Düz pencere yüzeyi: videonun çevresinde kart/çerçeve yok. */
    background: var(--m3-surface);
  }

  .sahne.tam-ekran {
    background: var(--video-zemin);
  }

  .tuval {
    position: absolute;
    display: block;
    border-radius: var(--sekil-m);
    background: var(--video-zemin);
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
    top: 4px;
    bottom: 4px;
    width: 44px;
    z-index: 28;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    padding: 4px;
    border-radius: 10px;
    background: var(--m3-surface-container-high);
    box-shadow: var(--kat-2);
    overflow-y: auto;
    scrollbar-width: none;
    transition: opacity var(--sure-orta) var(--egri-standart);
  }

  .arac-seridi::-webkit-scrollbar {
    display: none;
  }

  /* Fullscreen: the toolbar floats at the right edge, vertically centered, as tall as its buttons.
   * Tam ekran: şerit sağ kenarda yüzer, dikeyde ortalanır, düğmeleri kadar yüksektir. */
  .arac-seridi.tam-ekran {
    position: fixed;
    right: 12px;
    top: 50%;
    bottom: auto;
    transform: translateY(-50%);
    max-height: calc(100% - 16px);
  }

  .arac-seridi.soluk {
    opacity: 0;
    pointer-events: none;
  }

  /* 5px separator slot holding a 24x1 line. / İçinde 24x1 çizgi olan 5px'lik ayırıcı alanı. */
  .ayrac {
    width: 100%;
    height: 5px;
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .ayrac::before {
    content: "";
    width: 24px;
    height: 1px;
    background: var(--m3-outline-variant);
  }

  .esnek {
    flex: 1 1 0;
    min-height: 0;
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
