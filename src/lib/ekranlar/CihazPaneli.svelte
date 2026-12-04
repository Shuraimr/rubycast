<script lang="ts">
  // Right-hand Material 3 inspector pane (400px, surface-container, 16px radius, 16px padding/gap):
  // 54×120 preview + Headline S name + metadata + status chip, primary action row right below,
  // live mirroring controls (when mirroring), then "Görüntü" and "Davranış" sections.
  // Sağ Material 3 ayrıntı bölmesi (400px, surface-container, 16px köşe, 16px dolgu/aralık):
  // 54×120 önizleme + Headline S ad + üst bilgi + durum çipi, hemen altında birincil eylem satırı,
  // canlı yansıtma araçları (yansıtılıyorken), ardından "Görüntü" ve "Davranış" bölümleri.
  import type { Cihaz, CihazBilgisi, Profil, YansitmaDurumu } from "../api";
  import { tr } from "../metin/tr";
  import Dugme from "../bilesenler/Dugme.svelte";
  import IkonDugmesi from "../bilesenler/IkonDugmesi.svelte";
  import DurumCipi from "../bilesenler/DurumCipi.svelte";
  import Anahtar from "../bilesenler/Anahtar.svelte";
  import Secici from "../bilesenler/Secici.svelte";
  import Kart from "../bilesenler/Kart.svelte";
  import MetinAlani from "../bilesenler/MetinAlani.svelte";

  interface Props {
    cihaz: Cihaz;
    bilgi: CihazBilgisi | null;
    bilgiYukleniyor: boolean;
    profil: Profil;
    yansitmaDurumu: YansitmaDurumu | null;
    onprofilDegis: (yeni: Profil) => void;
    onyansit: () => void;
    ongoruntuAc: () => void;
    ondurdur: () => void;
    oneslestir: (tetik: HTMLElement | null) => void;
    onbaglan: () => void;
    ontus: (kod: number) => void;
    onekranGoruntusu: () => void;
    ondosyaGonder: (yol: string) => Promise<boolean>;
  }

  let {
    cihaz,
    bilgi,
    bilgiYukleniyor,
    profil,
    yansitmaDurumu,
    onprofilDegis,
    onyansit,
    ongoruntuAc,
    ondurdur,
    oneslestir,
    onbaglan,
    ontus,
    onekranGoruntusu,
    ondosyaGonder,
  }: Props = $props();

  let eslestirDugme = $state<HTMLButtonElement | null>(null);
  let dosyaDugme = $state<HTMLButtonElement | null>(null);
  let dosyaKartiAcik = $state(false);
  let dosyaYolu = $state("");
  let dosyaGonderiliyor = $state(false);

  const yansitiliyor = $derived(cihaz.durum === "yansitiliyor");
  const hazir = $derived(cihaz.durum === "hazir");

  const cozunurlukSecenekleri: readonly { deger: number; etiket: string }[] = [
    { deger: 1024, etiket: "1024 px" },
    { deger: 1280, etiket: "1280 px" },
    { deger: 1600, etiket: "1600 px" },
    { deger: 1920, etiket: tr.panel.onerilen(1920) },
    { deger: 0, etiket: tr.panel.sinirsiz },
  ];

  const fpsSecenekleri: readonly { deger: number; etiket: string }[] = [
    { deger: 30, etiket: "30 fps" },
    { deger: 60, etiket: "60 fps" },
    { deger: 90, etiket: "90 fps" },
    { deger: 120, etiket: "120 fps" },
  ];

  const bitHiziSecenekleri: readonly { deger: number; etiket: string }[] = [
    { deger: 2, etiket: tr.panel.bitHiziDeger(2) },
    { deger: 4, etiket: tr.panel.bitHiziDeger(4) },
    { deger: 8, etiket: tr.panel.bitHiziDeger(8) },
    { deger: 16, etiket: tr.panel.bitHiziDeger(16) },
    { deger: 24, etiket: tr.panel.bitHiziDeger(24) },
  ];

  // Decorative app icon grid for the miniature 54×120 phone preview (uses only M3 role tokens).
  // Minyatür 54×120 telefon önizlemesi için dekoratif uygulama ızgarası (yalnızca M3 rol belirteçleri).
  const onizlemeKareleri = [
    "vurgu",
    "basari",
    "ucuncul",
    "notr",
    "ucuncul",
    "notr",
    "vurgu",
    "basari",
  ] as const;

  const ustSatir = $derived.by(() => {
    const parcalar: string[] = [];
    if (bilgi?.uretici) {
      const marka = bilgi.uretici.trim();
      if (marka) parcalar.push(marka.charAt(0).toUpperCase() + marka.slice(1));
    }
    if (bilgi?.android) parcalar.push(tr.panel.androidSurum(bilgi.android));
    if (bilgi?.genislik && bilgi?.yukseklik) {
      parcalar.push(`${bilgi.yukseklik}×${bilgi.genislik}`);
    }
    if (parcalar.length > 0) return parcalar.join(" · ");
    if (bilgiYukleniyor) return tr.panel.bilgiYukleniyor;
    if (cihaz.baglanti === "usb") return `${tr.baglanti.usb} · ${cihaz.kimlik}`;
    return cihaz.adres ? `${cihaz.adres} · ${tr.baglanti.wifi}` : tr.baglanti.wifi;
  });

  const altSatir = $derived.by(() => {
    if (bilgi?.pil !== null && bilgi?.pil !== undefined) {
      const sarj =
        bilgi.sarjOluyor === true
          ? ` · ${tr.panel.sarjOluyor}`
          : bilgi.sarjOluyor === false
            ? ` · ${tr.panel.sarjOlmuyor}`
            : "";
      return `${tr.panel.pil(bilgi.pil)}${sarj}`;
    }
    if (cihaz.durum === "yetkisiz") return tr.panel.yetkisizNotu;
    if (cihaz.durum === "eslesmemis" || cihaz.durum === "eslestirmeBekliyor") return tr.panel.eslesmemisNotu;
    if (cihaz.durum === "ulasilamiyor") return tr.panel.ulasilamiyorNotu;
    return "";
  });

  function profilGuncelle<K extends keyof Profil>(anahtar: K, deger: Profil[K]) {
    onprofilDegis({ ...profil, [anahtar]: deger });
  }

  async function dosyaFormGonder(olay: SubmitEvent) {
    olay.preventDefault();
    const temiz = dosyaYolu.trim();
    if (!temiz || dosyaGonderiliyor) return;
    dosyaGonderiliyor = true;
    const tamam = await ondosyaGonder(temiz);
    dosyaGonderiliyor = false;
    if (tamam) {
      dosyaYolu = "";
      dosyaKartiAcik = false;
    }
  }
