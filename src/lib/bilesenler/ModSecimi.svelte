<script lang="ts">
  // Material 3 two-segment button switching a phone between screen mirroring and webcam mode.
  // Bir telefonu ekran yansıtma ve web kamerası kipi arasında geçiren Material 3 iki bölümlü düğme.
  import type { CihazModu } from "../api";
  import { tr } from "../metin/tr";

  interface Props {
    mod: CihazModu;
    devreDisi?: boolean;
    onchange: (yeni: CihazModu) => void;
  }

  let { mod, devreDisi = false, onchange }: Props = $props();

  const secenekler: readonly { deger: CihazModu; etiket: string }[] = [
    { deger: "ekran", etiket: tr.mod.ekran },
    { deger: "kamera", etiket: tr.mod.kamera },
  ];

  function sec(deger: CihazModu) {
    if (devreDisi || deger === mod) return;
    onchange(deger);
  }
</script>

<div class="mod-secimi" role="group" aria-label={tr.mod.secimEtiket}>
  {#each secenekler as s (s.deger)}
    {@const secili = s.deger === mod}
    <button
      type="button"
      class="bolum m3-label-l"
      class:secili
      disabled={devreDisi}
      aria-pressed={secili}
      onclick={() => sec(s.deger)}
    >
      <span class="etiket">{s.etiket}</span>
    </button>
  {/each}
</div>

<style>
  .mod-secimi {
    display: grid;
    grid-template-columns: 1fr 1fr;
    width: 100%;
    height: 40px;
    border-radius: var(--sekil-tam);
    border: 1px solid var(--m3-outline);
    overflow: hidden;
    flex-shrink: 0;
  }

  .bolum {
    position: relative;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    padding: 0 12px;
    background: transparent;
    color: var(--m3-on-surface);
    white-space: nowrap;
    overflow: hidden;
    transition:
      background-color var(--sure-kisa) var(--egri-standart),
      color var(--sure-kisa) var(--egri-standart);
  }

  .bolum + .bolum {
    border-left: 1px solid var(--m3-outline);
  }

  .bolum.secili {
    background: var(--m3-secondary-container);
    color: var(--m3-on-secondary-container);
  }

  .bolum::before {
    content: "";
    position: absolute;
    inset: 0;
    pointer-events: none;
    background: transparent;
    transition: background-color var(--sure-kisa) var(--egri-standart);
  }

  .bolum:hover:not(:disabled)::before {
    background: color-mix(in srgb, currentColor 8%, transparent);
  }

  .bolum:focus-visible {
    outline-offset: -2px;
  }

  .bolum:focus-visible:not(:disabled)::before {
    background: color-mix(in srgb, currentColor 10%, transparent);
  }

  .bolum:active:not(:disabled)::before {
    background: color-mix(in srgb, currentColor 12%, transparent);
  }

  .etiket {
    position: relative;
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
