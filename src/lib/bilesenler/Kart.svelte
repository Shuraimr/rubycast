<script lang="ts">
  // Anchored Material 3 popover card: surface-container-high, 16px corner radius, 16px padding, --kat-2 shadow.
  // Opens beneath/beside its trigger button (never a centered modal dialog) and closes on Escape or outside click.
  // Düğmesine bağlı Material 3 kartı: surface-container-high, 16px köşe, 16px dolgu, --kat-2 gölge.
  // Tetikleyen düğmenin altında/yanında açılır (ekran ortasında diyalog değil); Esc veya dış tıklamayla kapanır.
  import type { Snippet } from "svelte";

  interface Props {
    acik: boolean;
    tetik: HTMLElement | null;
    genislik?: number;
    hiza?: "sag" | "sol";
    yerlesim?: "dikey" | "yan";
    etiket: string;
    kapat: () => void;
    children: Snippet;
  }

  let {
    acik,
    tetik,
    genislik = 408,
    hiza = "sag",
    yerlesim = "dikey",
    etiket,
    kapat,
    children,
  }: Props = $props();

  let kartEl = $state<HTMLDivElement | null>(null);
  let ust = $state(64);
  let sol = $state(16);

  function konumHesapla() {
    const bosluk = 16;
    const vw = window.innerWidth;
    const vh = window.innerHeight;
    const w = Math.min(genislik, vw - bosluk * 2);
    const h = kartEl?.offsetHeight ?? 320;

    if (!tetik) {
      ust = Math.max(bosluk, 64);
      sol = Math.max(bosluk, vw - w - bosluk);
      return;
    }

    const r = tetik.getBoundingClientRect();
    let hedefSol: number;
    let hedefUst: number;

    if (yerlesim === "yan") {
      // Side placement for vertical toolbars: prefer opening to the left of the toolbar button (or right if no room).
      // Dikey araç şeritleri için yan yerleşim: düğmenin solunda açmayı tercih et (yer yoksa sağında).
      hedefSol = r.left - 12 - w;
      if (hedefSol < bosluk && r.right + 12 + w <= vw - bosluk) {
        hedefSol = r.right + 12;
      }
      hedefSol = Math.max(bosluk, Math.min(hedefSol, vw - w - bosluk));
      hedefUst = Math.max(bosluk, Math.min(r.top + r.height / 2 - h / 2, vh - h - bosluk));
    } else {
      hedefSol = hiza === "sag" ? r.right - w : r.left;
      hedefSol = Math.max(bosluk, Math.min(hedefSol, vw - w - bosluk));

      // Prefer opening below the trigger; flip above only if there is clearly no room below.
      // Düğmenin altında açmayı tercih et; yalnızca altta yer kalmazsa üste çevir.
      hedefUst = r.bottom + 8;
      if (hedefUst + h > vh - bosluk && r.top - 8 - h >= bosluk) {
        hedefUst = r.top - 8 - h;
      } else {
        hedefUst = Math.max(bosluk, Math.min(hedefUst, vh - h - bosluk));
      }
    }

    sol = Math.round(hedefSol);
    ust = Math.round(hedefUst);
  }

  $effect(() => {
    if (!acik) return;
    // Re-measure after render so actual card height is known for viewport clamping.
    // Gerçek kart yüksekliğini bilmek için çizim sonrası yeniden ölç.
    konumHesapla();
    const raf = requestAnimationFrame(konumHesapla);

    const disari = (olay: PointerEvent) => {
      const hedef = olay.target as Node | null;
      if (!hedef) return;
      if (kartEl?.contains(hedef)) return;
      if (tetik?.contains(hedef)) return;
      kapat();
    };
    const tus = (olay: KeyboardEvent) => {
      if (olay.key === "Escape") {
        olay.preventDefault();
        kapat();
      }
    };
    const yenidenBoyut = () => konumHesapla();

    window.addEventListener("pointerdown", disari, true);
    window.addEventListener("keydown", tus);
    window.addEventListener("resize", yenidenBoyut);

    return () => {
      cancelAnimationFrame(raf);
      window.removeEventListener("pointerdown", disari, true);
      window.removeEventListener("keydown", tus);
      window.removeEventListener("resize", yenidenBoyut);
    };
  });
</script>

{#if acik}
  <div
    bind:this={kartEl}
    class="kart"
    role="dialog"
    aria-label={etiket}
    style="top: {ust}px; left: {sol}px; width: min({genislik}px, calc(100vw - 32px));"
  >
    {@render children()}
  </div>
{/if}

<style>
  .kart {
    position: fixed;
    z-index: 60;
    max-height: calc(100vh - 32px);
    overflow-y: auto;
    padding: 16px;
    border-radius: var(--sekil-l);
    background: var(--m3-surface-container-high);
    color: var(--m3-on-surface);
    box-shadow: var(--kat-2);
  }
</style>
