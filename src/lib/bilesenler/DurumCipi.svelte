<script lang="ts">
  // Material 3 status chip: 32px height, 8px radius, 8px semantic dot, Label L text.
  // Active mirroring uses a borderless primary-container chip; other states use a 1px outline-variant border.
  // Material 3 durum çipi: 32px yükseklik, 8px köşe, 8px anlamsal nokta, Label L metin.
  // Yansıtılıyor durumu çerçevesiz birincil kap kullanır; diğer durumlar 1px outline-variant çerçevelidir.
  import type { CihazDurumu } from "../api";
  import { tr } from "../metin/tr";

  interface Props {
    durum: CihazDurumu;
  }

  let { durum }: Props = $props();

  const renkSinifi = $derived.by(() => {
    switch (durum) {
      case "hazir":
        return "hazir";
      case "yansitiliyor":
        return "yansitiliyor";
      case "kamerada":
        return "kamerada";
      case "yetkisiz":
        return "yetkisiz";
      case "eslesmemis":
      case "eslestirmeBekliyor":
      case "baglaniyor":
        return "bekliyor";
      case "ulasilamiyor":
      default:
        return "ulasilamiyor";
    }
  });
</script>

<span class="cip m3-label-l {renkSinifi}">
  <span class="nokta" aria-hidden="true"></span>
  <span>{tr.durum[durum]}</span>
</span>

<style>
  .cip {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    height: 32px;
    padding: 0 12px;
    border-radius: var(--sekil-s);
    border: 1px solid var(--m3-outline-variant);
    background: transparent;
    color: var(--m3-on-surface);
    white-space: nowrap;
    flex-shrink: 0;
  }

  .cip.yansitiliyor {
    border: none;
    background: var(--m3-primary-container);
    color: var(--m3-on-primary-container);
  }

  .cip.kamerada {
    border: none;
    background: var(--m3-tertiary-container);
    color: var(--m3-on-tertiary-container);
  }

  .cip.ulasilamiyor {
    color: var(--m3-on-surface-variant);
  }

  .nokta {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .hazir .nokta {
    background: var(--m3-success);
  }

  .bekliyor .nokta {
    background: var(--m3-tertiary);
  }

  .yansitiliyor .nokta {
    background: var(--m3-primary);
  }

  .kamerada .nokta {
    background: var(--m3-tertiary);
  }

  .ulasilamiyor .nokta {
    background: var(--m3-outline);
  }

  .yetkisiz .nokta {
    background: var(--m3-error);
  }
</style>
