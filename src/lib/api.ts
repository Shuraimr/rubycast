/**
 * Typed bridge to Tauri 2 Rust commands and backend events.
 * Every command name, event name and camelCase field mirrors `src-tauri/src/` 1:1.
 *
 * Tauri 2 Rust komutları ve arka uç olayları için tipli köprü.
 * Her komut adı, olay adı ve camelCase alanı `src-tauri/src/` ile birebir aynıdır.
 */

import { Channel, invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { KisayolTusu } from "./kisayollar";
import type { CatppuccinTadi, PaletKimligi, RubySema, Tema } from "./paletler";
import { tr } from "./metin/tr";

export type Baglanti = "wifi" | "usb";

export type CihazDurumu =
  | "hazir"
  | "eslesmemis"
  | "eslestirmeBekliyor"
  | "baglaniyor"
  | "yetkisiz"
  | "ulasilamiyor"
  | "yansitiliyor"
  | "kamerada";

export interface Cihaz {
  kimlik: string;
  ad: string;
  model?: string;
  baglanti: Baglanti;
  adres?: string;
  eslestirmePortu?: number;
  durum: CihazDurumu;
  sonGorulme?: number;
  bilinen: boolean;
}

export interface CihazBilgisi {
  model: string | null;
  uretici: string | null;
  android: string | null;
  pil: number | null;
  sarjOluyor: boolean | null;
  genislik: number | null;
  yukseklik: number | null;
}

export type { CatppuccinTadi, PaletKimligi, RubySema, Tema };

export interface Ayarlar {
  tema: Tema;
  /** Colour palette shared with the RUBY launcher. / RUBY launcher ile ortak renk paleti. */
  palet: PaletKimligi;
  /** Colour scheme used while `palet` is "ruby". / `palet` "ruby" iken kullanılan renk şeması. */
  rubySema: RubySema;
  /** Dark flavour used while `palet` is "catppuccin". / `palet` "catppuccin" iken kullanılan koyu tat. */
  catppuccinTadi: CatppuccinTadi;
  adbYolu?: string;
  scrcpyYolu?: string;
  otomatikBaglan: boolean;
  yenidenBaglan: boolean;
}

export type { KisayolTusu };
export type CihazModu = "ekran" | "kamera";
export type KameraYonu = "front" | "back";

export interface KameraAyar {
  yon: KameraYonu;
  boyut: string;
  fps: number;
  mikrofon: boolean;
  ekraniKapat: boolean;
}

export interface Profil {
  mod: CihazModu;
  maksBoyut: number;
  fps: number;
  ses: boolean;
  ekraniKapat: boolean;
  uyanikTut: boolean;
  klavyeAyarlandi: boolean;
  klavyeKisayollari: boolean;
  kisayolTusu: KisayolTusu;
  pencereyiSigdir: boolean;
  kamera: KameraAyar;
}

export interface QrYaniti {
  svg: string;
  ad: string;
  bitis: number;
}

export type QrAsama = "bekliyor" | "eslestiriliyor" | "baglaniyor" | "tamam" | "hata";

export interface QrDurumu {
  asama: QrAsama;
  mesaj?: string;
  kod?: string;
  kimlik?: string;
}

export interface YansitmaBitti {
  kimlik: string;
  kod: number | null;
  hata: string | null;
}

export type AkisAsamasi = "baglaniyor" | "bagli" | "yenidenBaglaniyor" | "koptu" | "bitti";

export interface AkisDurumu {
  kimlik: string;
  asama: AkisAsamasi;
  deneme?: number;
  maksDeneme?: number;
  hata?: string;
}

export interface AkisOzet {
  etkin: boolean;
  genislik?: number;
  yukseklik?: number;
}

export type KameraAsamasi = "basliyor" | "acik" | "koptu" | "kapali" | "hata";

export interface KameraDurumu {
  kimlik: string;
  durum: KameraAsamasi;
  deneme?: number;
  maksDeneme?: number;
  ozet: string;
  hata?: string;
  onizlemeYok: boolean;
  yon: KameraYonu;
  fener: boolean;
  mikrofon: boolean;
  yakinlastirma: number;
}

export interface AracBilgisi {
  bulundu: boolean;
  yol?: string;
  surum?: string;
}

export interface AracDurumu {
  adb: AracBilgisi;
  scrcpy: AracBilgisi;
  mdns: boolean;
}

export interface KomutHatasi {
  kod?: string;
  mesaj?: string;
}

/**
 * Turns a Tauri command rejection into a localized Turkish message from `tr.ts`.
 * Bir Tauri komut hatasını `tr.ts` içindeki Türkçe kullanıcı mesajına çevirir.
 */
export function hataMetni(hata: unknown): string {
  if (hata && typeof hata === "object") {
    const h = hata as KomutHatasi;
    if (h.kod && h.kod in tr.hatalar) {
      // Dynamic errors (dosya/kayit/adb/scrcpy/ic) carry extra detail in `mesaj`; prefer it when present.
      // Ayrıntı taşıyan hatalarda (dosya/kayit/adb/scrcpy/ic) varsa `mesaj`ı göster.
      if (["dosya", "kayit", "adb", "scrcpy", "ic"].includes(h.kod) && h.mesaj) {
        return h.mesaj;
      }
      return tr.hatalar[h.kod];
    }
    if (h.mesaj) return h.mesaj;
  }
  if (typeof hata === "string" && hata.trim()) return hata;
  return tr.hatalar.ic;
}

// --- Commands / Komutlar ---

export const cihazlariAl = () => invoke<Cihaz[]>("cihazlari_al");
export const cihazBilgisiAl = (kimlik: string) => invoke<CihazBilgisi>("cihaz_bilgisi", { kimlik });
export const profilAl = (kimlik: string) => invoke<Profil>("profil_al", { kimlik });
export const profilKaydet = (kimlik: string, profil: Profil) => invoke<void>("profil_kaydet", { kimlik, profil });
export const ayarlarAl = () => invoke<Ayarlar>("ayarlar_al");
export const ayarlarKaydet = (ayarlar: Ayarlar) => invoke<void>("ayarlar_kaydet", { ayarlar });
export const qrBaslat = () => invoke<QrYaniti>("qr_baslat");
export const qrDurdur = () => invoke<void>("qr_durdur");
export const eslestirKod = (kimlik: string, kod: string) => invoke<string>("eslestir_kod", { kimlik, kod });
export const elleBaglan = (adres: string) => invoke<string>("elle_baglan", { adres });
export const baglan = (kimlik: string) => invoke<void>("baglan", { kimlik });
export const akisBaslat = (kimlik: string, kanal: Channel<ArrayBuffer>) =>
  invoke<void>("akis_baslat", { kimlik, kanal });
export const akisKanaliAyir = (kimlik: string) => invoke<void>("akis_kanali_ayir", { kimlik });
export const akisDurumuAl = (kimlik: string) => invoke<AkisOzet>("akis_durumu_al", { kimlik });
export const dokunmaGonder = (
  kimlik: string,
  eylem: number,
  x: number,
  y: number,
  basinc: number,
  eylemDugme: number,
  dugmeler: number,
) => invoke<void>("dokunma_gonder", { kimlik, eylem, x, y, basinc, eylemDugme, dugmeler });
export const kaydirmaGonder = (
  kimlik: string,
  x: number,
  y: number,
  hscroll: number,
  vscroll: number,
  dugmeler: number,
) => invoke<void>("kaydirma_gonder", { kimlik, x, y, hscroll, vscroll, dugmeler });
export const akisTusGonder = (kimlik: string, eylem: number, tusKodu: number) =>
  invoke<void>("akis_tus_gonder", { kimlik, eylem, tusKodu });
export const geriVeyaEkranAc = (kimlik: string, eylem: number) =>
  invoke<void>("geri_veya_ekran_ac", { kimlik, eylem });
export const klavyeRaporuGonder = (kimlik: string, rapor: number[]) =>
  invoke<void>("klavye_raporu_gonder", { kimlik, rapor });
export const tamEkranAyarla = (acik: boolean) => invoke<void>("tam_ekran_ayarla", { acik });
export const yansit = (kimlik: string) => invoke<void>("yansit", { kimlik });
export const yansitmayiDurdur = (kimlik: string) => invoke<void>("yansitmayi_durdur", { kimlik });
export const ekranGoruntusuAl = (kimlik: string) => invoke<string>("ekran_goruntusu", { kimlik });
export const klavyeAyariAc = (kimlik: string) => invoke<void>("klavye_ayari_ac", { kimlik });
export const araclariDenetle = () => invoke<AracDurumu>("araclari_denetle");

// Webcam mode commands / Kamera kipi komutları
export const kameraSurucuDenetle = () => invoke<string | null>("kamera_surucu_denetle");
export const kameraBaslat = (kimlik: string, ayar: KameraAyar, kanal: Channel<ArrayBuffer>) =>
  invoke<void>("kamera_baslat", { kimlik, ayar, kanal });
export const kameraDurdur = (kimlik: string) => invoke<void>("kamera_durdur", { kimlik });
export const kameraDurumuAl = (kimlik: string) => invoke<KameraDurumu | null>("kamera_durumu_al", { kimlik });
export const kameraOnizlemeBagla = (kimlik: string, kanal: Channel<ArrayBuffer>) =>
  invoke<void>("kamera_onizleme_bagla", { kimlik, kanal });
export const kameraOnizlemeAyir = (kimlik: string) => invoke<void>("kamera_onizleme_ayir", { kimlik });
export const kameraCevir = (kimlik: string) => invoke<void>("kamera_cevir", { kimlik });
export const kameraFenerAyarla = (kimlik: string, acik: boolean) =>
  invoke<void>("kamera_fener_ayarla", { kimlik, acik });
export const kameraMikrofonAyarla = (kimlik: string, acik: boolean) =>
  invoke<void>("kamera_mikrofon_ayarla", { kimlik, acik });
export const kameraYakinlastir = (kimlik: string, oran: number) =>
  invoke<void>("kamera_yakinlastir", { kimlik, oran });

export { Channel };

// --- Events / Olaylar ---

export const cihazlariDinle = (isleyici: (liste: Cihaz[]) => void): Promise<UnlistenFn> =>
  listen<Cihaz[]>("cihazlar", (olay) => isleyici(olay.payload));

export const qrDurumuDinle = (isleyici: (durum: QrDurumu) => void): Promise<UnlistenFn> =>
  listen<QrDurumu>("qr-durum", (olay) => isleyici(olay.payload));

export const yansitmaBittiDinle = (isleyici: (sonuc: YansitmaBitti) => void): Promise<UnlistenFn> =>
  listen<YansitmaBitti>("yansitma-bitti", (olay) => isleyici(olay.payload));

export const akisDurumuDinle = (isleyici: (durum: AkisDurumu) => void): Promise<UnlistenFn> =>
  listen<AkisDurumu>("akis-durum", (olay) => isleyici(olay.payload));

export const kameraDurumuDinle = (isleyici: (durum: KameraDurumu) => void): Promise<UnlistenFn> =>
  listen<KameraDurumu>("kamera-durumu", (olay) => isleyici(olay.payload));
