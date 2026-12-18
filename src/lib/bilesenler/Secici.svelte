<script lang="ts" generics="T extends string | number">
  // Material 3 selector: supports compact 48px settings row ("satir", as in the inspector panel)
  // and 56px M3 outlined field ("alan", 4px corner radius, 1px outline, 2px primary on focus, top-border label).
  // Material 3 seçici: kompakt 48px ayar satırı ("satir", ayrıntı panelindeki gibi)
  // ve 56px M3 çizgili alan ("alan", 4px köşe, 1px çerçeve, odakta 2px birincil, üstte etiket) görünümlerini destekler.
  import Ikon from "../ikonlar/Ikon.svelte";

  interface Secenek<V> {
    deger: V;
    etiket: string;
  }

  interface Props {
    etiket: string;
    deger: T;
    secenekler: readonly Secenek<T>[];
    gorunum?: "satir" | "alan";
    devreDisi?: boolean;
    onchange: (yeni: T) => void;
  }

  let { etiket, deger, secenekler, gorunum = "satir", devreDisi = false, onchange }: Props = $props();

  let acik = $state(false);
  let kap = $state<HTMLDivElement | null>(null);

  const seciliEtiket = $derived(secenekler.find((s) => s.deger === deger)?.etiket ?? String(deger));

  function sec(yeni: T) {
    acik = false;
    if (yeni !== deger) onchange(yeni);
  }

  $effect(() => {
    if (!acik) return;
    const disari = (olay: PointerEvent) => {
      if (kap && !kap.contains(olay.target as Node)) {
        acik = false;
      }
    };
    const tus = (olay: KeyboardEvent) => {
      if (olay.key === "Escape") {
        olay.stopPropagation();
        acik = false;
      }
    };
    window.addEventListener("pointerdown", disari, true);
    window.addEventListener("keydown", tus, true);
    return () => {
      window.removeEventListener("pointerdown", disari, true);
      window.removeEventListener("keydown", tus, true);
    };
  });
</script>

