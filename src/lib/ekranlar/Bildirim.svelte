<script lang="ts">
  // Material 3 snackbar: inverse-surface background, 4px radius, Body M message,
  // and inverse-primary text action button on the right.
  // Material 3 bildirim çubuğu (snackbar): ters yüzey zemin, 4px köşe, Body M metin
  // ve sağda ters-birincil renkte metin düğmesi.
  import { tr } from "../metin/tr";

  interface Props {
    metin: string;
    tur: "bilgi" | "hata";
    onkapat: () => void;
  }

  let { metin, tur, onkapat }: Props = $props();
</script>

<div class="bildirim" role={tur === "hata" ? "alert" : "status"} aria-live="polite">
  <span class="metin m3-body-m">{metin}</span>
  <button type="button" class="eylem m3-label-l" onclick={onkapat}>
    {tr.eylem.kapat}
  </button>
</div>

<style>
  .bildirim {
    position: fixed;
    left: 50%;
    bottom: 16px;
    transform: translateX(-50%);
    z-index: 80;
    display: inline-flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    min-height: 48px;
    max-width: min(560px, calc(100vw - 32px));
    padding: 6px 8px 6px 16px;
    border-radius: var(--sekil-xs);
    background: var(--m3-inverse-surface);
    color: var(--m3-inverse-on-surface);
    box-shadow: var(--kat-2);
  }

  .metin {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .eylem {
    position: relative;
    overflow: hidden;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    height: 36px;
    padding: 0 12px;
    border-radius: var(--sekil-tam);
    color: var(--m3-inverse-primary);
    flex-shrink: 0;
    white-space: nowrap;
  }

  .eylem::before {
    content: "";
    position: absolute;
    inset: 0;
    border-radius: inherit;
    pointer-events: none;
    background: transparent;
    transition: background-color var(--sure-kisa) var(--egri-standart);
  }

  .eylem:hover::before {
    background: color-mix(in srgb, currentColor 8%, transparent);
  }

  .eylem:focus-visible::before {
    background: color-mix(in srgb, currentColor 10%, transparent);
  }

  .eylem:active::before {
    background: color-mix(in srgb, currentColor 12%, transparent);
  }
</style>
