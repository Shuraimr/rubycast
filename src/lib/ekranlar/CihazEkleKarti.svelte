<script module lang="ts">
  export type EkleSekmesi = "qr" | "kod" | "ip";
</script>

<script lang="ts">
  // Material 3 "Telefon ekle" popover (Figma B): opens beneath the "Cihaz ekle" button.
  // Three tabs via BolumluDugme: QR code (168px white card + numbered steps + waiting spinner),
  // 6-digit pairing code and manual IP address with M3 outlined text fields.
  // Material 3 "Telefon ekle" kartı (Figma B): "Cihaz ekle" düğmesinin altında açılır.
  // BolumluDugme ile üç sekme: QR kod (168px beyaz kutu + numaralı adımlar + bekleme yayı),
  // 6 haneli eşleştirme kodu ve M3 çizgili metin alanlı IP adresi.
  import {
    elleBaglan,
    eslestirKod,
    hataMetni,
    qrBaslat,
    qrDurdur,
    type Cihaz,
    type QrDurumu,
    type QrYaniti,
  } from "../api";
  import { tr } from "../metin/tr";
  import { kalanSureBicimle } from "../zaman";
  import Ikon from "../ikonlar/Ikon.svelte";
  import Kart from "../bilesenler/Kart.svelte";
  import Dugme from "../bilesenler/Dugme.svelte";
  import BolumluDugme from "../bilesenler/BolumluDugme.svelte";
  import KodGirdisi from "../bilesenler/KodGirdisi.svelte";
  import MetinAlani from "../bilesenler/MetinAlani.svelte";
  import Secici from "../bilesenler/Secici.svelte";

  interface Props {
    acik: boolean;
    tetik: HTMLElement | null;
    sekme: EkleSekmesi;
    cihazlar: Cihaz[];
    qrDurum: QrDurumu | null;
    kapat: () => void;
    onsekmeDegis: (sekme: EkleSekmesi) => void;
    ontamam: (kimlik: string, mesaj: string) => void;
  }

  let { acik, tetik, sekme, cihazlar, qrDurum, kapat, onsekmeDegis, ontamam }: Props = $props();

  const sekmeSecenekleri: readonly { deger: EkleSekmesi; etiket: string }[] = [
    { deger: "qr", etiket: tr.cihazEkle.sekmeQr },
    { deger: "kod", etiket: tr.cihazEkle.sekmeKod },
    { deger: "ip", etiket: tr.cihazEkle.sekmeIp },
  ];

  // QR state / QR durumu
  let qr = $state<QrYaniti | null>(null);
  let qrYukleniyor = $state(false);
  let qrHata = $state<string | null>(null);
  let kalanMs = $state(0);

  // Code tab state / Eşleştirme kodu sekmesi durumu
  let seciliKodKimlik = $state<string | null>(null);
  let kod = $state("");
  let kodGonderiliyor = $state(false);
  let kodHata = $state<string | null>(null);

  // IP tab state / IP sekmesi durumu
  let ipAdres = $state("");
  let ipGonderiliyor = $state(false);
  let ipHata = $state<string | null>(null);
  let ipInputEl = $state<HTMLInputElement | null>(null);

  const eslesecekler = $derived(
    cihazlar.filter((c) => c.durum === "eslestirmeBekliyor" || c.durum === "eslesmemis"),
  );

  const seciliKodCihaz = $derived(
    eslesecekler.find((c) => c.kimlik === seciliKodKimlik) ?? eslesecekler[0] ?? null,
  );

  const eslesecekSecenekler = $derived(
    eslesecekler.map((c) => ({ deger: c.kimlik, etiket: c.ad })),
  );

  async function yeniQrAl() {
    qrYukleniyor = true;
    qrHata = null;
    try {
      const yanit = await qrBaslat();
      qr = yanit;
      kalanMs = Math.max(0, yanit.bitis - Date.now());
    } catch (e) {
      qrHata = hataMetni(e);
    } finally {
      qrYukleniyor = false;
    }
  }

  // Start/stop QR session automatically as the card opens/closes or switches tabs.
  // Kart açılıp kapandıkça ya da sekme değiştikçe QR oturumunu otomatik başlat/durdur.
  $effect(() => {
    if (acik && sekme === "qr") {
      yeniQrAl();
      return () => {
        qrDurdur().catch(() => {});
        qr = null;
      };
    }
  });

  // Auto-renew QR before expiry ONLY while QR tab is visible (zero timers when idle).
  // Süre dolmadan QR'ı yenile; zamanlayıcı YALNIZCA QR sekmesi açıkken çalışır (boşta zamanlayıcı yok).
  $effect(() => {
    if (!acik || sekme !== "qr" || !qr) return;
    const bitis = qr.bitis;
    const guncelle = () => {
      const kalan = bitis - Date.now();
      kalanMs = Math.max(0, kalan);
      if (kalan <= 0 && (!qrDurum || qrDurum.asama === "bekliyor")) {
        yeniQrAl();
      }
    };
    guncelle();
    const id = window.setInterval(guncelle, 1000);
    return () => window.clearInterval(id);
  });

  // Reset tab errors when opening and focus IP input when IP tab is shown.
  // Kart açıldığında geçici hata/kodları sıfırla, IP sekmesinde alana odaklan.
  $effect(() => {
    if (!acik) {
      kod = "";
      kodHata = null;
      ipHata = null;
      return;
    }
    if (sekme === "ip") {
      requestAnimationFrame(() => ipInputEl?.focus());
    }
  });

  const qrDurumMetni = $derived.by(() => {
    if (qrHata) return qrHata;
    switch (qrDurum?.asama) {
      case "eslestiriliyor":
        return tr.cihazEkle.qrEslestiriliyor;
      case "baglaniyor":
        return tr.cihazEkle.qrBaglaniyor;
      case "tamam":
        return tr.cihazEkle.qrTamam;
      case "hata":
        return hataMetni({ kod: qrDurum.kod, mesaj: qrDurum.mesaj });
      default:
        return tr.cihazEkle.qrBekliyor;
    }
  });

  const qrHatali = $derived(Boolean(qrHata) || qrDurum?.asama === "hata");
  const qrSuruyor = $derived(!qrHatali && qrDurum?.asama !== "tamam");

  async function kodlaEslestir() {
    if (!seciliKodCihaz || kod.length !== 6 || !seciliKodCihaz.eslestirmePortu || kodGonderiliyor) return;
    kodGonderiliyor = true;
    kodHata = null;
    try {
      const kimlik = await eslestirKod(seciliKodCihaz.kimlik, kod);
      ontamam(kimlik, tr.bildirim.eslestirildi);
    } catch (e) {
      kodHata = hataMetni(e);
    } finally {
      kodGonderiliyor = false;
    }
  }

  async function ipIleBaglan(olay: SubmitEvent) {
    olay.preventDefault();
    const temiz = ipAdres.trim();
    if (!temiz || ipGonderiliyor) return;
    ipGonderiliyor = true;
    ipHata = null;
    try {
      const kimlik = await elleBaglan(temiz);
      ipAdres = "";
      ontamam(kimlik, tr.bildirim.baglandi);
    } catch (e) {
      ipHata = hataMetni(e);
    } finally {
      ipGonderiliyor = false;
    }
  }
