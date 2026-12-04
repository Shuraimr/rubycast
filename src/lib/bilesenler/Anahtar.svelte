<script lang="ts">
  // Material 3 switch row: 48px row height, 52×32 track.
  // Selected: primary track + 24px on-primary handle. Unselected: surface-container-highest + 2px outline + 16px outline handle.
  // Material 3 anahtar satırı: 48px satır yüksekliği, 52×32 iz.
  // Açıkken: birincil iz + 24px on-primary tutamak. Kapalıyken: surface-container-highest + 2px outline + 16px outline tutamak.
  interface Props {
    etiket: string;
    acik: boolean;
    devreDisi?: boolean;
    onchange: (yeni: boolean) => void;
  }

  let { etiket, acik, devreDisi = false, onchange }: Props = $props();

  function degistir() {
    if (!devreDisi) onchange(!acik);
  }
</script>

<div class="satir">
  <button
    type="button"
    role="switch"
    aria-checked={acik}
    disabled={devreDisi}
    class="tetik"
    onclick={degistir}
  >
    <span class="etiket m3-body-l">{etiket}</span>
    <span class="ray" class:acik aria-hidden="true">
      <span class="top"></span>
    </span>
  </button>
</div>

<style>
  .satir {
    width: 100%;
  }

  .tetik {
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
    text-align: left;
    border-radius: var(--sekil-s);
    color: var(--m3-on-surface);
  }

  .tetik::before {
    content: "";
    position: absolute;
    inset: 0;
    border-radius: inherit;
    pointer-events: none;
    background: transparent;
    transition: background-color var(--sure-kisa) var(--egri-standart);
  }

  .tetik:hover:not(:disabled)::before {
    background: color-mix(in srgb, currentColor 8%, transparent);
  }

  .tetik:focus-visible:not(:disabled)::before {
    background: color-mix(in srgb, currentColor 10%, transparent);
  }

  .tetik:active:not(:disabled)::before {
    background: color-mix(in srgb, currentColor 12%, transparent);
  }

  .etiket {
    position: relative;
    color: var(--m3-on-surface);
  }

  .ray {
    position: relative;
    flex-shrink: 0;
    width: 52px;
    height: 32px;
    border-radius: var(--sekil-tam);
    background: var(--m3-surface-container-highest);
    border: 2px solid var(--m3-outline);
    transition:
      background-color var(--sure-kisa) var(--egri-standart),
      border-color var(--sure-kisa) var(--egri-standart);
  }

  .ray.acik {
    background: var(--m3-primary);
    border-color: var(--m3-primary);
  }

  .top {
    position: absolute;
    top: 50%;
    left: 0;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: var(--m3-outline);
    transform: translate(6px, -50%);
    transition:
      transform var(--sure-kisa) var(--egri-standart),
      width var(--sure-kisa) var(--egri-standart),
      height var(--sure-kisa) var(--egri-standart),
      background-color var(--sure-kisa) var(--egri-standart);
  }

  .ray.acik .top {
    width: 24px;
    height: 24px;
    background: var(--m3-on-primary);
    transform: translate(22px, -50%);
  }
</style>
