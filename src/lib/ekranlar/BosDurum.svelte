<script lang="ts">
  // Material 3 empty state (Figma D): centered 80px xl-rounded secondary-container icon badge,
  // Title L heading, 360px centered Body M description, "Cihaz ekle" filled button and "Yardım" text button.
  // Material 3 boş durum (Figma D): ortada 80px xl köşeli ikincil kapta wifi ikonu,
  // Title L başlık, 360px ortalı Body M açıklama, "Cihaz ekle" dolu düğme ve "Yardım" metin düğmesi.
  import { tr } from "../metin/tr";
  import Ikon from "../ikonlar/Ikon.svelte";
  import Dugme from "../bilesenler/Dugme.svelte";
  import IkonDugmesi from "../bilesenler/IkonDugmesi.svelte";
  import Kart from "../bilesenler/Kart.svelte";

  interface Props {
    oncihazEkle: (tetik: HTMLElement | null) => void;
    onipIleBaglan: (tetik: HTMLElement | null) => void;
  }

  let { oncihazEkle, onipIleBaglan }: Props = $props();

  let cihazEkleDugme = $state<HTMLButtonElement | null>(null);
  let yardimDugme = $state<HTMLButtonElement | null>(null);
  let yardimAcik = $state(false);
</script>

<main class="bos">
  <div class="kutu">
    <div class="simge" aria-hidden="true">
      <Ikon ad="wifi" boyut={40} kalinlik={1.75} />
    </div>

    <h1 class="baslik m3-title-l">{tr.bosDurum.baslik}</h1>
    <p class="aciklama m3-body-m">{tr.bosDurum.aciklama}</p>

    <div class="eylemler">
      <Dugme
        bind:el={cihazEkleDugme}
        tur="dolu"
        ikon="arti"
        onclick={() => oncihazEkle(cihazEkleDugme)}
      >
        {tr.ustCubuk.cihazEkle}
      </Dugme>

      <Dugme
        bind:el={yardimDugme}
        tur="metin"
        onclick={() => (yardimAcik = !yardimAcik)}
      >
        {tr.bosDurum.yardim}
      </Dugme>
    </div>
  </div>
</main>

<Kart
  acik={yardimAcik}
  tetik={yardimDugme}
  genislik={384}
  hiza="sol"
  etiket={tr.bosDurum.yardimBaslik}
  kapat={() => (yardimAcik = false)}
>
  <div class="yardim-kart">
    <div class="yardim-ust">
      <h2 class="yardim-baslik m3-title-m">{tr.bosDurum.yardimBaslik}</h2>
      <IkonDugmesi ikon="kapat" etiket={tr.eylem.kapat} onclick={() => (yardimAcik = false)} />
    </div>

    <ol class="adimlar m3-body-m">
      {#each tr.bosDurum.adimlar as adim, i (i)}
        <li>{i + 1}. {adim}</li>
      {/each}
    </ol>

    <p class="eski-not m3-body-s">{tr.bosDurum.eskiAndroid}</p>

    <div class="yardim-alt">
      <Dugme
        tur="metin"
        ikon="baglanti"
        onclick={() => {
          yardimAcik = false;
          onipIleBaglan(yardimDugme);
        }}
      >
        {tr.listeAlt.ipIleBaglan}
      </Dugme>
    </div>
  </div>
</Kart>

<style>
  .bos {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 16px;
    overflow-y: auto;
  }

  .kutu {
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
  }

  .simge {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 80px;
    height: 80px;
    border-radius: var(--sekil-xl);
    background: var(--m3-secondary-container);
    color: var(--m3-on-secondary-container);
    margin-bottom: 16px;
  }

  .baslik {
    margin: 0 0 8px;
    color: var(--m3-on-surface);
  }

  .aciklama {
    margin: 0 0 24px;
    max-width: 360px;
    color: var(--m3-on-surface-variant);
  }

  .eylemler {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
  }

  .yardim-kart {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .yardim-ust {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .yardim-baslik {
    margin: 0;
    color: var(--m3-on-surface);
  }

  .adimlar {
    margin: 0;
    padding: 0;
    list-style: none;
    display: flex;
    flex-direction: column;
    gap: 8px;
    color: var(--m3-on-surface-variant);
  }

  .eski-not {
    margin: 0;
    color: var(--m3-on-surface-variant);
  }

  .yardim-alt {
    display: flex;
    justify-content: flex-end;
  }
</style>
