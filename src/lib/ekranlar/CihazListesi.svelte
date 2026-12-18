<script lang="ts">
  // Surface-less left device list grouped into "USB ile bağlı", "Ağda bulunanlar" and "Son kullanılanlar".
  // Section headers use M3 Title S in primary color with 16/12/8/12 padding.
  // Zeminsiz sol cihaz listesi: "USB ile bağlı", "Ağda bulunanlar" ve "Son kullanılanlar" bölümleri.
  // Bölüm başlıkları birincil renkte M3 Title S ve 16/12/8/12 dolgulu.
  import type { Cihaz } from "../api";
  import { tr } from "../metin/tr";
  import CihazSatiri from "../bilesenler/CihazSatiri.svelte";

  interface Props {
    cihazlar: Cihaz[];
    seciliKimlik: string | null;
    onsec: (kimlik: string) => void;
    onyansit: (kimlik: string) => void;
    ongoruntuAc: (kimlik: string) => void;
    ondurdur: (kimlik: string) => void;
    onkameraDurdur: (kimlik: string) => void;
    oneslestir: (cihaz: Cihaz, tetik: HTMLElement | null) => void;
    onbaglan: (kimlik: string) => void;
  }

  let { cihazlar, seciliKimlik, onsec, onyansit, ongoruntuAc, ondurdur, onkameraDurdur, oneslestir, onbaglan }: Props = $props();

  const usbliler = $derived(cihazlar.filter((c) => c.baglanti === "usb" && c.durum !== "ulasilamiyor"));
  const agdakiler = $derived(cihazlar.filter((c) => c.baglanti === "wifi" && c.durum !== "ulasilamiyor"));
  const sonKullanilanlar = $derived(cihazlar.filter((c) => c.durum === "ulasilamiyor"));
</script>

<section class="liste-alan" aria-label={tr.bolumler.agdaBulunanlar}>
  <div class="liste-ic" role="listbox" aria-label={tr.uygulamaAdi}>
    {#if usbliler.length > 0}
      <div class="bolum">
        <h2 class="bolum-baslik m3-title-s">{tr.bolumler.usbIleBagli}</h2>
        <div class="satirlar">
          {#each usbliler as cihaz (cihaz.kimlik)}
            <CihazSatiri
              {cihaz}
              secili={cihaz.kimlik === seciliKimlik}
              onsec={() => onsec(cihaz.kimlik)}
              onyansit={() => onyansit(cihaz.kimlik)}
              ongoruntuAc={() => ongoruntuAc(cihaz.kimlik)}
              ondurdur={() => ondurdur(cihaz.kimlik)}
              onkameraDurdur={() => onkameraDurdur(cihaz.kimlik)}
              oneslestir={(tetik) => oneslestir(cihaz, tetik)}
              onbaglan={() => onbaglan(cihaz.kimlik)}
            />
          {/each}
        </div>
      </div>
    {/if}

    {#if agdakiler.length > 0}
      <div class="bolum">
        <h2 class="bolum-baslik m3-title-s">{tr.bolumler.agdaBulunanlar}</h2>
        <div class="satirlar">
          {#each agdakiler as cihaz (cihaz.kimlik)}
            <CihazSatiri
              {cihaz}
              secili={cihaz.kimlik === seciliKimlik}
              onsec={() => onsec(cihaz.kimlik)}
              onyansit={() => onyansit(cihaz.kimlik)}
              ongoruntuAc={() => ongoruntuAc(cihaz.kimlik)}
              ondurdur={() => ondurdur(cihaz.kimlik)}
              onkameraDurdur={() => onkameraDurdur(cihaz.kimlik)}
              oneslestir={(tetik) => oneslestir(cihaz, tetik)}
              onbaglan={() => onbaglan(cihaz.kimlik)}
            />
          {/each}
        </div>
      </div>
    {/if}

    {#if sonKullanilanlar.length > 0}
      <div class="bolum">
        <h2 class="bolum-baslik m3-title-s">{tr.bolumler.sonKullanilanlar}</h2>
        <div class="satirlar">
          {#each sonKullanilanlar as cihaz (cihaz.kimlik)}
            <CihazSatiri
              {cihaz}
              secili={cihaz.kimlik === seciliKimlik}
              onsec={() => onsec(cihaz.kimlik)}
              onyansit={() => onyansit(cihaz.kimlik)}
              ongoruntuAc={() => ongoruntuAc(cihaz.kimlik)}
              ondurdur={() => ondurdur(cihaz.kimlik)}
              onkameraDurdur={() => onkameraDurdur(cihaz.kimlik)}
              oneslestir={(tetik) => oneslestir(cihaz, tetik)}
              onbaglan={() => onbaglan(cihaz.kimlik)}
            />
          {/each}
        </div>
      </div>
    {/if}
  </div>
</section>

<style>
  .liste-alan {
    flex: 1;
    min-width: 0;
    overflow-y: auto;
    /* Never a sideways scrollbar, at any width. / Hiçbir genişlikte yatay kaydırma çubuğu çıkmaz. */
    overflow-x: hidden;
  }

  .liste-ic {
    display: flex;
    flex-direction: column;
  }

  .bolum {
    display: flex;
    flex-direction: column;
  }

  .bolum-baslik {
    margin: 0;
    padding: 16px 12px 8px 12px;
    color: var(--m3-primary);
  }

  .satirlar {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
</style>
