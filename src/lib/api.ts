/**
 * Typed bridge to Tauri 2 Rust commands and backend events.
 * Every command name, event name and camelCase field mirrors `src-tauri/src/` 1:1.
 *
 * Tauri 2 Rust komutları ve arka uç olayları için tipli köprü.
 * Her komut adı, olay adı ve camelCase alanı `src-tauri/src/` ile birebir aynıdır.
 */

import { Channel, invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { tr } from "./metin/tr";

export type Baglanti = "wifi" | "usb";

export type CihazDurumu =
  | "hazir"
  | "eslesmemis"
  | "eslestirmeBekliyor"
  | "baglaniyor"
  | "yetkisiz"
  | "ulasilamiyor"
  | "yansitiliyor";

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

export type Tema = "sistem" | "koyu" | "acik";

export interface Ayarlar {
  tema: Tema;
  adbYolu?: string;
  scrcpyYolu?: string;
  otomatikBaglan: boolean;
  yenidenBaglan: boolean;
}

export type Kodek = "h264" | "h265" | "av1";

export interface Profil {
  maksBoyut: number;
  fps: number;
  bitHizi: number;
  kodek: Kodek;
  ses: boolean;
  ekraniKapat: boolean;
  uyanikTut: boolean;
  dokunuslar: boolean;
  hepUstte: boolean;
  kayit: boolean;
  klavyeAyarlandi: boolean;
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

export interface YansitmaDurumu {
  kimlik: string;
  fps?: number;
  yenidenDeneme?: number;
}

export interface YansitmaBitti {
  kimlik: string;
  kod: number | null;
  hata: string | null;
  kayit: string | null;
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
  ekranKapali: boolean;
  kayitBaslangici?: number;
  genislik?: number;
  yukseklik?: number;
}

export interface KayitDurumu {
  kimlik: string;
  etkin: boolean;
  baslangicMs?: number;
  dosya?: string;
  hata?: string;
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
export const ekranDondur = (kimlik: string) => invoke<void>("ekran_dondur", { kimlik });
export const ekranGucuAyarla = (kimlik: string, acik: boolean) =>
  invoke<void>("ekran_gucu_ayarla", { kimlik, acik });
export const panoYapistir = (kimlik: string, metin: string) =>
  invoke<void>("pano_yapistir", { kimlik, metin });
export const panoOku = () => invoke<string>("pano_oku");
export const dokunuslariAyarla = (kimlik: string, acik: boolean) =>
  invoke<void>("dokunuslari_ayarla", { kimlik, acik });
export const kayitBaslat = (kimlik: string) => invoke<number>("kayit_baslat", { kimlik });
export const kayitDurdur = (kimlik: string) => invoke<void>("kayit_durdur", { kimlik });
export const tamEkranAyarla = (acik: boolean) => invoke<void>("tam_ekran_ayarla", { acik });
export const yansit = (kimlik: string) => invoke<void>("yansit", { kimlik });
export const yansitmayiDurdur = (kimlik: string) => invoke<void>("yansitmayi_durdur", { kimlik });
export const tusGonder = (kimlik: string, kod: number) => invoke<void>("tus_gonder", { kimlik, kod });
export const ekranGoruntusuAl = (kimlik: string) => invoke<string>("ekran_goruntusu", { kimlik });
export const dosyaGonder = (kimlik: string, yol: string) => invoke<void>("dosya_gonder", { kimlik, yol });
export const klavyeAyariAc = (kimlik: string) => invoke<void>("klavye_ayari_ac", { kimlik });
export const araclariDenetle = () => invoke<AracDurumu>("araclari_denetle");
export { Channel };

// --- Events / Olaylar ---

export const cihazlariDinle = (isleyici: (liste: Cihaz[]) => void): Promise<UnlistenFn> =>
  listen<Cihaz[]>("cihazlar", (olay) => isleyici(olay.payload));

export const qrDurumuDinle = (isleyici: (durum: QrDurumu) => void): Promise<UnlistenFn> =>
  listen<QrDurumu>("qr-durum", (olay) => isleyici(olay.payload));

export const yansitmaDurumuDinle = (isleyici: (durum: YansitmaDurumu) => void): Promise<UnlistenFn> =>
  listen<YansitmaDurumu>("yansitma-durum", (olay) => isleyici(olay.payload));

export const yansitmaBittiDinle = (isleyici: (sonuc: YansitmaBitti) => void): Promise<UnlistenFn> =>
  listen<YansitmaBitti>("yansitma-bitti", (olay) => isleyici(olay.payload));

export const akisDurumuDinle = (isleyici: (durum: AkisDurumu) => void): Promise<UnlistenFn> =>
  listen<AkisDurumu>("akis-durum", (olay) => isleyici(olay.payload));

export const kayitDurumuDinle = (isleyici: (durum: KayitDurumu) => void): Promise<UnlistenFn> =>
  listen<KayitDurumu>("kayit-durum", (olay) => isleyici(olay.payload));

/**
 * Listens for OS files dragged and dropped onto the Tauri window (returns real filesystem paths).
 * Tauri penceresine sürüklenip bırakılan dosyaları dinler (gerçek dosya sistemi yollarını verir).
 */
export const dosyaBirakmaDinle = (
  onDrop: (yollar: string[]) => void,
  onHover?: (uzerinde: boolean) => void,
): Promise<UnlistenFn> =>
  getCurrentWebview().onDragDropEvent((olay) => {
    if (olay.payload.type === "over" || olay.payload.type === "enter") {
      onHover?.(true);
    } else if (olay.payload.type === "leave") {
      onHover?.(false);
    } else if (olay.payload.type === "drop") {
      onHover?.(false);
      onDrop(olay.payload.paths);
    }
  });
