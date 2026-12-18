<script lang="ts">
  // Webcam mode section inside the right inspector pane:
  // K1 (ready + settings), K2 (live preview + flip/torch/mic/zoom + stop + hint),
  // K3 (missing v4l2loopback driver card + commands), K4 (reconnecting dim overlay on last frame).
  //
  // Sağ ayrıntı bölmesindeki web kamerası bölümü:
  // K1 (hazır + ayarlar), K2 (canlı önizleme + çevir/fener/mikrofon/yakınlaştırma + durdur + ipucu),
  // K3 (eksik v4l2loopback sürücü kartı + komutlar), K4 (son kare üzerinde yeniden bağlanılıyor katmanı).
  import { untrack } from "svelte";
  import {
    Channel,
    hataMetni,
    kameraBaslat,
    kameraCevir,
    kameraDurdur,
    kameraFenerAyarla,
    kameraMikrofonAyarla,
    kameraOnizlemeAyir,
    kameraOnizlemeBagla,
    kameraYakinlastir,
    type Cihaz,
    type KameraAyar,
    type KameraDurumu,
    type KameraYonu,
  } from "../api";
  import { tr } from "../metin/tr";
  import Dugme from "../bilesenler/Dugme.svelte";
  import IkonDugmesi from "../bilesenler/IkonDugmesi.svelte";
  import Anahtar from "../bilesenler/Anahtar.svelte";
  import Secici from "../bilesenler/Secici.svelte";

  interface Props {
    cihaz: Cihaz;
    ayar: KameraAyar;
    durum: KameraDurumu | null;
    surucuYolu: string | null;
    surucuDenetlendi: boolean;
    /** Android release from `getprop` ("16", "11"…); null while unknown. / `getprop`'tan Android sürümü; bilinmiyorsa null. */
    androidSurum: string | null;
    onayarDegis: (yeni: KameraAyar) => void;
    onsurucuDenetle: () => Promise<string | null>;
    onbildir: (metin: string, tur?: "bilgi" | "hata") => void;
  }

  let {
    cihaz,
    ayar,
    durum,
    surucuYolu,
    surucuDenetlendi,
    androidSurum,
    onayarDegis,
    onsurucuDenetle,
    onbildir,
  }: Props = $props();

  let canvasEl = $state<HTMLCanvasElement | null>(null);
  let ilkKareGeldi = $state(false);
  let baslatiliyor = $state(false);
  let denetleniyor = $state(false);
  let yakinlastirmaDeger = $state(1);
  let surukleniyor = $state(false);

  const etkin = $derived(
    durum !== null && (durum.durum === "basliyor" || durum.durum === "acik" || durum.durum === "koptu"),
  );
  const basliyor = $derived(durum?.durum === "basliyor");
  const koptu = $derived(durum?.durum === "koptu");
  const acik = $derived(durum?.durum === "acik");
  const hazir = $derived(cihaz.durum === "hazir");
  const surucuEksik = $derived(surucuDenetlendi && surucuYolu === null);
  // scrcpy can only open the camera from Android 12 (API 31) on; older phones need a companion app (planned).
  // Unknown version → allow and let scrcpy report the error, rather than blocking a phone that would work.
  // scrcpy kamerayı ancak Android 12'den (API 31) itibaren açabilir; eski telefonlar yardımcı uygulama ister (planlı).
  // Sürüm bilinmiyorsa engelleme: çalışacak bir telefonu kapatmaktansa hatayı scrcpy söylesin.
  const androidEski = $derived.by(() => {
    const ana = Number.parseInt(androidSurum ?? "", 10);
    return Number.isFinite(ana) && ana < 12;
  });

  const fenerAcik = $derived(durum?.fener ?? false);
  const mikrofonAcik = $derived(durum?.mikrofon ?? ayar.mikrofon);
  const yakinlastirmaOran = $derived(((yakinlastirmaDeger - 1) / 9) * 100);

  const yonSecenekleri: readonly { deger: KameraYonu; etiket: string }[] = [
    { deger: "front", etiket: tr.kamera.yonOn },
    { deger: "back", etiket: tr.kamera.yonArka },
  ];

  const boyutSecenekleri: readonly { deger: string; etiket: string }[] = [
    { deger: "1280x720", etiket: tr.kamera.cozunurlukOnerilen },
    { deger: "1920x1080", etiket: "1920×1080" },
    { deger: "640x480", etiket: "640×480" },
  ];

  const fpsSecenekleri: readonly { deger: number; etiket: string }[] = [
    { deger: 30, etiket: "30 fps" },
    { deger: 24, etiket: "24 fps" },
    { deger: 15, etiket: "15 fps" },
  ];

  // Keep the zoom slider aligned with backend state when the user is not dragging it.
  // Kullanıcı kaydırıcıyı sürüklemiyorken yakınlaştırma değerini arka uç durumuyla eşitle.
  $effect(() => {
    const hedef = durum?.yakinlastirma ?? 1;
    if (!untrack(() => surukleniyor)) {
      yakinlastirmaDeger = hedef;
    }
  });

  function kareCiz(tampon: ArrayBuffer) {
    if (!canvasEl || tampon.byteLength < 8) return;
    const gorunum = new DataView(tampon);
    const g = gorunum.getUint32(0, false);
    const y = gorunum.getUint32(4, false);
    if (g === 0 || y === 0 || tampon.byteLength < 8 + g * y * 4) return;
    if (canvasEl.width !== g || canvasEl.height !== y) {
      canvasEl.width = g;
      canvasEl.height = y;
    }
    const ctx = canvasEl.getContext("2d");
    if (!ctx) return;
    const pikseller = new Uint8ClampedArray(tampon, 8, g * y * 4);
    ctx.putImageData(new ImageData(pikseller, g, y), 0, 0);
    ilkKareGeldi = true;
  }

  // Attach/detach the v4l2 preview channel whenever an active webcam phone is shown.
  // Kamerası açık telefon gösterilirken v4l2 önizleme kanalını bağla, çıkınca ayır.
  $effect(() => {
    const kimlik = cihaz.kimlik;
    if (!etkin || !canvasEl) {
      ilkKareGeldi = false;
      return;
    }
    const kanal = new Channel<ArrayBuffer>((tampon) => {
      kareCiz(tampon);
    });
    void kameraOnizlemeBagla(kimlik, kanal).catch(() => {});
    return () => {
      void kameraOnizlemeAyir(kimlik).catch(() => {});
    };
  });

  function ayarGuncelle<K extends keyof KameraAyar>(anahtar: K, deger: KameraAyar[K]) {
    onayarDegis({ ...ayar, [anahtar]: deger });
  }

  function yakinlastirmaBicimle(deger: number): string {
    return `${deger.toFixed(1).replace(".", ",")}×`;
  }

  async function kamerayiBaslat() {
    if (baslatiliyor || !hazir) return;
    baslatiliyor = true;
    try {
      const kanal = new Channel<ArrayBuffer>((tampon) => {
        kareCiz(tampon);
      });
      await kameraBaslat(cihaz.kimlik, ayar, kanal);
    } catch (e) {
      onbildir(hataMetni(e), "hata");
    } finally {
      baslatiliyor = false;
    }
  }

  async function kamerayiDurdur() {
    try {
      await kameraDurdur(cihaz.kimlik);
    } catch (e) {
      onbildir(hataMetni(e), "hata");
    }
  }

  async function cevir() {
    try {
      await kameraCevir(cihaz.kimlik);
    } catch (e) {
      onbildir(hataMetni(e), "hata");
    }
  }

  async function fenerDegistir() {
    try {
      await kameraFenerAyarla(cihaz.kimlik, !fenerAcik);
    } catch (e) {
      onbildir(hataMetni(e), "hata");
    }
  }

  async function mikrofonDegistir() {
    try {
      await kameraMikrofonAyarla(cihaz.kimlik, !mikrofonAcik);
    } catch (e) {
      onbildir(hataMetni(e), "hata");
    }
  }

  async function yakinlastirmaUygula(olay: Event) {
    const hedef = Number((olay.currentTarget as HTMLInputElement).value);
    yakinlastirmaDeger = hedef;
    surukleniyor = false;
    try {
      await kameraYakinlastir(cihaz.kimlik, hedef);
    } catch (e) {
      onbildir(hataMetni(e), "hata");
    }
  }

  async function komutlariKopyala() {
    try {
      await navigator.clipboard.writeText(tr.kamera.surucuEksik.komutlar);
      onbildir(tr.kamera.surucuEksik.kopyalandi);
    } catch (e) {
      onbildir(hataMetni(e), "hata");
    }
  }

  async function surucuDenetle() {
    if (denetleniyor) return;
    denetleniyor = true;
    try {
      const yol = await onsurucuDenetle();
      if (yol) {
        onbildir(tr.kamera.surucuEksik.surucuBulundu);
      } else {
        onbildir(tr.kamera.surucuEksik.surucuHalaYok);
      }
    } catch (e) {
      onbildir(hataMetni(e), "hata");
    } finally {
      denetleniyor = false;
    }
  }