</script>

<aside class="panel" aria-label={cihaz.ad}>
  <div class="baslik-bolum">
    <div class="telefon-onizleme" class:etkin={yansitiliyor} aria-hidden="true">
      <div class="ekran-ust">
        <span class="saat-cubuk"></span>
        <span class="alt-cubuk"></span>
      </div>
      <div class="izgara">
        {#each onizlemeKareleri as ton, i (i)}
          <span class="kare {ton}"></span>
        {/each}
      </div>
      <div class="ana-cizgi"></div>
    </div>

    <div class="meta">
      <h2 class="cihaz-ad m3-headline-s">{cihaz.ad}</h2>
      <div class="meta-satir m3-body-m">{ustSatir}</div>
      {#if altSatir}
        <div class="meta-satir m3-body-s">{altSatir}</div>
      {/if}
      <div class="cip-satir">
        <DurumCipi durum={cihaz.durum} />
      </div>
    </div>
  </div>

  <div class="ana-eylemler">
    {#if yansitiliyor}
      <Dugme tur="dolu" genis ikon="oynat" onclick={ongoruntuAc}>
        {tr.eylem.goruntuyuAc}
      </Dugme>
      <Dugme tur="ton" ikon="kapat" onclick={ondurdur}>
        {tr.eylem.durdur}
      </Dugme>
    {:else if hazir}
      <Dugme tur="dolu" genis ikon="oynat" onclick={onyansit}>
        {tr.eylem.yansit}
      </Dugme>
    {:else if cihaz.durum === "eslesmemis" || cihaz.durum === "eslestirmeBekliyor"}
      <Dugme
        bind:el={eslestirDugme}
        tur="dolu"
        genis
        ikon="anahtar"
        onclick={() => oneslestir(eslestirDugme)}
      >
        {tr.eylem.eslestir}
      </Dugme>
    {:else if cihaz.durum === "ulasilamiyor"}
      <Dugme tur="dolu" genis ikon="baglanti" onclick={onbaglan}>
        {tr.eylem.baglan}
      </Dugme>
    {:else}
      <Dugme tur="cizgi" genis devreDisi>
        {tr.durum[cihaz.durum]}
      </Dugme>
    {/if}
  </div>

  {#if yansitiliyor}
    <div class="canli-bolum">
      <div class="canli-kutu">
        <div class="canli-ust">
          <span class="bolum-baslik m3-title-s">{tr.panel.araclarBaslik}</span>
          {#if yansitmaDurumu?.yenidenDeneme}
            <span class="canli-etiket uyari m3-label-m">
              {tr.panel.yenidenBaglaniyor(yansitmaDurumu.yenidenDeneme)}
            </span>
          {:else if yansitmaDurumu?.fps !== undefined}
            <span class="canli-etiket basari m3-label-m">
              {tr.panel.canliFps(yansitmaDurumu.fps)}
            </span>
          {/if}
        </div>

        <div class="arac-serit">
          <IkonDugmesi ikon="geri" etiket={tr.panel.araclar.geri} onclick={() => ontus(4)} />
          <IkonDugmesi ikon="ana" etiket={tr.panel.araclar.ana} onclick={() => ontus(3)} />
          <IkonDugmesi ikon="son" etiket={tr.panel.araclar.son} onclick={() => ontus(187)} />
          <IkonDugmesi ikon="sesArti" etiket={tr.panel.araclar.sesArti} onclick={() => ontus(24)} />
          <IkonDugmesi ikon="sesEksi" etiket={tr.panel.araclar.sesEksi} onclick={() => ontus(25)} />
          <IkonDugmesi ikon="guc" etiket={tr.panel.araclar.guc} onclick={() => ontus(26)} />
          <IkonDugmesi ikon="kamera" etiket={tr.panel.araclar.ekranGoruntusu} onclick={onekranGoruntusu} />
          <IkonDugmesi
            bind:el={dosyaDugme}
            ikon="yukle"
            etiket={tr.panel.araclar.dosyaGonder}
            etkin={dosyaKartiAcik}
            onclick={() => (dosyaKartiAcik = !dosyaKartiAcik)}
          />
        </div>
      </div>
    </div>
  {/if}

  <div class="ayar-bolum">
    <h3 class="bolum-baslik m3-title-s">{tr.panel.goruntu}</h3>
    <div class="ayar-liste">
      <Secici
        etiket={tr.panel.cozunurluk}
        deger={profil.maksBoyut}
        secenekler={cozunurlukSecenekleri}
        onchange={(v) => profilGuncelle("maksBoyut", v)}
      />
      <Secici
        etiket={tr.panel.kareHizi}
        deger={profil.fps}
        secenekler={fpsSecenekleri}
        onchange={(v) => profilGuncelle("fps", v)}
      />
      <Secici
        etiket={tr.panel.bitHizi}
        deger={profil.bitHizi}
        secenekler={bitHiziSecenekleri}
        onchange={(v) => profilGuncelle("bitHizi", v)}
      />
    </div>
  </div>

  <div class="ayar-bolum">
    <h3 class="bolum-baslik m3-title-s">{tr.panel.davranis}</h3>
    <div class="ayar-liste">
      <Anahtar
        etiket={tr.panel.sesiAktar}
        acik={profil.ses}
        onchange={(v) => profilGuncelle("ses", v)}
      />
      <Anahtar
        etiket={tr.panel.ekraniKapat}
        acik={profil.ekraniKapat}
        onchange={(v) => profilGuncelle("ekraniKapat", v)}
      />
      <Anahtar
        etiket={tr.panel.uyanikTut}
        acik={profil.uyanikTut}
        onchange={(v) => profilGuncelle("uyanikTut", v)}
      />
      <Anahtar
        etiket={tr.panel.dokunuslariGoster}
        acik={profil.dokunuslar}
        onchange={(v) => profilGuncelle("dokunuslar", v)}
      />
      <Anahtar
        etiket={tr.panel.hepUstte}
        acik={profil.hepUstte}
        onchange={(v) => profilGuncelle("hepUstte", v)}
      />
      <Anahtar
        etiket={tr.panel.kaydet}
        acik={profil.kayit}
        onchange={(v) => profilGuncelle("kayit", v)}
      />
      {#if profil.klavyeAyarlandi}
        <div class="klavye-satir">
          <span class="klavye-satir-etiket m3-body-l">{tr.panel.klavye.ayarSatiri}</span>
          <Dugme tur="metin" onclick={() => profilGuncelle("klavyeAyarlandi", false)}>
            {tr.panel.klavye.yenidenGoster}
          </Dugme>
        </div>
      {/if}
    </div>
  </div>
</aside>

<Kart
  acik={dosyaKartiAcik}
  tetik={dosyaDugme}
  genislik={372}
  etiket={tr.panel.dosyaGonderKart.baslik}
  kapat={() => (dosyaKartiAcik = false)}
>
  <div class="dosya-kart">
    <div class="kart-ust">
      <h3 class="m3-title-m">{tr.panel.dosyaGonderKart.baslik}</h3>
      <IkonDugmesi ikon="kapat" etiket={tr.eylem.kapat} onclick={() => (dosyaKartiAcik = false)} />
    </div>
    <p class="kart-aciklama m3-body-m">{tr.panel.dosyaGonderKart.aciklama}</p>
    <form class="dosya-form" onsubmit={dosyaFormGonder}>
      <MetinAlani
        etiket={tr.panel.dosyaGonderKart.yolEtiket}
        yerTutucu={tr.panel.dosyaGonderKart.yolYerTutucu}
        kodTipi
        devreDisi={dosyaGonderiliyor}
        bind:deger={dosyaYolu}
      />
      <div class="dosya-eylemler">
        <Dugme tur="metin" onclick={() => (dosyaKartiAcik = false)}>{tr.eylem.vazgec}</Dugme>
        <Dugme tur="dolu" tip="submit" ikon="yukle" devreDisi={!dosyaYolu.trim() || dosyaGonderiliyor}>
          {tr.eylem.gonder}
        </Dugme>
      </div>
    </form>
  </div>
</Kart>

<style>
  .panel {
    width: min(400px, 42vw);
    flex-shrink: 0;
    background: var(--m3-surface-container);
    border-radius: var(--sekil-l);
    padding: 16px;
    display: flex;
    flex-direction: column;
    gap: 16px;
    overflow-y: auto;
    min-height: 0;
  }

  .baslik-bolum {
    display: flex;
    align-items: flex-start;
    gap: 16px;
  }

  .telefon-onizleme {
    width: 54px;
    height: 120px;
    padding: 10px 7px 8px;
    border-radius: 10px;
    background: var(--m3-surface-container-lowest);
    border: 1.5px solid var(--m3-outline-variant);
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    align-items: center;
    flex-shrink: 0;
  }

  .telefon-onizleme.etkin {
    border-color: var(--m3-primary);
  }

  .ekran-ust {
    width: 100%;
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding-top: 2px;
  }

  .saat-cubuk {
    width: 24px;
    height: 5px;
    border-radius: var(--sekil-tam);
    background: var(--m3-on-surface-variant);
    opacity: 0.7;
  }

  .alt-cubuk {
    width: 16px;
    height: 3px;
    border-radius: var(--sekil-tam);
    background: var(--m3-outline);
    opacity: 0.55;
  }

  .izgara {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 4px;
    width: 100%;
    margin-top: auto;
    padding-bottom: 6px;
  }

  .kare {
    aspect-ratio: 1;
    border-radius: 2px;
  }

  .kare.vurgu {
    background: var(--m3-primary);
    opacity: 0.85;
  }

  .kare.basari {
    background: var(--m3-success);
    opacity: 0.85;
  }

  .kare.ucuncul {
    background: var(--m3-tertiary);
    opacity: 0.85;
  }

  .kare.notr {
    background: var(--m3-surface-container-highest);
  }

  .ana-cizgi {
    width: 22px;
    height: 3px;
    border-radius: var(--sekil-tam);
    background: var(--m3-outline);
    opacity: 0.7;
  }

  .meta {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding-top: 2px;
  }

  .cihaz-ad {
    margin: 0;
    color: var(--m3-on-surface);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .meta-satir {
    color: var(--m3-on-surface-variant);
  }

  .cip-satir {
    display: flex;
    padding-top: 4px;
  }

  .ana-eylemler {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .canli-bolum {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .canli-kutu {
    padding: 12px;
    border-radius: var(--sekil-m);
    background: var(--m3-surface-container-low);
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .canli-ust {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .canli-etiket {
    padding: 2px 8px;
    border-radius: var(--sekil-s);
    background: var(--m3-surface-container-high);
  }

  .canli-etiket.basari {
    color: var(--m3-success);
  }

  .canli-etiket.uyari {
    color: var(--m3-tertiary);
  }

  .arac-serit {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }

  .ayar-bolum {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .bolum-baslik {
    margin: 0;
    color: var(--m3-primary);
  }

  .ayar-liste {
    display: flex;
    flex-direction: column;
  }

  .klavye-satir {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    min-height: 48px;
  }

  .klavye-satir-etiket {
    color: var(--m3-on-surface);
  }

  .dosya-kart {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .kart-ust {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .kart-ust h3 {
    margin: 0;
    color: var(--m3-on-surface);
  }

  .kart-aciklama {
    margin: 0;
    color: var(--m3-on-surface-variant);
  }

  .dosya-form {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .dosya-eylemler {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 8px;
  }
</style>
