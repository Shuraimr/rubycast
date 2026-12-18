/**
 * WebCodecs `VideoDecoder` pipeline for H.264 Annex B packets streamed from Rust over `tauri::ipc::Channel`.
 * Renders decoded `VideoFrame`s onto an HTML `<canvas>` inside `requestAnimationFrame`, closes frames
 * immediately, drops delta frames when the decode queue grows (> 3), and recovers once on decoder error.
 *
 * Rust'tan `tauri::ipc::Channel` üzerinden akan H.264 Annex B paketleri için WebCodecs `VideoDecoder` hattı.
 * Çözülen `VideoFrame`'leri `requestAnimationFrame` içinde `<canvas>`'a çizer, kareleri hemen kapatır,
 * çözücü kuyruğu büyüyünce (> 3) delta karelerini atlar ve çözücü hatasında bir kez kendini yeniler.
 */

export const IPC_TUR_OTURUM = 1;
export const IPC_TUR_KARE = 2;
export const IPC_BAYRAK_ANAHTAR = 1;
export const IPC_BAYRAK_ANAHTAR_BEKLE = 2;

export type IpcPaketi =
  | { tur: "oturum"; genislik: number; yukseklik: number }
  | { tur: "kare"; anahtar: boolean; anahtarBekle: boolean; ptsUs: number; veri: Uint8Array<ArrayBuffer> };

/**
 * Parses a raw binary packet sent by `src-tauri/src/akis.rs` over `Channel<ArrayBuffer>`.
 * `src-tauri/src/akis.rs` tarafından `Channel<ArrayBuffer>` ile gönderilen ham ikili paketi ayrıştırır.
 */
export function ipcPaketiAyristir(tampon: ArrayBuffer): IpcPaketi | null {
  if (tampon.byteLength < 16) return null;
  const gorunum = new DataView(tampon);
  const tur = gorunum.getUint8(0);
  if (tur === IPC_TUR_OTURUM) {
    const genislik = gorunum.getUint32(4, false);
    const yukseklik = gorunum.getUint32(8, false);
    if (genislik === 0 || yukseklik === 0) return null;
    return { tur: "oturum", genislik, yukseklik };
  }
  if (tur === IPC_TUR_KARE) {
    const bayrak = gorunum.getUint8(1);
    const ptsUst = gorunum.getUint32(8, false);
    const ptsAlt = gorunum.getUint32(12, false);
    const ptsUs = ptsUst * 0x1_0000_0000 + ptsAlt;
    return {
      tur: "kare",
      anahtar: (bayrak & IPC_BAYRAK_ANAHTAR) !== 0,
      anahtarBekle: (bayrak & IPC_BAYRAK_ANAHTAR_BEKLE) !== 0,
      ptsUs,
      veri: new Uint8Array(tampon, 16),
    };
  }
  return null;
}

/**
 * Extracts `"avc1.PPCCLL"` from the first H.264 SPS NAL unit (type 7) inside an Annex B byte buffer.
 * Why: WebCodecs requires the exact profile/constraint/level string when decoding Annex B without an AVCC
 * `description` box; falling back to `avc1.640033` (High Profile Level 5.1) works on WebKitGTK 2.54.
 *
 * Bir Annex B bayt tamponundaki ilk H.264 SPS NAL biriminden (tür 7) `"avc1.PPCCLL"` dizgisini çıkarır.
 * Neden: WebCodecs, AVCC `description` kutusu olmadan Annex B çözerken tam profil/kısıt/düzey dizgisini ister;
 * bulunamazsa WebKitGTK 2.54'te doğrulanan `avc1.640033` (High Profile Level 5.1) yedeğine düşer.
 */
