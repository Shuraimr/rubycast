<script lang="ts">
  // 6-digit pairing code popover anchored beside the triggering button, styled with Material 3 tokens.
  // Tetikleyen düğmenin yanında açılan 6 haneli eşleştirme kodu kartı, Material 3 belirteçleriyle.
  import { eslestirKod, hataMetni, type Cihaz } from "../api";
  import { tr } from "../metin/tr";
  import Ikon from "../ikonlar/Ikon.svelte";
  import Kart from "../bilesenler/Kart.svelte";
  import Dugme from "../bilesenler/Dugme.svelte";
  import IkonDugmesi from "../bilesenler/IkonDugmesi.svelte";
  import KodGirdisi from "../bilesenler/KodGirdisi.svelte";

  interface Props {
    cihaz: Cihaz | null;
    tetik: HTMLElement | null;
    kapat: () => void;
    ontamam: (kimlik: string) => void;
  }

  let { cihaz, tetik, kapat, ontamam }: Props = $props();

  let kod = $state("");
  let gonderiliyor = $state(false);
  let hata = $state<string | null>(null);

  const acik = $derived(cihaz !== null);
  const hazir = $derived(Boolean(cihaz?.eslestirmePortu) && kod.length === 6 && !gonderiliyor);

  // Reset input whenever a different device's pairing card opens.
  // Farklı bir cihazın eşleştirme kartı açılınca girdiyi sıfırla.
  $effect(() => {
    void cihaz?.kimlik;
    kod = "";
    hata = null;
    gonderiliyor = false;
  });

  async function gonder() {
    if (!cihaz || !hazir) return;
    gonderiliyor = true;
    hata = null;
    try {
      const kimlik = await eslestirKod(cihaz.kimlik, kod);
      ontamam(kimlik);
    } catch (e) {
      hata = hataMetni(e);
    } finally {
      gonderiliyor = false;
    }
  }
</script>

<Kart {acik} {tetik} genislik={396} etiket={cihaz ? tr.eslestirme.baslik(cihaz.ad) : tr.eylem.eslestir} {kapat}>
  {#if cihaz}
    <div class="kart-ic">
      <div class="ust">
        <h2 class="baslik m3-title-m">{tr.eslestirme.baslik(cihaz.ad)}</h2>
        <IkonDugmesi ikon="kapat" etiket={tr.eylem.kapat} onclick={kapat} />
      </div>

      <p class="aciklama m3-body-m">{tr.eslestirme.aciklama}</p>

      <KodGirdisi
        deger={kod}
        devreDisi={gonderiliyor}
        onchange={(v) => {
          kod = v;
          hata = null;
        }}
        onenter={gonder}
      />

      {#if cihaz.eslestirmePortu}
        <div class="port-durum bulundu m3-body-s">
          <Ikon ad="tamam" boyut={16} />
          <span>{tr.eslestirme.portBulundu(cihaz.eslestirmePortu)}</span>
        </div>
      {:else}
        <div class="bekleme-serit m3-body-s">{tr.eslestirme.portBekleniyor}</div>
      {/if}

      {#if hata}
        <div class="hata-satir m3-body-s">{hata}</div>
      {/if}

      <div class="eylemler">
        <Dugme tur="metin" onclick={kapat}>{tr.eylem.vazgec}</Dugme>
        <Dugme tur={hazir ? "dolu" : "ton"} ikon="anahtar" devreDisi={!hazir} onclick={gonder}>
          {tr.eylem.eslestir}
        </Dugme>
      </div>
    </div>
  {/if}
</Kart>

<style>
  .kart-ic {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .ust {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .baslik {
    margin: 0;
    color: var(--m3-on-surface);
  }

  .aciklama {
    margin: 0;
    color: var(--m3-on-surface-variant);
  }

  .port-durum {
    display: flex;
    align-items: center;
    gap: 8px;
    color: var(--m3-on-surface-variant);
  }

  .port-durum.bulundu {
    color: var(--m3-success);
  }

  .bekleme-serit {
    padding: 10px 12px;
    border-radius: var(--sekil-s);
    background: var(--m3-surface-container);
    color: var(--m3-on-surface-variant);
    text-align: center;
  }

  .hata-satir {
    color: var(--m3-error);
  }

  .eylemler {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 8px;
    padding-top: 4px;
  }
</style>
