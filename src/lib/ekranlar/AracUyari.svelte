<script lang="ts">
  // Persistent Material 3 warning banner shown when `adb` or `scrcpy` is missing from both settings and PATH.
  // `adb` ya da `scrcpy` hem ayarlardan hem PATH'ten bulunamadığında üstte görünen Material 3 uyarı şeridi.
  import type { AracDurumu } from "../api";
  import { tr } from "../metin/tr";
  import Ikon from "../ikonlar/Ikon.svelte";
  import Dugme from "../bilesenler/Dugme.svelte";

  interface Props {
    araclar: AracDurumu;
    onayarlarAc: () => void;
    ondenetle: () => void;
  }

  let { araclar, onayarlarAc, ondenetle }: Props = $props();

  const eksikMetin = $derived.by(() => {
    if (!araclar.adb.bulundu && !araclar.scrcpy.bulundu) return tr.aracUyari.ikisiEksik;
    if (!araclar.adb.bulundu) return tr.aracUyari.adbEksik;
    return tr.aracUyari.scrcpyEksik;
  });
</script>

<div class="uyari-serit" role="alert">
  <div class="sol">
    <div class="ikon-kutu" aria-hidden="true">
      <Ikon ad="uyari" boyut={20} />
    </div>
    <div class="icerik">
      <div class="baslik m3-title-s">{tr.aracUyari.baslik} · {eksikMetin}</div>
      <div class="aciklama m3-body-m">{tr.aracUyari.aciklama}</div>
      <div class="komutlar">
        <span class="komut-hap m3-body-s">
          <strong>{tr.aracUyari.fedoraEtiket}:</strong>
          <code>{tr.aracUyari.fedoraKomut}</code>
        </span>
        <span class="komut-hap m3-body-s">
          <strong>{tr.aracUyari.nixEtiket}:</strong>
          <code>{tr.aracUyari.nixKomut}</code>
        </span>
      </div>
    </div>
  </div>

  <div class="sag">
    <Dugme tur="cizgi" onclick={onayarlarAc}>{tr.aracUyari.ayarlariAc}</Dugme>
    <Dugme tur="ton" ikon="yenile" onclick={ondenetle}>{tr.aracUyari.yenidenDenetle}</Dugme>
  </div>
</div>

<style>
  .uyari-serit {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    margin: 0 16px 12px 16px;
    padding: 12px 16px;
    border-radius: var(--sekil-m);
    background: var(--m3-surface-container-high);
    flex-wrap: wrap;
    flex-shrink: 0;
  }

  .sol {
    display: flex;
    align-items: flex-start;
    gap: 12px;
    flex: 1;
    min-width: 280px;
  }

  .ikon-kutu {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 40px;
    height: 40px;
    border-radius: var(--sekil-m);
    background: var(--m3-error-container);
    color: var(--m3-on-error-container);
    flex-shrink: 0;
  }

  .icerik {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .baslik {
    color: var(--m3-error);
  }

  .aciklama {
    color: var(--m3-on-surface-variant);
  }

  .komutlar {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-top: 4px;
  }

  .komut-hap {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 4px 10px;
    border-radius: var(--sekil-s);
    background: var(--m3-surface-container-highest);
    color: var(--m3-on-surface-variant);
  }

  .komut-hap strong {
    color: var(--m3-on-surface);
    font-weight: 500;
  }

  .komut-hap code {
    font-family: var(--yazi-kod);
    color: var(--m3-on-surface);
    user-select: text;
  }

  .sag {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-shrink: 0;
  }
</style>