export function spsKodekMetni(veri: Uint8Array): string {
  const n = veri.length;
  for (let i = 0; i + 6 < n; i++) {
    let nalBas = -1;
    if (veri[i] === 0 && veri[i + 1] === 0 && veri[i + 2] === 1) {
      nalBas = i + 3;
    } else if (veri[i] === 0 && veri[i + 1] === 0 && veri[i + 2] === 0 && veri[i + 3] === 1) {
      nalBas = i + 4;
    }
    if (nalBas !== -1 && nalBas + 3 < n) {
      const nalTuru = veri[nalBas] & 0x1f;
      if (nalTuru === 7) {
        const pp = veri[nalBas + 1].toString(16).padStart(2, "0").toUpperCase();
        const cc = veri[nalBas + 2].toString(16).padStart(2, "0").toUpperCase();
        const ll = veri[nalBas + 3].toString(16).padStart(2, "0").toUpperCase();
        return `avc1.${pp}${cc}${ll}`;
      }
      i = nalBas;
    }
  }
  return "avc1.640033";
}

/**
 * Splits an Annex B buffer into NAL units (3- and 4-byte start codes). Returned units are views, not copies,
 * and exclude the start code and any trailing zero bytes that belong to the next 4-byte start code.
 *
 * Bir Annex B tamponunu NAL birimlerine böler (3 ve 4 baytlık başlangıç kodları). Dönen birimler kopya değil
 * görünümdür; başlangıç kodunu ve sonraki 4 baytlık başlangıç kodunun baştaki sıfırlarını içermez.
 */
export function annexBNalAyir(veri: Uint8Array): Uint8Array[] {
  const nallar: Uint8Array[] = [];
  const n = veri.length;
  let bas = -1;
  let i = 0;
  while (i + 2 < n) {
    if (veri[i] === 0 && veri[i + 1] === 0 && veri[i + 2] === 1) {
      if (bas !== -1) nallar.push(nalKirp(veri, bas, i));
      bas = i + 3;
      i += 3;
    } else {
      i += 1;
    }
  }
  if (bas !== -1) nallar.push(nalKirp(veri, bas, n));
  return nallar.filter((nal) => nal.length > 0);
}

// Trims trailing zero bytes (they belong to the next start code or are trailing_zero_8bits).
// Sondaki sıfır baytlarını kırpar (sonraki başlangıç kodunun parçasıdır ya da trailing_zero_8bits'tir).
function nalKirp(veri: Uint8Array, bas: number, son: number): Uint8Array {
  while (son > bas && veri[son - 1] === 0) son -= 1;
  return veri.subarray(bas, son);
}

/**
 * Builds an `AVCDecoderConfigurationRecord` (avcC) from SPS and PPS NAL units: version 1, profile/compat/level
 * copied from the first SPS, 4-byte NAL length prefix, then every SPS and PPS with 16-bit lengths.
 *
 * SPS ve PPS NAL birimlerinden `AVCDecoderConfigurationRecord` (avcC) üretir: sürüm 1, profil/uyumluluk/seviye
 * ilk SPS'ten, 4 baytlık NAL uzunluk öneki, ardından 16 bit uzunluklu tüm SPS ve PPS'ler.
 */
export function avccUret(spsler: Uint8Array[], ppsler: Uint8Array[]): Uint8Array | null {
  if (spsler.length === 0 || ppsler.length === 0) return null;
  if (spsler.some((x) => x.length < 4) || spsler.length > 31 || ppsler.length > 255) return null;
  let boyut = 6;
  for (const x of spsler) boyut += 2 + x.length;
  boyut += 1;
  for (const x of ppsler) boyut += 2 + x.length;
  const cikti = new Uint8Array(boyut);
  let k = 0;
  cikti[k++] = 1; // configurationVersion
  cikti[k++] = spsler[0][1]; // AVCProfileIndication
  cikti[k++] = spsler[0][2]; // profile_compatibility
  cikti[k++] = spsler[0][3]; // AVCLevelIndication
  cikti[k++] = 0xff; // 6 reserved bits + lengthSizeMinusOne = 3 (4-byte lengths)
  cikti[k++] = 0xe0 | spsler.length; // 3 reserved bits + numOfSequenceParameterSets
  for (const x of spsler) {
    cikti[k++] = (x.length >> 8) & 0xff;
    cikti[k++] = x.length & 0xff;
    cikti.set(x, k);
    k += x.length;
  }
  cikti[k++] = ppsler.length;
  for (const x of ppsler) {
    cikti[k++] = (x.length >> 8) & 0xff;
    cikti[k++] = x.length & 0xff;
    cikti.set(x, k);
    k += x.length;
  }
  return cikti;
}

