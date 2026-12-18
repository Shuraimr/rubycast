<script lang="ts">
  // Global Material 3 settings popover anchored beneath the top-bar Settings icon button.
  // Üst çubuktaki Ayarlar ikon düğmesinin altında açılan Material 3 genel ayarlar kartı.
  import type { AracDurumu, Ayarlar, CatppuccinTadi, PaletKimligi, RubySema, Tema } from "../api";
  import { tr } from "../metin/tr";
  import { CATPPUCCIN_TAT_LISTESI, PALETLER, RUBY_SEMA_LISTESI, koyuMu, tokenlariCoz } from "../paletler";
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
    /** OS prefers dark; needed to preview palettes in the mode that will actually show. / İşletim sistemi koyu istiyor mu; paletleri gerçekten görünecek kipte önizlemek için. */
    sistemKoyu: boolean;
    kapat: () => void;
    onkaydet: (yeni: Ayarlar) => void;
  }

  let { acik, tetik, ayarlar, araclar, sistemKoyu, kapat, onkaydet }: Props = $props();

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

  // Palette preview data: every swatch shows the real tokens of the mode that is currently active.
  // Palet önizleme verisi: her renk örneği şu an etkin olan kipin gerçek token'larını gösterir.
  const koyu = $derived(koyuMu(ayarlar.tema, sistemKoyu));

  const paletKartlari = $derived(
    PALETLER.map((id) => {
      const t = tokenlariCoz(id, koyu, ayarlar.rubySema, ayarlar.catppuccinTadi);
      return { id, ad: tr.ayarlar.paletler[id], zemin: t.zemin, yuzey: t.yuzey2, vurgu: t.vurgu };
    }),
  );

  const rubySemaCipleri = $derived(
    RUBY_SEMA_LISTESI.map((id) => ({
      id,
      ad: tr.ayarlar.rubySemalari[id],
      renk: tokenlariCoz("ruby", koyu, id).vurgu,
    })),
  );

  // Catppuccin flavours are dark-only; Latte is the single light one, so the chips preview the dark accents.
  // Catppuccin tatları yalnızca koyudur; Latte tek açık olandır, bu yüzden çipler koyu vurguları önizler.
  const catppuccinTatCipleri = $derived(
    CATPPUCCIN_TAT_LISTESI.map((id) => ({
      id,
      ad: tr.ayarlar.catppuccinTatlari[id],
      renk: tokenlariCoz("catppuccin", true, undefined, id).vurgu,
    })),
  );

  function paletSec(palet: PaletKimligi) {
    if (palet !== ayarlar.palet) guncelle({ palet });
  }

  function rubySemaSec(rubySema: RubySema) {
    if (rubySema !== ayarlar.rubySema) guncelle({ rubySema });
  }

  function catppuccinTadiSec(catppuccinTadi: CatppuccinTadi) {
    if (catppuccinTadi !== ayarlar.catppuccinTadi) guncelle({ catppuccinTadi });
  }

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

    <div class="gorunum">
      <h3 class="grup-baslik m3-title-m">{tr.ayarlar.gorunum}</h3>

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

      <div class="alan">
        <span class="bolum-etiket m3-title-s">{tr.ayarlar.palet}</span>
        <div class="palet-izgara" role="radiogroup" aria-label={tr.ayarlar.palet}>
          {#each paletKartlari as k (k.id)}
            {@const secili = k.id === ayarlar.palet}
            <button
              type="button"
              role="radio"
              aria-checked={secili}
              class="palet-karti"
              class:secili
              style="--o-zemin: {k.zemin}; --o-yuzey: {k.yuzey}; --o-vurgu: {k.vurgu};"
              onclick={() => paletSec(k.id)}
            >
              <span class="onizleme" aria-hidden="true">
                <span class="renk-yuzey"></span>
                <span class="renk-vurgu"></span>
              </span>
              <span class="palet-ad m3-label-l">{k.ad}</span>
            </button>
          {/each}
        </div>
      </div>

      {#if ayarlar.palet === "ruby"}
        <div class="alan">
          <span class="bolum-etiket m3-title-s">{tr.ayarlar.rubySema}</span>
          <div class="cipler" role="radiogroup" aria-label={tr.ayarlar.rubySema}>
            {#each rubySemaCipleri as c (c.id)}
              <button
                type="button"
                role="radio"
                aria-checked={c.id === ayarlar.rubySema}
                class="cip m3-label-l"
                class:secili={c.id === ayarlar.rubySema}
                style="--cip-renk: {c.renk};"
                onclick={() => rubySemaSec(c.id)}
              >
                <span class="cip-nokta" aria-hidden="true"></span>
                {c.ad}
              </button>
            {/each}
          </div>
        </div>
      {:else if ayarlar.palet === "catppuccin"}
        <div class="alan">
          <span class="bolum-etiket m3-title-s">{tr.ayarlar.catppuccinTadi}</span>
          <div class="cipler" role="radiogroup" aria-label={tr.ayarlar.catppuccinTadi}>
            {#each catppuccinTatCipleri as c (c.id)}
              <button
                type="button"
                role="radio"
                aria-checked={c.id === ayarlar.catppuccinTadi}
                class="cip m3-label-l"
                class:secili={c.id === ayarlar.catppuccinTadi}
                style="--cip-renk: {c.renk};"
                onclick={() => catppuccinTadiSec(c.id)}
              >
                <span class="cip-nokta" aria-hidden="true"></span>
                {c.ad}
              </button>
            {/each}
          </div>
          {#if !koyu}
            <div class="ipucu m3-body-s">{tr.ayarlar.catppuccinAcikNotu}</div>
          {/if}
        </div>
      {/if}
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

  .gorunum {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .grup-baslik {
    margin: 0;
    color: var(--m3-on-surface);
  }

  .alan {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  /* Palette cards: swatch strip (background + surface + accent) over the name; selected card gets an accent outline.
   * Palet kartları: adın üstünde renk şeridi (zemin + yüzey + vurgu); seçili karta vurgu çerçevesi çizilir. */
  .palet-izgara {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 8px;
  }

  .palet-karti {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 8px;
    border: 2px solid var(--m3-outline-variant);
    border-radius: var(--sekil-m);
    background: var(--m3-surface-container);
    color: var(--m3-on-surface);
    text-align: left;
    transition: border-color var(--sure-kisa) var(--egri-standart);
  }

  .palet-karti:hover {
    border-color: var(--m3-outline);
  }

  .palet-karti.secili {
    border-color: var(--m3-primary);
  }

  .onizleme {
    display: flex;
    align-items: center;
    gap: 4px;
    height: 32px;
    padding: 6px;
    border-radius: var(--sekil-s);
    background: var(--o-zemin);
  }

  .renk-yuzey {
    flex: 1;
    height: 100%;
    border-radius: var(--sekil-xs);
    background: var(--o-yuzey);
  }

  .renk-vurgu {
    width: 20px;
    height: 100%;
    border-radius: var(--sekil-xs);
    background: var(--o-vurgu);
  }

  .cipler {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .cip {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    height: 32px;
    padding: 0 12px;
    border: 1px solid var(--m3-outline);
    border-radius: var(--sekil-s);
    color: var(--m3-on-surface-variant);
  }

  .cip.secili {
    border-color: transparent;
    background: var(--m3-secondary-container);
    color: var(--m3-on-secondary-container);
  }

  .cip-nokta {
    width: 12px;
    height: 12px;
    border-radius: 50%;
    background: var(--cip-renk);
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
