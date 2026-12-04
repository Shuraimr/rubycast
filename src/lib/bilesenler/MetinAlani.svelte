<script module lang="ts">
  // Monotonic counter so every outlined text field gets a unique label/input ID pair.
  // Her çizgili metin alanına benzersiz etiket/girdi kimliği vermek için artan sayaç.
  let alanSayaci = 0;
</script>

<script lang="ts">
  // Material 3 outlined text field: 56px height, 4px corner radius, 1px outline (2px primary on focus),
  // with the label resting in a notched cutout along the top border so it adapts to any container surface.
  // Material 3 çizgili metin alanı: 56px yükseklik, 4px köşe, 1px çerçeve (odakta 2px birincil),
  // üst çerçevedeki çentikte duran etiket sayesinde her yüzey renginde uyumlu görünür.

  interface Props {
    etiket: string;
    deger?: string;
    yerTutucu?: string;
    kodTipi?: boolean;
    devreDisi?: boolean;
    hata?: string | null;
    el?: HTMLInputElement | null;
    onblur?: (olay: FocusEvent) => void;
    onkeydown?: (olay: KeyboardEvent) => void;
    oninput?: (olay: Event) => void;
  }

  let {
    etiket,
    deger = $bindable(""),
    yerTutucu = "",
    kodTipi = false,
    devreDisi = false,
    hata = null,
    el = $bindable(null),
    onblur,
    onkeydown,
    oninput,
  }: Props = $props();

  const alanId = `m3-alan-${++alanSayaci}`;
</script>

<div class="alan-kap" class:hata={Boolean(hata)} class:devreDisi>
  <div class="alan">
    <fieldset class="cerceve" aria-hidden="true">
      <legend class="centik"><span>{etiket}</span></legend>
    </fieldset>
    <label class="etiket m3-body-s" for={alanId}>{etiket}</label>
    <input
      bind:this={el}
      id={alanId}
      type="text"
      class="girdi"
      class:kod={kodTipi}
      placeholder={yerTutucu}
      disabled={devreDisi}
      aria-invalid={hata ? "true" : undefined}
      bind:value={deger}
      {onblur}
      {onkeydown}
      {oninput}
    />
  </div>

  {#if hata}
    <div class="hata-metin m3-body-s">{hata}</div>
  {/if}
</div>

<style>
  .alan-kap {
    display: flex;
    flex-direction: column;
    gap: 4px;
    width: 100%;
    padding-top: 6px;
  }

  .alan {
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

  .etiket {
    position: absolute;
    top: -8px;
    left: 16px;
    color: var(--m3-on-surface-variant);
    pointer-events: none;
    white-space: nowrap;
    max-width: calc(100% - 32px);
    overflow: hidden;
    text-overflow: ellipsis;
    transition: color var(--sure-kisa) var(--egri-standart);
  }

  .girdi {
    width: 100%;
    height: 100%;
    padding: 0 16px;
    border: none;
    background: transparent;
    color: var(--m3-on-surface);
    font-size: 16px;
    line-height: 24px;
    caret-color: var(--m3-primary);
  }

  .girdi.kod {
    font-family: var(--yazi-kod);
    font-size: 14px;
  }

  .girdi::placeholder {
    color: var(--m3-on-surface-variant);
    opacity: 0.7;
  }

  .girdi:focus {
    outline: none;
  }

  .alan-kap:not(.devreDisi) .alan:hover .cerceve {
    border-color: var(--m3-on-surface);
  }

  .alan:focus-within .cerceve {
    border-width: 2px;
    border-color: var(--m3-primary);
  }

  .alan:focus-within .etiket {
    color: var(--m3-primary);
  }

  .alan-kap.hata .cerceve {
    border-color: var(--m3-error);
  }

  .alan-kap.hata .etiket,
  .hata-metin {
    color: var(--m3-error);
  }

  .hata-metin {
    padding: 0 16px;
  }

  .alan-kap.devreDisi {
    opacity: 0.38;
  }
</style>
