<script lang="ts">
  // Global Material 3 settings popover anchored beneath the top-bar Settings icon button.
  // Üst çubuktaki Ayarlar ikon düğmesinin altında açılan Material 3 genel ayarlar kartı.
  import type { AracDurumu, Ayarlar, Tema } from "../api";
  import { tr } from "../metin/tr";
  import Kart from "../bilesenler/Kart.svelte";
  import IkonDugmesi from "../bilesenler/IkonDugmesi.svelte";
  import BolumluDugme from "../bilesenler/BolumluDugme.svelte";
  import Anahtar from "../bilesenler/Anahtar.svelte";
  import MetinAlani from "../bilesenler/MetinAlani.svelte";

  interface Props {
    acik: boolean;
    tetik: HTMLElement | null;
    ayarlar: Ayarlar;
    araclar: AracDurumu | null;
    kapat: () => void;
    onkaydet: (yeni: Ayarlar) => void;
  }

  let { acik, tetik, ayarlar, araclar, kapat, onkaydet }: Props = $props();

  let adbYolu = $state("");
  let scrcpyYolu = $state("");

  // Sync local text fields with stored settings whenever the card opens or settings update.
  // Kart açıldığında ya da ayarlar güncellendiğinde yerel metin alanlarını eşitle.
  $effect(() => {
    adbYolu = ayarlar.adbYolu ?? "";
    scrcpyYolu = ayarlar.scrcpyYolu ?? "";
  });

  const temalar: readonly { deger: Tema; etiket: string }[] = [
    { deger: "sistem", etiket: tr.ayarlar.temaSistem },
    { deger: "koyu", etiket: tr.ayarlar.temaKoyu },
    { deger: "acik", etiket: tr.ayarlar.temaAcik },
  ];

  function guncelle(parca: Partial<Ayarlar>) {
    onkaydet({ ...ayarlar, ...parca });
  }

  function yollariKaydet() {
    const yeniAdb = adbYolu.trim() || undefined;
    const yeniScrcpy = scrcpyYolu.trim() || undefined;
    if (yeniAdb !== ayarlar.adbYolu || yeniScrcpy !== ayarlar.scrcpyYolu) {
      guncelle({ adbYolu: yeniAdb, scrcpyYolu: yeniScrcpy });
    }
  }

  function yolTus(olay: KeyboardEvent) {
    if (olay.key === "Enter") {
      yollariKaydet();
    }
  }
</script>

<Kart {acik} {tetik} genislik={396} etiket={tr.ayarlar.baslik} {kapat}>
  <div class="kart-ic">
    <div class="ust">
      <h2 class="baslik m3-title-m">{tr.ayarlar.baslik}</h2>
      <IkonDugmesi ikon="kapat" etiket={tr.eylem.kapat} onclick={kapat} />
    </div>

    <div class="alan">
      <span class="bolum-etiket m3-title-s">{tr.ayarlar.tema}</span>
      <BolumluDugme
        secenekler={temalar}
        deger={ayarlar.tema}
        etiket={tr.ayarlar.tema}
        rol="radiogroup"
        onchange={(tema) => guncelle({ tema })}
      />
    </div>

    <div class="anahtarlar">
      <Anahtar
        etiket={tr.ayarlar.otomatikBaglan}
        acik={ayarlar.otomatikBaglan}
        onchange={(v) => guncelle({ otomatikBaglan: v })}
      />
      <Anahtar
        etiket={tr.ayarlar.yenidenBaglan}
        acik={ayarlar.yenidenBaglan}
        onchange={(v) => guncelle({ yenidenBaglan: v })}
      />
    </div>

    <div class="yol-bolum">
      <MetinAlani
        etiket={tr.ayarlar.adbYolu}
        yerTutucu={tr.ayarlar.yolYerTutucu}
        kodTipi
        bind:deger={adbYolu}
        onblur={yollariKaydet}
        onkeydown={yolTus}
      />

      <MetinAlani
        etiket={tr.ayarlar.scrcpyYolu}
        yerTutucu={tr.ayarlar.yolYerTutucu}
        kodTipi
        bind:deger={scrcpyYolu}
        onblur={yollariKaydet}
        onkeydown={yolTus}
      />

      <div class="ipucu m3-body-s">{tr.ayarlar.yolIpucu}</div>
    </div>

    {#if araclar}
      <div class="arac-ozet">
        <div class="arac-satir m3-body-s">
          <span class="arac-ad">adb</span>
          <span class="arac-deger" class:eksik={!araclar.adb.bulundu}>
            {araclar.adb.bulundu ? (araclar.adb.surum ?? araclar.adb.yol ?? tr.durum.hazir) : tr.ayarlar.bulunamadi}
          </span>
        </div>
        <div class="arac-satir m3-body-s">
          <span class="arac-ad">scrcpy</span>
          <span class="arac-deger" class:eksik={!araclar.scrcpy.bulundu}>
            {araclar.scrcpy.bulundu ? (araclar.scrcpy.surum ?? araclar.scrcpy.yol ?? tr.durum.hazir) : tr.ayarlar.bulunamadi}
          </span>
        </div>
      </div>
    {/if}
  </div>
</Kart>

<style>
  .kart-ic {
    display: flex;
    flex-direction: column;
    gap: 16px;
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

  .alan {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .bolum-etiket {
    color: var(--m3-primary);
  }

  .anahtarlar {
    display: flex;
    flex-direction: column;
  }

  .yol-bolum {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .ipucu {
    color: var(--m3-on-surface-variant);
  }

  .arac-ozet {
    padding: 12px;
    border-radius: var(--sekil-m);
    background: var(--m3-surface-container);
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .arac-satir {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }

  .arac-ad {
    font-family: var(--yazi-kod);
    font-weight: 500;
    color: var(--m3-on-surface);
  }

  .arac-deger {
    color: var(--m3-on-surface-variant);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .arac-deger.eksik {
    color: var(--m3-error);
  }
</style>
