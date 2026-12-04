<script lang="ts" generics="T extends string">
  // Material 3 single-select segmented button: 40px height, 1px outline, full-pill shape.
  // The active segment uses secondary-container and displays a leading checkmark icon.
  // Material 3 tek seçimli bölümlü düğme: 40px yükseklik, 1px çerçeve, tam yuvarlak biçim.
  // Seçili bölüm ikincil kap rengini alır ve başında onay ikonu gösterir.
  import Ikon from "../ikonlar/Ikon.svelte";

  interface Secenek<V> {
    deger: V;
    etiket: string;
  }

  interface Props {
    secenekler: readonly Secenek<T>[];
    deger: T;
    etiket: string;
    rol?: "tablist" | "radiogroup";
    onchange: (yeni: T) => void;
  }

  let { secenekler, deger, etiket, rol = "tablist", onchange }: Props = $props();
</script>

<div class="bolumlu" role={rol} aria-label={etiket}>
  {#each secenekler as s (s.deger)}
    {@const secili = s.deger === deger}
    <button
      type="button"
      role={rol === "tablist" ? "tab" : "radio"}
      aria-selected={rol === "tablist" ? secili : undefined}
      aria-checked={rol === "radiogroup" ? secili : undefined}
      class="bolum m3-label-l"
      class:secili
      onclick={() => onchange(s.deger)}
    >
      {#if secili}
        <Ikon ad="tamam" boyut={18} kalinlik={2} />
      {/if}
      <span>{s.etiket}</span>
    </button>
  {/each}
</div>

<style>
  .bolumlu {
    display: flex;
    width: 100%;
    height: 40px;
    border: 1px solid var(--m3-outline);
    border-radius: var(--sekil-tam);
    overflow: hidden;
  }

  .bolum {
    position: relative;
    flex: 1 0 auto;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    padding: 0 12px;
    background: transparent;
    color: var(--m3-on-surface);
    white-space: nowrap;
    transition:
      background-color var(--sure-kisa) var(--egri-standart),
      color var(--sure-kisa) var(--egri-standart);
  }

  .bolum + .bolum {
    border-left: 1px solid var(--m3-outline);
  }

  .bolum::before {
    content: "";
    position: absolute;
    inset: 0;
    pointer-events: none;
    background: transparent;
    transition: background-color var(--sure-kisa) var(--egri-standart);
  }

  .bolum:hover::before {
    background: color-mix(in srgb, currentColor 8%, transparent);
  }

  .bolum:focus-visible {
    outline-offset: -2px;
  }

  .bolum:focus-visible::before {
    background: color-mix(in srgb, currentColor 10%, transparent);
  }

  .bolum:active::before {
    background: color-mix(in srgb, currentColor 12%, transparent);
  }

  .bolum.secili {
    background: var(--m3-secondary-container);
    color: var(--m3-on-secondary-container);
  }
</style>