/**
 * Joins NAL units into AVC format: each NAL gets a 4-byte big-endian length in front (no start codes).
 * NAL birimlerini AVC biçiminde birleştirir: her NAL'ın önüne 4 baytlık büyük-sonlu uzunluk gelir.
 */
export function nalleriAvcYap(nallar: Uint8Array[]): Uint8Array<ArrayBuffer> {
  let boyut = 0;
  for (const x of nallar) boyut += 4 + x.length;
  const cikti = new Uint8Array(boyut);
  const gorunum = new DataView(cikti.buffer);
  let k = 0;
  for (const x of nallar) {
    gorunum.setUint32(k, x.length, false);
    cikti.set(x, k + 4);
    k += 4 + x.length;
  }
  return cikti;
}

function baytlarEsit(a: Uint8Array | null, b: Uint8Array | null): boolean {
  if (!a || !b || a.length !== b.length) return false;
  for (let i = 0; i < a.length; i++) if (a[i] !== b[i]) return false;
  return true;
}

export interface HazirPaket {
  /** avcC found in this packet, or null if it carried no SPS+PPS. / Bu pakette bulunan avcC; SPS+PPS yoksa null. */
  avcc: Uint8Array | null;
  /** `avc1.PPCCLL` of the first SPS, or null. / İlk SPS'in `avc1.PPCCLL` dizgisi; yoksa null. */
  codec: string | null;
  /** Packet data in AVC format (SPS/PPS removed). / AVC biçiminde paket verisi (SPS/PPS çıkarılmış). */
  veri: Uint8Array<ArrayBuffer>;
}

/**
 * Converts one Annex B packet: collects SPS/PPS into an avcC and re-frames the remaining NALs as AVC.
 * Bir Annex B paketini çevirir: SPS/PPS'i avcC'ye toplar, kalan NAL'ları AVC olarak yeniden çerçeveler.
 */
export function paketiHazirla(veri: Uint8Array): HazirPaket {
  const spsler: Uint8Array[] = [];
  const ppsler: Uint8Array[] = [];
  const digerleri: Uint8Array[] = [];
  for (const nal of annexBNalAyir(veri)) {
    const tur = nal[0] & 0x1f;
    if (tur === 7) spsler.push(nal);
    else if (tur === 8) ppsler.push(nal);
    else digerleri.push(nal);
  }
  const avcc = avccUret(spsler, ppsler);
  const codec = avcc
    ? "avc1." +
      [spsler[0][1], spsler[0][2], spsler[0][3]]
        .map((b) => b.toString(16).padStart(2, "0").toUpperCase())
        .join("")
    : null;
  return { avcc, codec, veri: nalleriAvcYap(digerleri) };
}

export interface VideoCozucuDinleyiciler {
  onBoyut?: (genislik: number, yukseklik: number) => void;
  onFps?: (fps: number) => void;
  onIlkKare?: () => void;
  onHata?: () => void;
}

export class VideoCozucu {
  private canvas: HTMLCanvasElement;
  private ctx: CanvasRenderingContext2D | null;
  private dinleyiciler: VideoCozucuDinleyiciler;
  private cozucu: VideoDecoder | null = null;
  private yapilandirildi = false;
  // Last avcC the decoder was configured with; reused when a keyframe carries no SPS/PPS.
  // Çözücünün son yapılandırıldığı avcC; anahtar karede SPS/PPS yoksa yeniden kullanılır.
  private avcc: Uint8Array | null = null;
  private anahtarBekleniyor = true;
  private yenidenKurmaSayisi = 0;
  private kapandi = false;
  private ilkKareGeldi = false;

  private genislik = 0;
  private yukseklik = 0;

  private bekleyenKare: VideoFrame | null = null;
  private rafId: number | null = null;

  private cizilenKareSayisi = 0;
  private sonFpsZamani = performance.now();