<div class="secici-kap {gorunum}" class:acik bind:this={kap}>
  {#if gorunum === "alan"}
    <div class="alan-kutu" class:acik>
      <fieldset class="cerceve" aria-hidden="true">
        <legend class="centik"><span>{etiket}</span></legend>
      </fieldset>
      <span class="alan-etiket m3-body-s">{etiket}</span>
      <button
        type="button"
        class="alan-tetik m3-body-l"
        disabled={devreDisi}
        aria-haspopup="listbox"
        aria-expanded={acik}
        aria-label={etiket}
        onclick={() => (acik = !acik)}
      >
        <span class="alan-deger">{seciliEtiket}</span>
        <span class="ok" class:acik aria-hidden="true">
          <Ikon ad="asagi" boyut={20} />
        </span>
      </button>
    </div>
  {:else}
    <button
      type="button"
      class="satir-tetik"
      class:acik
      disabled={devreDisi}
      aria-haspopup="listbox"
      aria-expanded={acik}
      aria-label={`${etiket}: ${seciliEtiket}`}
      onclick={() => (acik = !acik)}
    >
      <span class="etiket m3-body-l">{etiket}</span>
      <span class="deger m3-body-m">{seciliEtiket}</span>
    </button>
  {/if}

  {#if acik}
    <div class="menu" class:tam-genis={gorunum === "alan"} role="listbox" aria-label={etiket}>
      {#each secenekler as s (s.deger)}
        {@const secili = s.deger === deger}
        <button
          type="button"
          role="option"
          aria-selected={secili}
          class="secenek m3-body-m"
          class:secili
          onclick={() => sec(s.deger)}
        >
          <span>{s.etiket}</span>
          {#if secili}
            <Ikon ad="tamam" boyut={18} />
          {/if}
        </button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .secici-kap {
    position: relative;
    width: 100%;
  }

  /* Compact 48px inspector row variant / Kompakt 48px ayrıntı satırı görünümü */
  .satir-tetik {
    position: relative;
    overflow: hidden;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    width: calc(100% + 16px);
    min-height: 48px;
    margin: 0 -8px;
    padding: 8px;
    border-radius: var(--sekil-s);
    color: var(--m3-on-surface);
    text-align: left;
  }

  .satir-tetik::before {
    content: "";
    position: absolute;
    inset: 0;
    border-radius: inherit;
    pointer-events: none;
    background: transparent;
    transition: background-color var(--sure-kisa) var(--egri-standart);
  }

  .satir-tetik:hover:not(:disabled)::before,
  .satir-tetik.acik::before {
    background: color-mix(in srgb, currentColor 8%, transparent);
  }

  .satir-tetik:focus-visible:not(:disabled)::before {
    background: color-mix(in srgb, currentColor 10%, transparent);
  }

  .satir-tetik:active:not(:disabled)::before {
    background: color-mix(in srgb, currentColor 12%, transparent);
  }

  .etiket {
    position: relative;
    color: var(--m3-on-surface);
    flex-shrink: 0;
  }

  /* Long values are cut with an ellipsis instead of widening the row. / Uzun değerler satırı genişletmek yerine "…" ile kesilir. */
  .deger {
    position: relative;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    color: var(--m3-on-surface-variant);
    white-space: nowrap;
  }

  /* M3 56px outlined field variant / M3 56px çizgili metin alanı görünümü */
  .secici-kap.alan {
    padding-top: 6px;
  }

  .alan-kutu {
    position: relative;
    height: 56px;
    display: flex;
    align-items: center;
  }

  .cerceve {
    position: absolute;
    inset: -6px 0 0 0;
    margin: 0;
    padding: 0 12px;
    min-inline-size: 0;
    border: 1px solid var(--m3-outline);
    border-radius: var(--sekil-xs);
    pointer-events: none;
    transition: border-color var(--sure-kisa) var(--egri-standart);
  }

  .centik {
    float: unset;
    width: auto;
    max-width: calc(100% - 8px);
    height: 12px;
    padding: 0 4px;
    font-size: 12px;
    line-height: 12px;
    font-weight: 400;
    letter-spacing: 0.4px;
    visibility: hidden;
    white-space: nowrap;
    overflow: hidden;
  }

  .alan-etiket {
    position: absolute;
    top: -8px;
    left: 16px;
    color: var(--m3-on-surface-variant);
    pointer-events: none;
    transition: color var(--sure-kisa) var(--egri-standart);
  }

  .alan-tetik {
    width: 100%;
    height: 100%;
    padding: 0 12px 0 16px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    color: var(--m3-on-surface);
    text-align: left;
  }

  .alan-tetik:focus-visible {
    outline: none;
  }

  .alan-deger {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .alan-kutu:hover .cerceve {
    border-color: var(--m3-on-surface);
  }

  .alan-kutu.acik .cerceve,
  .alan-kutu:focus-within .cerceve {
    border-width: 2px;
    border-color: var(--m3-primary);
  }

  .alan-kutu.acik .alan-etiket,
  .alan-kutu:focus-within .alan-etiket {
    color: var(--m3-primary);
  }

  .ok {
    display: inline-flex;
    color: var(--m3-on-surface-variant);
    flex-shrink: 0;
    transition: transform var(--sure-kisa) var(--egri-standart);
  }

  .ok.acik {
    transform: rotate(180deg);
  }

  /* M3 menu / M3 menü */
  .menu {
    position: absolute;
    top: calc(100% + 4px);
    right: 0;
    min-width: 176px;
    padding: 4px 0;
    border-radius: var(--sekil-xs);
    background: var(--m3-surface-container-high);
    box-shadow: var(--kat-2);
    z-index: 50;
    display: flex;
    flex-direction: column;
  }

  .menu.tam-genis {
    left: 0;
    right: 0;
    min-width: 100%;
  }

  .secenek {
    position: relative;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    width: 100%;
    min-height: 44px;
    padding: 0 12px;
    color: var(--m3-on-surface);
    text-align: left;
    transition: background-color var(--sure-kisa) var(--egri-standart);
  }

  .secenek::before {
    content: "";
    position: absolute;
    inset: 0;
    pointer-events: none;
    background: transparent;
    transition: background-color var(--sure-kisa) var(--egri-standart);
  }

  .secenek:hover::before {
    background: color-mix(in srgb, currentColor 8%, transparent);
  }

  .secenek:focus-visible {
    outline-offset: -2px;
  }

  .secenek:focus-visible::before {
    background: color-mix(in srgb, currentColor 10%, transparent);
  }

  .secenek.secili {
    background: var(--m3-secondary-container);
    color: var(--m3-on-secondary-container);
  }
</style>