</script>

{#if etkin}
  <!-- K2 (live) & K4 (reconnecting): preview + quick controls + stop + usage hint; settings hidden -->
  <!-- K2 (canlı) ve K4 (yeniden bağlanıyor): önizleme + hızlı denetimler + durdur + ipucu; ayarlar gizli -->
  <div class="onizleme-kutu">
    <canvas
      bind:this={canvasEl}
      class="onizleme-tuval"
      class:soluk={koptu}
      aria-label={tr.kamera.onizlemeEtiketi(cihaz.ad)}
    ></canvas>

    {#if acik && durum}
      <div class="canli-etiket m3-label-m" role="status">
        <span class="canli-nokta" aria-hidden="true"></span>
        <span>{tr.kamera.canliEtiket(durum.ozet)}</span>
      </div>
    {/if}

    {#if basliyor}
      <div class="onizleme-kaplama" aria-live="polite">
        <svg class="m3-donen-yay yay" width="24" height="24" viewBox="0 0 24 24" fill="none" aria-hidden="true">
          <path d="M21 12a9 9 0 1 1-9-9" stroke="currentColor" stroke-width="2" stroke-linecap="round" />
        </svg>
        <span class="m3-body-m">{tr.kamera.baslatiliyor}</span>
      </div>
    {:else if koptu && durum}
      <div class="onizleme-kaplama kopuk" role="status" aria-live="polite">
        <div class="kopuk-baslik m3-title-m">{tr.kamera.baglantiKoptu}</div>
        <div class="kopuk-alt m3-body-s">
          {tr.kamera.yenidenBaglaniyor(durum.deneme ?? 1, durum.maksDeneme ?? 5)}
        </div>
      </div>
    {:else if acik && durum?.onizlemeYok}
      <div class="onizleme-kaplama">
        <span class="m3-body-m">{tr.kamera.onizlemeYok}</span>
      </div>
    {:else if acik && !ilkKareGeldi}
      <div class="onizleme-kaplama">
        <span class="m3-body-m">{tr.kamera.onizlemeBekleniyor}</span>
      </div>
    {/if}
  </div>

  <div class="hizli-denetimler">
    <div class="denetim-dugmeler">
      <IkonDugmesi
        tur="ton"
        ikon="kameraCevir"
        etiket={tr.kamera.cevir}
        devreDisi={basliyor || koptu}
        onclick={cevir}
      />
      <IkonDugmesi
        tur="standart"
        ikon="fener"
        etiket={fenerAcik ? tr.kamera.fenerKapat : tr.kamera.fenerAc}
        etkin={fenerAcik}
        devreDisi={basliyor || koptu}
        onclick={fenerDegistir}
      />
      <IkonDugmesi
        tur="standart"
        ikon={mikrofonAcik ? "mikrofon" : "mikrofonKapali"}
        etiket={mikrofonAcik ? tr.kamera.mikrofonSustur : tr.kamera.mikrofonAc}
        etkin={mikrofonAcik}
        devreDisi={basliyor}
        onclick={mikrofonDegistir}
      />
    </div>

    <div class="yakinlastirma-alan">
      <input
        type="range"
        class="kaydirici"
        min="1"
        max="10"
        step="0.5"
        aria-label={tr.kamera.yakinlastirma}
        disabled={basliyor || koptu}
        value={yakinlastirmaDeger}
        style="--oran: {yakinlastirmaOran}%;"
        oninput={(e) => {
          surukleniyor = true;
          yakinlastirmaDeger = Number(e.currentTarget.value);
        }}
        onpointerup={() => (surukleniyor = false)}
        onpointercancel={() => (surukleniyor = false)}
        onblur={() => (surukleniyor = false)}
        onchange={yakinlastirmaUygula}
      />
      <span class="yakinlastirma-deger m3-body-s">{yakinlastirmaBicimle(yakinlastirmaDeger)}</span>
    </div>
  </div>

  <Dugme tur="ton" genis ikon="kapat" onclick={kamerayiDurdur}>
    {tr.kamera.durdur}
  </Dugme>

  <div class="ipucu-kart m3-body-m">
    {tr.kamera.ipucu}
  </div>
{:else}
  <!-- K3 (missing driver) or K1 (ready) / K3 (sürücü eksik) veya K1 (hazır) -->
  {#if androidEski}
    <div class="surucu-kart" role="region" aria-label={tr.kamera.androidEski.baslik}>
      <h3 class="surucu-baslik m3-title-m">{tr.kamera.androidEski.baslik}</h3>
      <p class="surucu-aciklama m3-body-m">{tr.kamera.androidEski.aciklama(androidSurum ?? "")}</p>
    </div>
  {:else if surucuEksik}
    <div class="surucu-kart" role="region" aria-label={tr.kamera.surucuEksik.baslik}>
      <h3 class="surucu-baslik m3-title-m">{tr.kamera.surucuEksik.baslik}</h3>
      <p class="surucu-aciklama m3-body-m">{tr.kamera.surucuEksik.aciklama}</p>
      <pre class="komut-kutu"><code>{tr.kamera.surucuEksik.komutlar}</code></pre>
      <div class="surucu-eylemler">
        <Dugme tur="dolu" ikon="kopyala" onclick={komutlariKopyala}>
          {tr.kamera.surucuEksik.kopyala}
        </Dugme>
        <Dugme tur="cizgi" ikon="yenile" devreDisi={denetleniyor} onclick={surucuDenetle}>
          {tr.kamera.surucuEksik.yenidenDenetle}
        </Dugme>
      </div>
    </div>
  {:else}
    <Dugme
      tur="dolu"
      genis
      ikon="webKamerasi"
      devreDisi={!hazir || baslatiliyor || !surucuDenetlendi}
      onclick={kamerayiBaslat}
    >
      {tr.kamera.baslat}
    </Dugme>
    <p class="hazir-aciklama m3-body-m">{tr.kamera.aciklama}</p>
  {/if}

  <div class="ayar-bolum">
    <h3 class="bolum-baslik m3-title-s">{tr.kamera.bolumKamera}</h3>
    <div class="ayar-liste">
      <Secici
        etiket={tr.kamera.hangiKamera}
        deger={ayar.yon}
        secenekler={yonSecenekleri}
        onchange={(v) => ayarGuncelle("yon", v)}
      />
      <Secici
        etiket={tr.kamera.cozunurluk}
        deger={ayar.boyut}
        secenekler={boyutSecenekleri}
        onchange={(v) => ayarGuncelle("boyut", v)}
      />
      <Secici
        etiket={tr.kamera.kareHizi}
        deger={ayar.fps}
        secenekler={fpsSecenekleri}
        onchange={(v) => ayarGuncelle("fps", v)}
      />
    </div>
  </div>

  <div class="ayar-bolum">
    <h3 class="bolum-baslik m3-title-s">{tr.kamera.bolumSes}</h3>
    <div class="ayar-liste">
      <Anahtar
        etiket={tr.kamera.telefonMikrofonu}
        acik={ayar.mikrofon}
        onchange={(v) => ayarGuncelle("mikrofon", v)}
      />
      <Anahtar
        etiket={tr.kamera.ekraniKapat}
        acik={ayar.ekraniKapat}
        onchange={(v) => ayarGuncelle("ekraniKapat", v)}
      />
    </div>
  </div>
{/if}

<style>
  .hazir-aciklama {
    margin: 0;
    color: var(--m3-on-surface-variant);
  }

  .surucu-kart {
    padding: 16px;
    border-radius: var(--sekil-l);
    background: var(--m3-tertiary-container);
    color: var(--m3-on-tertiary-container);
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .surucu-baslik {
    margin: 0;
    color: inherit;
  }

  .surucu-aciklama {
    margin: 0;
    color: inherit;
    opacity: 0.92;
  }

  .komut-kutu {
    margin: 0;
    padding: 12px;
    border-radius: var(--sekil-m);
    background: var(--m3-surface-container-lowest);
    color: var(--m3-on-surface);
    font-family: var(--yazi-kod);
    font-size: 12px;
    line-height: 18px;
    overflow-x: auto;
    user-select: text;
  }

  .surucu-eylemler {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }

  .surucu-eylemler :global(.cizgi) {
    color: var(--m3-on-tertiary-container);
    border-color: color-mix(in srgb, var(--m3-on-tertiary-container) 35%, transparent);
  }

  .onizleme-kutu {
    position: relative;
    width: 100%;
    aspect-ratio: 16 / 9;
    border-radius: var(--sekil-m);
    overflow: hidden;
    background: var(--m3-surface-container-lowest);
    flex-shrink: 0;
  }

  .onizleme-tuval {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
    transition: opacity var(--sure-orta) var(--egri-standart);
  }

  .onizleme-tuval.soluk {
    opacity: 0.32;
  }

  .canli-etiket {
    position: absolute;
    top: 10px;
    left: 10px;
    z-index: 2;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 4px 10px;
    border-radius: var(--sekil-s);
    background: var(--onizleme-kaplama);
    color: var(--onizleme-yazi);
    font-variant-numeric: tabular-nums;
  }

  .canli-nokta {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--m3-primary);
    flex-shrink: 0;
  }

  .onizleme-kaplama {
    position: absolute;
    inset: 0;
    z-index: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 8px;
    padding: 16px;
    text-align: center;
    color: var(--m3-on-surface-variant);
  }

  .onizleme-kaplama.kopuk {
    background: var(--onizleme-kaplama-hafif);
    color: var(--m3-on-surface);
  }

  .kopuk-baslik {
    color: inherit;
  }

  .kopuk-alt {
    color: var(--m3-on-surface-variant);
  }

  .yay {
    color: var(--m3-primary);
  }

  .hizli-denetimler {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }

  .denetim-dugmeler {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-shrink: 0;
  }

  .yakinlastirma-alan {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .kaydirici {
    flex: 1;
    min-width: 64px;
    height: 4px;
    margin: 0;
    appearance: none;
    border-radius: var(--sekil-tam);
    background: linear-gradient(
      to right,
      var(--m3-primary) 0%,
      var(--m3-primary) var(--oran),
      var(--m3-outline-variant) var(--oran),
      var(--m3-outline-variant) 100%
    );
    cursor: pointer;
  }

  .kaydirici:disabled {
    opacity: 0.38;
    cursor: not-allowed;
  }

  .kaydirici::-webkit-slider-thumb {
    appearance: none;
    width: 4px;
    height: 20px;
    border-radius: var(--sekil-tam);
    background: var(--m3-primary);
    border: none;
  }

  .kaydirici::-moz-range-thumb {
    width: 4px;
    height: 20px;
    border-radius: var(--sekil-tam);
    background: var(--m3-primary);
    border: none;
  }

  .yakinlastirma-deger {
    color: var(--m3-on-surface-variant);
    font-variant-numeric: tabular-nums;
    min-width: 34px;
    text-align: right;
    flex-shrink: 0;
  }

  .ipucu-kart {
    padding: 12px 14px;
    border-radius: var(--sekil-m);
    background: var(--m3-surface-container-low);
    color: var(--m3-on-surface-variant);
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
</style>