  constructor(canvas: HTMLCanvasElement, dinleyiciler: VideoCozucuDinleyiciler) {
    this.canvas = canvas;
    this.ctx = canvas.getContext("2d", { alpha: false });
    this.dinleyiciler = dinleyiciler;

    if (typeof VideoDecoder === "undefined" || typeof EncodedVideoChunk === "undefined") {
      this.dinleyiciler.onHata?.();
      return;
    }
    this.cozucuOlustur();
  }

  private cozucuOlustur() {
    if (this.kapandi) return;
    if (this.cozucu && this.cozucu.state !== "closed") {
      try {
        this.cozucu.close();
      } catch {
        // ignore close errors / kapatma hatalarını yok say
      }
    }
    this.yapilandirildi = false;
    this.avcc = null;
    this.anahtarBekleniyor = true;

    try {
      this.cozucu = new VideoDecoder({
        output: (kare) => this.kareAlindi(kare),
        error: () => this.cozucuHatasi(),
      });
    } catch {
      this.cozucu = null;
      this.dinleyiciler.onHata?.();
    }
  }

  private cozucuHatasi() {
    if (this.kapandi) return;
    // Recover once by rebuilding the decoder; if it fails a second time, surface the fallback UI.
    // Bir kez çözücüyü yeniden kurarak kurtar; ikinci kez bozulursa yedek arayüzü göster.
    if (this.yenidenKurmaSayisi < 1) {
      this.yenidenKurmaSayisi += 1;
      this.cozucuOlustur();
      return;
    }
    this.cozucu = null;
    this.dinleyiciler.onHata?.();
  }

  /** Feeds one raw `ArrayBuffer` received from the Tauri IPC channel into the decoder.
   *  Tauri IPC kanalından gelen ham bir `ArrayBuffer` paketini çözücüye besler. */
  paketIsle(tampon: ArrayBuffer) {
    if (this.kapandi) return;
    const paket = ipcPaketiAyristir(tampon);
    if (!paket) return;

    if (paket.tur === "oturum") {
      this.genislik = paket.genislik;
      this.yukseklik = paket.yukseklik;
      this.dinleyiciler.onBoyut?.(paket.genislik, paket.yukseklik);

      if (this.cozucu && this.cozucu.state !== "closed") {
        try {
          this.cozucu.reset();
        } catch {
          this.cozucuOlustur();
        }
      }
      this.yapilandirildi = false;
      this.avcc = null;
      this.anahtarBekleniyor = true;
      return;
    }

    if (!this.cozucu || this.cozucu.state === "closed") return;

    // Backpressure: if the decoder queue grows beyond 3 frames, drop delta frames until the next keyframe
    // so latency stays tight instead of accumulating seconds of lag.
    // Geri basınç: çözücü kuyruğu 3 kareyi geçerse sonraki anahtar kareye kadar delta karelerini atla ki
    // gecikme birikmesin.
    if (!paket.anahtar) {
      if (this.anahtarBekleniyor || !this.yapilandirildi) return;
      if (this.cozucu.decodeQueueSize > 3) {
        this.anahtarBekleniyor = true;
        return;
      }
    }

    // Convert Annex B to AVC and pull SPS/PPS out into an avcC record.
    // Annex B'yi AVC'ye çevir, SPS/PPS'i avcC kaydına çıkar.
    const hazir = paketiHazirla(paket.veri);

    if (paket.anahtar) {
      const yeniAvcc = hazir.avcc ?? this.avcc;
      // No SPS/PPS seen yet: the decoder cannot be configured, wait for a keyframe that has them.
      // Henüz SPS/PPS görülmedi: çözücü yapılandırılamaz, onlara sahip bir anahtar kareyi bekle.
      if (!yeniAvcc) return;
      const degisti = !baytlarEsit(hazir.avcc, this.avcc) && hazir.avcc !== null;
      if (!this.yapilandirildi || this.cozucu.state === "unconfigured" || degisti) {
        const codec = hazir.codec ?? "avc1.640033";
        try {
          // `description` (avcC) is given on purpose: the spec path that works on every WebKitGTK. Older
          // versions treat a description-less stream as AVC and h264parse then fails with "no codec_data".
          // `description` (avcC) bilerek verilir: her WebKitGTK'de çalışan spesifikasyon yolu budur. Eski
          // sürümler description'sız akışı AVC sanır ve h264parse "no codec_data" ile reddeder.
          this.cozucu.configure({
            codec,
            description: yeniAvcc,
            optimizeForLatency: true,
            ...(this.genislik > 0 && this.yukseklik > 0
              ? { codedWidth: this.genislik, codedHeight: this.yukseklik }
              : {}),
          });
          this.avcc = yeniAvcc;
          this.yapilandirildi = true;
        } catch {
          this.cozucuHatasi();
          return;
        }
      }
      this.anahtarBekleniyor = false;
    }

    try {
      const parca = new EncodedVideoChunk({
        type: paket.anahtar ? "key" : "delta",
        timestamp: paket.ptsUs,
        data: hazir.veri,
      });
      this.cozucu.decode(parca);
    } catch {
      this.cozucuHatasi();
      return;
    }

    // If Rust replayed only the keyframe after a GOP buffer overflow, skip stale deltas until the next keyframe.
    // Rust GOP tamponu taştığı için yalnız anahtar kareyi oynattıysa sonraki anahtar kareye kadar eski deltaları atla.
    if (paket.anahtarBekle) {
      this.anahtarBekleniyor = true;
    }
  }