</script>

<Kart {acik} {tetik} genislik={424} etiket={tr.cihazEkle.baslik} {kapat}>
  <div class="kart-ic">
    <h2 class="baslik m3-title-m">{tr.cihazEkle.baslik}</h2>

    <BolumluDugme
      secenekler={sekmeSecenekleri}
      deger={sekme}
      etiket={tr.cihazEkle.baslik}
      rol="tablist"
      onchange={onsekmeDegis}
    />

    {#if sekme === "qr"}
      <div class="qr-satir">
        <div class="qr-kutu">
          {#if qr}
            <div class="qr-svg" aria-label={tr.cihazEkle.sekmeQr}>
              {@html qr.svg}
            </div>
          {:else if qrYukleniyor}
            <span class="qr-yer-tutucu m3-body-m">…</span>
          {/if}
        </div>

        <div class="qr-sag">
          <ol class="qr-adimlar m3-body-m">
            {#each tr.cihazEkle.qrAdimlar as adim, i (i)}
              <li>{i + 1}. {adim}</li>
            {/each}
          </ol>

          <div
            class="qr-durum m3-label-l"
            class:hata={qrHatali}
            title={qrSuruyor && kalanMs > 0 ? tr.cihazEkle.qrKalanSure(kalanSureBicimle(kalanMs)) : undefined}
          >
            {#if qrSuruyor}
              <!-- Active work-in-progress spinner while listening for phone QR scan.
                   Telefonun QR kodu taramasını beklerken dönen iş sürüyor göstergesi. -->
              <svg class="m3-donen-yay" width="16" height="16" viewBox="0 0 16 16" fill="none" aria-hidden="true">
                <path
                  d="M14 8a6 6 0 1 1-6-6"
                  stroke="currentColor"
                  stroke-width="1.75"
                  stroke-linecap="round"
                />
              </svg>
            {/if}
            <span>{qrDurumMetni}</span>
          </div>

          {#if qrHatali}
            <div>
              <Dugme tur="metin" onclick={yeniQrAl}>{tr.cihazEkle.qrYenile}</Dugme>
            </div>
          {/if}
        </div>
      </div>
    {:else if sekme === "kod"}
      <div class="kod-bolum">
        {#if eslesecekler.length === 0}
          <div class="bos-bilgi">
            <div class="bos-baslik m3-title-s">{tr.cihazEkle.kodCihazYokBaslik}</div>
            <p class="bos-aciklama m3-body-m">{tr.cihazEkle.kodCihazYokAciklama}</p>
          </div>
        {:else if seciliKodCihaz}
          {#if eslesecekler.length > 1}
            <Secici
              gorunum="alan"
              etiket={tr.cihazEkle.kodCihazSec}
              deger={seciliKodCihaz.kimlik}
              secenekler={eslesecekSecenekler}
              onchange={(kimlik) => {
                seciliKodKimlik = kimlik;
                kodHata = null;
              }}
            />
          {/if}

          <p class="aciklama m3-body-m">{tr.eslestirme.aciklama}</p>

          <KodGirdisi
            deger={kod}
            devreDisi={kodGonderiliyor}
            onchange={(v) => {
              kod = v;
              kodHata = null;
            }}
            onenter={kodlaEslestir}
          />

          {#if seciliKodCihaz.eslestirmePortu}
            <div class="port-durum bulundu m3-body-s">
              <Ikon ad="tamam" boyut={16} />
              <span>{tr.eslestirme.portBulundu(seciliKodCihaz.eslestirmePortu)}</span>
            </div>
          {:else}
            <div class="durum-serit m3-body-s">{tr.eslestirme.portBekleniyor}</div>
          {/if}

          {#if kodHata}
            <div class="hata-satir m3-body-s">{kodHata}</div>
          {/if}

          <div class="kart-eylemler">
            <Dugme tur="metin" onclick={kapat}>{tr.eylem.vazgec}</Dugme>
            <Dugme
              tur={kod.length === 6 && seciliKodCihaz.eslestirmePortu ? "dolu" : "ton"}
              ikon="anahtar"
              devreDisi={kod.length !== 6 || !seciliKodCihaz.eslestirmePortu || kodGonderiliyor}
              onclick={kodlaEslestir}
            >
              {tr.eylem.eslestir}
            </Dugme>
          </div>
        {/if}
      </div>
    {:else}
      <form class="ip-bolum" onsubmit={ipIleBaglan}>
        <p class="aciklama m3-body-m">{tr.cihazEkle.ipAciklama}</p>
        <MetinAlani
          bind:el={ipInputEl}
          etiket={tr.cihazEkle.ipEtiket}
          yerTutucu={tr.cihazEkle.ipYerTutucu}
          kodTipi
          devreDisi={ipGonderiliyor}
          hata={ipHata}
          bind:deger={ipAdres}
          oninput={() => (ipHata = null)}
        />
        <div class="kart-eylemler">
          <Dugme tur="metin" onclick={kapat}>{tr.eylem.vazgec}</Dugme>
          <Dugme tur="dolu" tip="submit" ikon="baglanti" devreDisi={!ipAdres.trim() || ipGonderiliyor}>
            {tr.eylem.baglan}
          </Dugme>
        </div>
      </form>
    {/if}
  </div>
</Kart>

<style>
  .kart-ic {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .baslik {
    margin: 0;
    color: var(--m3-on-surface);
  }

  .qr-satir {
    display: flex;
    align-items: flex-start;
    gap: 16px;
  }

  /* White quiet zone is required in both themes so phone cameras can reliably scan the QR code.
   * Telefon kamerasının QR kodu güvenilir okuyabilmesi için her iki temada da beyaz zemin gerekir. */
  .qr-kutu {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 168px;
    height: 168px;
    padding: 10px;
    border-radius: var(--sekil-m);
    background: var(--qr-zemin);
    flex-shrink: 0;
  }

  .qr-svg :global(svg) {
    display: block;
    width: 148px;
    height: 148px;
  }

  .qr-yer-tutucu {
    color: var(--m3-outline);
  }

  .qr-sag {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .qr-adimlar {
    margin: 0;
    padding: 0;
    list-style: none;
    display: flex;
    flex-direction: column;
    gap: 8px;
    color: var(--m3-on-surface-variant);
  }

  .qr-durum {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    color: var(--m3-primary);
    padding-top: 2px;
  }

  .qr-durum.hata {
    color: var(--m3-error);
  }

  .kod-bolum,
  .ip-bolum {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .bos-bilgi {
    padding: 12px;
    border-radius: var(--sekil-m);
    background: var(--m3-surface-container);
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .bos-baslik {
    color: var(--m3-on-surface);
  }

  .bos-aciklama,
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

  .durum-serit {
    padding: 10px 12px;
    border-radius: var(--sekil-s);
    background: var(--m3-surface-container);
    color: var(--m3-on-surface-variant);
    text-align: center;
  }

  .hata-satir {
    color: var(--m3-error);
  }

  .kart-eylemler {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 8px;
  }
</style>
