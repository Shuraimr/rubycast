<script lang="ts">
  // Material 3 plain tooltip: inverse-surface container, Body S copy, optional dimmed shortcut.
  // Opens after 500ms next to its target element and clamps inside the viewport so it never overflows.
  // Material 3 sade ipucu: ters yüzey zemin, Body S metin, isteğe bağlı soluk kısayol.
  // 500ms bekleyip hedef öğenin yanında açılır ve pencere sınırlarından taşmaz.

  interface Props {
    hedef: HTMLElement | null;
    metin: string;
    kisayol?: string;
    konum?: "alt" | "ust" | "sag" | "sol";
  }

  let { hedef, metin, kisayol, konum = "alt" }: Props = $props();

  let gorunur = $state(false);
  let ipucuEl = $state<HTMLDivElement | null>(null);
  let ust = $state(0);
  let sol = $state(0);

  function konumHesapla() {
    if (!hedef) return;
    const kenar = 8;
    const aralik = 6;
    const r = hedef.getBoundingClientRect();
    const w = ipucuEl?.offsetWidth ?? 120;
    const h = ipucuEl?.offsetHeight ?? 24;
    const vw = window.innerWidth;
    const vh = window.innerHeight;

    let y = 0;
    let x = 0;

    if (konum === "sag") {
      x = r.right + aralik;
      if (x + w > vw - kenar && r.left - aralik - w >= kenar) {
        x = r.left - aralik - w;
      }
      y = r.top + (r.height - h) / 2;
    } else if (konum === "sol") {
      x = r.left - aralik - w;
      if (x < kenar && r.right + aralik + w <= vw - kenar) {
        x = r.right + aralik;
      }
      y = r.top + (r.height - h) / 2;
    } else if (konum === "ust") {
      x = r.left + (r.width - w) / 2;
      y = r.top - aralik - h;
      if (y < kenar && r.bottom + aralik + h <= vh - kenar) {
        y = r.bottom + aralik;
      }
    } else {
      x = r.left + (r.width - w) / 2;
      y = r.bottom + aralik;
      if (y + h > vh - kenar && r.top - aralik - h >= kenar) {
        y = r.top - aralik - h;
      }
    }

    sol = Math.round(Math.max(kenar, Math.min(x, vw - w - kenar)));
    ust = Math.round(Math.max(kenar, Math.min(y, vh - h - kenar)));
  }

  $effect(() => {
    const el = hedef;
    if (!el) {
      gorunur = false;
      return;
    }

    let zamanlayici: number | null = null;

    const temizle = () => {
      if (zamanlayici !== null) {
        window.clearTimeout(zamanlayici);
        zamanlayici = null;
      }
    };

    const planla = () => {
      temizle();
      // M3 plain tooltip waits 500ms before appearing so quick pointer pass-throughs stay quiet.
      // M3 sade ipucu 500ms bekler; hızlı fare geçişlerinde ekranı kalabalıklaştırmaz.
      zamanlayici = window.setTimeout(() => {
        zamanlayici = null;
        gorunur = true;
      }, 500);
    };

    const gizle = () => {
      temizle();
      gorunur = false;
    };

    const odak = () => {
      if (el.matches(":focus-visible")) {
        planla();
      }
    };

    const tus = (olay: KeyboardEvent) => {
      if (olay.key === "Escape") gizle();
    };

    el.addEventListener("pointerenter", planla);
    el.addEventListener("pointerleave", gizle);
    el.addEventListener("pointerdown", gizle);
    el.addEventListener("focus", odak);
    el.addEventListener("blur", gizle);
    el.addEventListener("keydown", tus);

    return () => {
      temizle();
      gorunur = false;
      el.removeEventListener("pointerenter", planla);
      el.removeEventListener("pointerleave", gizle);
      el.removeEventListener("pointerdown", gizle);
      el.removeEventListener("focus", odak);
      el.removeEventListener("blur", gizle);
      el.removeEventListener("keydown", tus);
    };
  });

  $effect(() => {
    if (!gorunur || !hedef) return;
    void konum;
    void metin;
    konumHesapla();
    const raf = requestAnimationFrame(konumHesapla);
    return () => cancelAnimationFrame(raf);
  });
</script>

{#if gorunur}
  <div
    bind:this={ipucuEl}
    class="ipucu m3-body-s"
    role="tooltip"
    style="top: {ust}px; left: {sol}px;"
  >
    <span>{metin}</span>
    {#if kisayol}
      <span class="kisayol">{kisayol}</span>
    {/if}
  </div>
{/if}

<style>
  .ipucu {
    position: fixed;
    z-index: 120;
    pointer-events: none;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 4px 8px;
    border-radius: var(--sekil-xs);
    background: var(--m3-inverse-surface);
    color: var(--m3-inverse-on-surface);
    white-space: nowrap;
    box-shadow: var(--kat-1);
  }

  .kisayol {
    opacity: 0.7;
  }
</style>
