<script lang="ts">
  // Material 3 icon button: 40×40 circular target with 24px icon (compact: 36×36 with 20px icon), accessible label and
  // M3 plain tooltip. Supports standart, dolu, ton, cizgi, kritik (destructive: critical icon on a 30% critical tint)
  // and secili (toggled inverse-surface) variants.
  // Material 3 ikon düğmesi: 40×40 yuvarlak hedef, 24px ikon (kompakt: 36×36, 20px ikon), erişilebilir etiket ve M3 sade
  // ipucu. standart, dolu, ton, cizgi, kritik (yıkıcı: %30 kritik tonu üstünde kritik simge) ve secili (açık/kapalı
  // ters yüzey) stillerini destekler.
  import Ikon from "../ikonlar/Ikon.svelte";
  import type { IkonAdi } from "../ikonlar/yollar";
  import Ipucu from "./Ipucu.svelte";

  interface Props {
    ikon: IkonAdi;
    etiket: string;
    tur?: "standart" | "dolu" | "ton" | "cizgi" | "kritik" | "secili";
    kisayol?: string;
    ipucuKonum?: "alt" | "ust" | "sag" | "sol";
    etkin?: boolean;
    /** 36px compact size (mirror toolbar). / 36px kompakt boyut (yansıtma araç şeridi). */
    kucuk?: boolean;
    devreDisi?: boolean;
    el?: HTMLButtonElement | null;
    onclick?: (olay: MouseEvent) => void;
  }

  let {
    ikon,
    etiket,
    tur = "standart",
    kisayol,
    ipucuKonum = "alt",
    etkin,
    kucuk = false,
    devreDisi = false,
    el = $bindable(null),
    onclick,
  }: Props = $props();

  const gorunenTur = $derived(etkin && tur === "standart" ? "secili" : tur);
</script>

<button
  bind:this={el}
  type="button"
  class="ikon-dugme {gorunenTur}"
  class:kucuk
  disabled={devreDisi}
  aria-label={etiket}
  aria-pressed={etkin !== undefined ? etkin : undefined}
  {onclick}
>
  <Ikon ad={ikon} boyut={kucuk ? 20 : 24} kalinlik={1.75} />
</button>

<Ipucu hedef={el} metin={etiket} {kisayol} konum={ipucuKonum} />

<style>
  .ikon-dugme {
    position: relative;
    overflow: hidden;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 40px;
    height: 40px;
    border-radius: var(--sekil-tam);
    flex-shrink: 0;
    transition:
      background-color var(--sure-kisa) var(--egri-standart),
      border-color var(--sure-kisa) var(--egri-standart),
      color var(--sure-kisa) var(--egri-standart);
  }

  .ikon-dugme.kucuk {
    width: 36px;
    height: 36px;
  }

  /* M3 state layer / M3 durum katmanı */
  .ikon-dugme::before {
    content: "";
    position: absolute;
    inset: 0;
    border-radius: inherit;
    pointer-events: none;
    background: transparent;
    transition: background-color var(--sure-kisa) var(--egri-standart);
  }

  .ikon-dugme:hover:not(:disabled)::before {
    background: color-mix(in srgb, currentColor 8%, transparent);
  }

  .ikon-dugme:focus-visible:not(:disabled)::before {
    background: color-mix(in srgb, currentColor 10%, transparent);
  }

  .ikon-dugme:active:not(:disabled)::before {
    background: color-mix(in srgb, currentColor 12%, transparent);
  }

  .standart {
    background: transparent;
    color: var(--m3-on-surface-variant);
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
    color: var(--m3-on-surface-variant);
    border: 1px solid var(--m3-outline-variant);
  }

  .kritik {
    background: color-mix(in srgb, var(--kritik) 30%, var(--zemin));
    color: var(--kritik);
  }

  .secili {
    background: var(--m3-inverse-surface);
    color: var(--m3-inverse-on-surface);
  }
</style>
