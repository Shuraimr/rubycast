<script lang="ts">
  // Material 3 two-segment button choosing the shortcut modifier (Alt | Super); same look as ModSecimi.
  // Kısayol değiştiricisini (Alt | Super) seçen Material 3 iki bölümlü düğme; ModSecimi ile aynı görünüm.
  import type { KisayolTusu } from "../api";
  import { tr } from "../metin/tr";

  interface Props {
    deger: KisayolTusu;
    onchange: (yeni: KisayolTusu) => void;
  }

  let { deger, onchange }: Props = $props();

  const secenekler: readonly { deger: KisayolTusu; etiket: string }[] = [
    { deger: "alt", etiket: tr.panel.kisayolTusuAlt },
    { deger: "super", etiket: tr.panel.kisayolTusuSuper },
  ];
</script>

<div class="satir">
  <span class="etiket-yazi m3-body-l">{tr.panel.kisayolTusu}</span>
  <div class="secim" role="group" aria-label={tr.panel.kisayolTusu}>
    {#each secenekler as s (s.deger)}
      {@const secili = s.deger === deger}
      <button
        type="button"
        class="bolum m3-label-l"
        class:secili
        aria-pressed={secili}
        onclick={() => !secili && onchange(s.deger)}
      >
        {s.etiket}
      </button>
    {/each}
  </div>
</div>

<style>
  .satir {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 4px 12px;
    min-height: 48px;
    /* Narrow panes: the two-part button drops under its label instead of overflowing. */
    /* Dar bölmelerde iki bölümlü düğme taşmak yerine etiketin altına iner. */
    flex-wrap: wrap;
  }

  .etiket-yazi {
    color: var(--m3-on-surface);
  }

  .secim {
    display: grid;
    grid-template-columns: 1fr 1fr;
    width: 160px;
    height: 40px;
    border-radius: var(--sekil-tam);
    border: 1px solid var(--m3-outline);
    overflow: hidden;
    flex-shrink: 0;
  }

  .bolum {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    background: transparent;
    color: var(--m3-on-surface);
    transition:
      background-color var(--sure-kisa) var(--egri-standart),
      color var(--sure-kisa) var(--egri-standart);
  }

  .bolum + .bolum {
    border-left: 1px solid var(--m3-outline);
  }

  .bolum:hover:not(.secili) {
    background: color-mix(in srgb, currentColor 8%, transparent);
  }

  .bolum.secili {
    background: var(--m3-secondary-container);
    color: var(--m3-on-secondary-container);
  }

  .bolum:focus-visible {
    outline-offset: -2px;
  }
</style>
