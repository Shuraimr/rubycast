<script lang="ts">
  // Right-hand Material 3 inspector pane (400px, surface-container, 16px radius, 16px padding/gap):
  // Headline S name + "Üretici · Android N · USB|Wi-Fi" (no phone thumbnail or status chip — those live in the list),
  // two-segment ModSecimi ("Ekranı yansıt" | "Kamera olarak kullan"), then either A1 screen mirroring or K1–K4 webcam mode.
  //
  // Sağ Material 3 ayrıntı bölmesi (400px, surface-container, 16px köşe, 16px dolgu/aralık):
  // Headline S ad + "Üretici · Android N · USB|Wi-Fi" (telefon küçük resmi ve durum çipi listede olduğu için burada yok),
  // iki bölümlü ModSecimi ("Ekranı yansıt" | "Kamera olarak kullan"), altında A1 ekran yansıtma veya K1–K4 kamera kipi.
  import type { Cihaz, CihazBilgisi, KameraDurumu, Profil } from "../api";
  import { tr } from "../metin/tr";
  import Dugme from "../bilesenler/Dugme.svelte";
  import Anahtar from "../bilesenler/Anahtar.svelte";
  import Secici from "../bilesenler/Secici.svelte";
  import ModSecimi from "../bilesenler/ModSecimi.svelte";
  import KisayolSecimi from "../bilesenler/KisayolSecimi.svelte";
  import KameraBolmesi from "./KameraBolmesi.svelte";

  interface Props {
    cihaz: Cihaz;
    bilgi: CihazBilgisi | null;
    bilgiYukleniyor: boolean;
    profil: Profil;
    kameraDurumu: KameraDurumu | null;
    kameraSurucuYolu: string | null;
    kameraSurucuDenetlendi: boolean;
    onprofilDegis: (yeni: Profil) => void;
    onyansit: () => void;
    ongoruntuAc: () => void;
    oneslestir: (tetik: HTMLElement | null) => void;
    onbaglan: () => void;
    onkameraSurucuDenetle: () => Promise<string | null>;
    onbildir: (metin: string, tur?: "bilgi" | "hata") => void;
    /** Narrow window: full width, with a "back to devices" button on top. / Dar pencere: tam genişlik, üstte "cihazlara dön". */
    dar?: boolean;
    ongeri?: () => void;
  }

  let {
    cihaz,
    bilgi,
    bilgiYukleniyor,
    profil,
    kameraDurumu,
    kameraSurucuYolu,
    kameraSurucuDenetlendi,
    onprofilDegis,
    onyansit,
    ongoruntuAc,
    oneslestir,
    onbaglan,
    onkameraSurucuDenetle,
    onbildir,
    dar = false,
    ongeri,
  }: Props = $props();

  let eslestirDugme = $state<HTMLButtonElement | null>(null);

  const yansitiliyor = $derived(cihaz.durum === "yansitiliyor");
  const kamerada = $derived(cihaz.durum === "kamerada");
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

  // Header subtitle: "Üretici · Android N · USB|Wi-Fi" (matches A1 / K1 mockups).
  // Başlık alt satırı: "Üretici · Android N · USB|Wi-Fi" (A1 / K1 tasarımlarıyla aynı).
  const altBilgi = $derived.by(() => {
    const baglanti = cihaz.baglanti === "usb" ? tr.baglanti.usb : tr.baglanti.wifi;
    const parcalar: string[] = [];
    if (bilgi?.uretici) {
      const marka = bilgi.uretici.trim();
      if (marka) parcalar.push(marka.charAt(0).toUpperCase() + marka.slice(1));
    }
    if (bilgi?.android) {
      parcalar.push(tr.panel.androidSurum(bilgi.android));
    }
    if (parcalar.length > 0) {
      parcalar.push(baglanti);
      return parcalar.join(" · ");
    }
    if (bilgiYukleniyor) return tr.panel.bilgiYukleniyor;
    if (cihaz.baglanti === "usb") return `${baglanti} · ${cihaz.kimlik}`;
    return cihaz.adres ? `${cihaz.adres} · ${baglanti}` : baglanti;
  });

  const durumNotu = $derived.by(() => {
    if (cihaz.durum === "yetkisiz") return tr.panel.yetkisizNotu;
    if (cihaz.durum === "eslesmemis" || cihaz.durum === "eslestirmeBekliyor") return tr.panel.eslesmemisNotu;
    if (cihaz.durum === "ulasilamiyor") return tr.panel.ulasilamiyorNotu;
    return "";
  });

  function profilGuncelle<K extends keyof Profil>(anahtar: K, deger: Profil[K]) {
    onprofilDegis({ ...profil, [anahtar]: deger });
  }
