<script lang="ts">
  // Material 3 top bar: 64px height on surface, 36px rubycast raccoon logo + Space Grotesk Bold 22 title on the left;
  // live scan indicator (16px spinning arc + count), refresh, "Cihaz ekle" filled button and settings on the right.
  // Material 3 üst çubuk: surface üzerinde 64px yükseklik, solda 36px rubycast rakun logosu + Space Grotesk Bold 22 başlık;
  // sağda canlı tarama göstergesi (16px dönen yay + sayı), yenile, "Cihaz ekle" dolu düğmesi ve ayarlar.
  import type { AracDurumu } from "../api";
  import { tr } from "../metin/tr";
  import logoUrl from "../../../src-tauri/icons/128x128.png";
  import Ikon from "../ikonlar/Ikon.svelte";
  import Dugme from "../bilesenler/Dugme.svelte";
  import IkonDugmesi from "../bilesenler/IkonDugmesi.svelte";

  interface Props {
    araclar: AracDurumu | null;
    cihazSayisi: number;
    yenileniyor: boolean;
    ayarlarAcik: boolean;
    /** Narrow window: only icon buttons, no scan text. / Dar pencere: yalnız simge düğmeler, tarama yazısı yok. */
    dar?: boolean;
    cihazEkleEl?: HTMLButtonElement | null;
    ayarlarEl?: HTMLButtonElement | null;
    onyenile: () => void;
    oncihazEkle: () => void;
    onayarlar: () => void;
  }

  let {
    araclar,
    cihazSayisi,
    yenileniyor,
    ayarlarAcik,
    dar = false,
    cihazEkleEl = $bindable(null),
    ayarlarEl = $bindable(null),
    onyenile,
    oncihazEkle,
    onayarlar,
  }: Props = $props();

  const durum = $derived.by(() => {
    if (araclar && (!araclar.adb.bulundu || !araclar.scrcpy.bulundu)) {
      return { taraniyor: false, hata: true, uyari: false, metin: tr.ustCubuk.aracEksik };
    }
    if (araclar && !araclar.mdns) {
      return { taraniyor: false, hata: false, uyari: true, metin: tr.ustCubuk.mdnsKapali };
    }
    return {
      taraniyor: true,
      hata: false,
      uyari: false,
      metin: tr.ustCubuk.agTaraniyorCihaz(cihazSayisi),
    };
  });
</script>

<header class="ust" class:dar>
  <div class="marka">
    <img class="logo" src={logoUrl} alt="" width="36" height="36" aria-hidden="true" />
    <span class="ad">{tr.uygulamaAdi}</span>
  </div>

  <div class="eylemler">
    <!-- In the narrow layout the text moves into the refresh button's tooltip and only the status icon stays.
         Dar düzende yazı yenile düğmesinin ipucuna taşınır, yalnız durum simgesi kalır. -->
    <div class="tarama m3-body-m" class:uyari={durum.uyari} class:hata={durum.hata}>
      {#if durum.taraniyor}
        <!-- Spinning arc only rotates while active network discovery is running (work-in-progress indicator).
             Dönen yay yalnızca ağ taraması etkinken döner (iş sürüyor göstergesi). -->
        <svg class="m3-donen-yay yay" width="16" height="16" viewBox="0 0 16 16" fill="none" aria-hidden="true">
          <path
            d="M14 8a6 6 0 1 1-6-6"
            stroke="currentColor"
            stroke-width="1.75"
            stroke-linecap="round"
          />
        </svg>
      {:else}
        <Ikon ad="uyari" boyut={16} />
      {/if}
      {#if !dar}<span>{durum.metin}</span>{/if}
    </div>

    <IkonDugmesi
      ikon="yenile"
      etiket={dar ? `${tr.ustCubuk.yenile} · ${durum.metin}` : tr.ustCubuk.yenile}
      devreDisi={yenileniyor}
      onclick={onyenile}
    />

    {#if dar}
      <!-- Label moves into the tooltip; the filled style keeps it the primary action. / Etiket ipucuna taşınır; dolu stil birincil eylem olduğunu korur. -->
      <IkonDugmesi
        bind:el={cihazEkleEl}
        ikon="arti"
        tur="dolu"
        etiket={tr.ustCubuk.cihazEkle}
        onclick={oncihazEkle}
      />
    {:else}
      <Dugme bind:el={cihazEkleEl} tur="dolu" ikon="arti" onclick={oncihazEkle}>
        {tr.ustCubuk.cihazEkle}
      </Dugme>
    {/if}

    <IkonDugmesi
      bind:el={ayarlarEl}
      ikon="ayar"
      etiket={tr.ustCubuk.ayarlar}
      etkin={ayarlarAcik}
      onclick={onayarlar}
    />
  </div>
</header>

<style>
  .ust {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    height: 64px;
    padding: 8px 12px 8px 16px;
    background: var(--m3-surface);
    flex-shrink: 0;
  }

  .marka {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
  }

  /* Narrow window: tighter padding/gaps so logo + name + three icon buttons always fit.
     Dar pencere: logo + ad + üç simge düğme her zaman sığsın diye daha dar dolgu ve aralık. */
  .ust.dar {
    gap: 8px;
    padding: 8px 8px 8px 12px;
  }

  .ust.dar .eylemler {
    gap: 4px;
  }

  .ust.dar .tarama {
    margin-right: 0;
  }

  /* Plain scanning needs no icon here (the refresh tooltip says it); warnings and errors keep theirs.
     Düz tarama için burada simge gerekmez (yenile ipucu söyler); uyarı ve hata simgesini korur. */
  .ust.dar .tarama:not(.uyari):not(.hata) {
    display: none;
  }

  .logo {
    display: block;
    width: 36px;
    height: 36px;
    object-fit: contain;
    flex-shrink: 0;
  }

  .ad {
    font-family: var(--yazi-marka);
    font-size: 22px;
    line-height: 28px;
    font-weight: 700;
    letter-spacing: -0.02em;
    color: var(--m3-on-surface);
  }

  .eylemler {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .tarama {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    margin-right: 4px;
    color: var(--m3-on-surface-variant);
    white-space: nowrap;
  }

  .yay {
    color: var(--m3-primary);
  }

  .tarama.uyari {
    color: var(--m3-tertiary);
  }

  .tarama.hata {
    color: var(--m3-error);
  }
</style>
