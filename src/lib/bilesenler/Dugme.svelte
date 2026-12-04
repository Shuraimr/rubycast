<script lang="ts">
  // Material 3 button: 40px height, full-pill radius, Label L typography and ::before state layer.
  // Variants: dolu (filled), ton (tonal), cizgi (outlined), metin (text), hata (error-container).
  // Material 3 düğme: 40px yükseklik, tam yuvarlak köşe, Label L tipografi ve ::before durum katmanı.
  // Stiller: dolu, ton, cizgi, metin, hata.
  import type { Snippet } from "svelte";
  import Ikon from "../ikonlar/Ikon.svelte";
  import type { IkonAdi } from "../ikonlar/yollar";

  interface Props {
    tur?: "dolu" | "ton" | "cizgi" | "metin" | "hata";
    ikon?: IkonAdi;
    genis?: boolean;
    devreDisi?: boolean;
    tip?: "button" | "submit";
    el?: HTMLButtonElement | null;
    onclick?: (olay: MouseEvent) => void;
    children?: Snippet;
  }

  let {
    tur = "ton",
    ikon,
    genis = false,
    devreDisi = false,
    tip = "button",
    el = $bindable(null),
    onclick,
    children,
  }: Props = $props();
</script>

<button
  bind:this={el}
  type={tip}
  disabled={devreDisi}
  class="dugme m3-label-l {tur}"
  class:ikonlu={Boolean(ikon)}
  class:genis
  {onclick}
>
  {#if ikon}
    <Ikon ad={ikon} boyut={18} kalinlik={1.85} />
  {/if}
  {#if children}
    <span>{@render children()}</span>
  {/if}
</button>

<style>
  .dugme {
    position: relative;
    overflow: hidden;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    height: 40px;
    padding: 0 24px;
    border-radius: var(--sekil-tam);
    white-space: nowrap;
    flex-shrink: 0;
    transition:
      background-color var(--sure-kisa) var(--egri-standart),
      border-color var(--sure-kisa) var(--egri-standart),
      color var(--sure-kisa) var(--egri-standart),
      opacity var(--sure-kisa) var(--egri-standart);
  }

  .dugme.ikonlu {
    padding-left: 16px;
  }

  .dugme.genis {
    width: 100%;
    flex-shrink: 1;
  }

  /* M3 state layer: 8% hover, 10% focus, 12% pressed / M3 durum katmanı: %8 hover, %10 odak, %12 basılı */
  .dugme::before {
    content: "";
    position: absolute;
    inset: 0;
    border-radius: inherit;
    pointer-events: none;
    background: transparent;
    transition: background-color var(--sure-kisa) var(--egri-standart);
  }

  .dugme:hover:not(:disabled)::before {
    background: color-mix(in srgb, currentColor 8%, transparent);
  }

  .dugme:focus-visible:not(:disabled)::before {
    background: color-mix(in srgb, currentColor 10%, transparent);
  }

  .dugme:active:not(:disabled)::before {
    background: color-mix(in srgb, currentColor 12%, transparent);
  }

  .dolu {
    background: var(--m3-primary);
    color: var(--m3-on-primary);
  }

  .ton {
    background: var(--m3-secondary-container);
    color: var(--m3-on-secondary-container);
  }

  .cizgi {
    background: transparent;
    color: var(--m3-primary);
    border: 1px solid var(--m3-outline-variant);
  }

  .metin {
    background: transparent;
    color: var(--m3-primary);
    padding: 0 12px;
  }

  .metin.ikonlu {
    padding: 0 16px 0 12px;
  }

  .hata {
    background: var(--m3-error-container);
    color: var(--m3-on-error-container);
  }
</style>