</script>

<aside class="panel" class:dar aria-label={cihaz.ad}>
  {#if dar && ongeri}
    <!-- Back to the list (N2); Escape does the same from App.svelte. / Listeye dön (N2); Escape de App.svelte'ten aynısını yapar. -->
    <div class="geri-satir">
      <Dugme tur="metin" ikon="solOk" onclick={ongeri}>{tr.ustCubuk.cihazlaraDon}</Dugme>
    </div>
  {/if}
  <div class="baslik">
    <h2 class="cihaz-ad m3-headline-s">{cihaz.ad}</h2>
    <div class="meta-satir m3-body-m">{altBilgi}</div>
    {#if durumNotu}
      <div class="meta-satir m3-body-s">{durumNotu}</div>
    {/if}
  </div>

  <ModSecimi mod={profil.mod} onchange={(yeni) => profilGuncelle("mod", yeni)} />

  {#if profil.mod === "kamera"}
    <KameraBolmesi
      {cihaz}
      ayar={profil.kamera}
      durum={kameraDurumu}
      surucuYolu={kameraSurucuYolu}
      surucuDenetlendi={kameraSurucuDenetlendi}
      androidSurum={bilgi?.android ?? null}
      onayarDegis={(yeni) => profilGuncelle("kamera", yeni)}
      onsurucuDenetle={onkameraSurucuDenetle}
      {onbildir}
    />
  {:else}
    <div class="ana-eylemler">
      {#if yansitiliyor}
        <Dugme tur="dolu" genis ikon="oynat" onclick={ongoruntuAc}>
          {tr.eylem.goruntuyeDon}
        </Dugme>
      {:else if kamerada}
        <Dugme tur="dolu" genis ikon="oynat" devreDisi>
          {tr.eylem.yansit}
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
      </div>
    </div>

    <div class="ayar-bolum">
      <h3 class="bolum-baslik m3-title-s">{tr.panel.davranis}</h3>
      <div class="ayar-liste">
        <!-- Optional window wrap; takes effect immediately, even while mirroring. -->
        <!-- İsteğe bağlı pencere sarma; yansıtma sürerken bile hemen etkili olur. -->
        <Anahtar
          etiket={tr.panel.pencereyiSigdir}
          acik={profil.pencereyiSigdir}
          onchange={(v) => profilGuncelle("pencereyiSigdir", v)}
        />
        <p class="ipucu m3-body-s">{tr.panel.pencereyiSigdirIpucu}</p>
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
        <!-- Why a hint: pressing the phone's power button while its screen is "off" puts it to sleep and freezes the picture. -->
        <!-- Neden ipucu: ekranı "kapalı" telefonun güç tuşuna basmak onu uyutur ve görüntüyü dondurur. -->
        <p class="ipucu m3-body-s">{tr.panel.ekraniKapatIpucu}</p>
        <Anahtar
          etiket={tr.panel.uyanikTut}
          acik={profil.uyanikTut}
          onchange={(v) => profilGuncelle("uyanikTut", v)}
        />
        <!-- Applies only at the next mirror start (scrcpy server parameter). / Yalnızca sonraki yansıtma başlangıcında geçerli. -->
        <p class="ipucu m3-body-s">{tr.panel.uyanikTutIpucu}</p>
        <KisayolSecimi deger={profil.kisayolTusu} onchange={(v) => profilGuncelle("kisayolTusu", v)} />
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
  {/if}
</aside>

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
    overflow-x: hidden;
    min-height: 0;
  }

  /* Narrow window: the pane takes the whole row instead of 400px beside the list.
     Dar pencere: bölme, listenin yanında 400px yerine bütün satırı kaplar. */
  .panel.dar {
    width: 100%;
    flex: 1;
    min-width: 0;
    border-radius: var(--sekil-m);
    padding: 8px 12px 16px;
  }

  .geri-satir {
    /* Pull the text button's own 24px padding back so its label lines up with the heading. */
    /* Metin düğmesinin kendi 24px dolgusunu geri çek ki etiket başlıkla hizalansın. */
    margin-left: -12px;
  }

  .baslik {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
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
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .ana-eylemler {
    display: flex;
    align-items: center;
    gap: 8px;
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

  .ipucu {
    margin: -4px 0 4px;
    color: var(--m3-on-surface-variant);
  }

  .klavye-satir {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 4px 12px;
    min-height: 48px;
    flex-wrap: wrap;
  }

  .klavye-satir-etiket {
    color: var(--m3-on-surface);
  }
</style>