  private kareAlindi(kare: VideoFrame) {
    if (this.kapandi) {
      kare.close();
      return;
    }
    this.yenidenKurmaSayisi = 0;
    if (this.bekleyenKare) {
      // Keep only the freshest decoded frame so painting always shows the lowest-latency image.
      // Yalnızca en taze çözülmüş kareyi tut; çizim her zaman en düşük gecikmeli görüntüyü göstersin.
      this.bekleyenKare.close();
    }
    this.bekleyenKare = kare;
    if (this.rafId === null) {
      this.rafId = requestAnimationFrame(() => this.ciz());
    }
  }

  private ciz() {
    this.rafId = null;
    const kare = this.bekleyenKare;
    this.bekleyenKare = null;
    if (!kare) return;

    try {
      if (this.kapandi || !this.ctx) return;
      const g = kare.displayWidth || this.genislik;
      const y = kare.displayHeight || this.yukseklik;
      if (g > 0 && y > 0 && (this.canvas.width !== g || this.canvas.height !== y)) {
        this.canvas.width = g;
        this.canvas.height = y;
      }
      this.ctx.drawImage(kare, 0, 0, this.canvas.width, this.canvas.height);

      if (!this.ilkKareGeldi) {
        this.ilkKareGeldi = true;
        this.dinleyiciler.onIlkKare?.();
      }

      this.cizilenKareSayisi += 1;
      const simdi = performance.now();
      const gecen = simdi - this.sonFpsZamani;
      if (gecen >= 1000) {
        const fps = Math.round((this.cizilenKareSayisi * 1000) / gecen);
        this.cizilenKareSayisi = 0;
        this.sonFpsZamani = simdi;
        this.dinleyiciler.onFps?.(fps);
      }
    } finally {
      // Always close every VideoFrame right after drawing to avoid exhausting GPU/decoder buffers.
      // GPU/çözücü tamponlarını tüketmemek için her VideoFrame'i çizimden hemen sonra kapat.
      kare.close();
    }
  }

  /** Releases decoder resources and any queued `VideoFrame`. / Çözücü kaynaklarını ve bekleyen kareyi bırakır. */
  kapat() {
    this.kapandi = true;
    if (this.rafId !== null) {
      cancelAnimationFrame(this.rafId);
      this.rafId = null;
    }
    if (this.bekleyenKare) {
      this.bekleyenKare.close();
      this.bekleyenKare = null;
    }
    if (this.cozucu && this.cozucu.state !== "closed") {
      try {
        this.cozucu.close();
      } catch {
        // ignore / yok say
      }
    }
    this.cozucu = null;
  }
}
