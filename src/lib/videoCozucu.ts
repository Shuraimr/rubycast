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
    } else {
      if (!this.yapilandirildi || this.cozucu.state === "unconfigured") {
        const codec = spsKodekMetni(paket.veri);
        try {
          // Intentionally omit `description` so WebCodecs expects Annex B start codes in-band.
          // Bilerek `description` verilmez; böylece WebCodecs akış içi Annex B başlangıç kodlarını bekler.
          this.cozucu.configure({
            codec,
            optimizeForLatency: true,
            ...(this.genislik > 0 && this.yukseklik > 0
              ? { codedWidth: this.genislik, codedHeight: this.yukseklik }
              : {}),
          });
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
        data: paket.veri,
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
