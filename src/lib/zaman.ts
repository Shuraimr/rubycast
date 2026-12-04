/**
 * Small Turkish date/time formatters (last-seen label and QR countdown).
 * Küçük Türkçe tarih/saat biçimleyicileri (son görülme etiketi ve QR geri sayımı).
 */

import { tr } from "./metin/tr";

const AYLAR_TR = ["Oca", "Şub", "Mar", "Nis", "May", "Haz", "Tem", "Ağu", "Eyl", "Eki", "Kas", "Ara"];

/**
 * Formats a Unix millisecond timestamp as "bugün 14:32", "dün 21:40", or "4 Ara 21:40".
 * Unix milisaniye zaman damgasını "bugün 14:32", "dün 21:40" ya da "4 Ara 21:40" biçiminde yazar.
 */
export function sonGorulmeBicimle(ms: number): string {
  const tarih = new Date(ms);
  if (Number.isNaN(tarih.getTime())) return "";

  const saat = `${String(tarih.getHours()).padStart(2, "0")}:${String(tarih.getMinutes()).padStart(2, "0")}`;
  const simdi = new Date();
  const bugunBas = new Date(simdi.getFullYear(), simdi.getMonth(), simdi.getDate()).getTime();
  const tarihBas = new Date(tarih.getFullYear(), tarih.getMonth(), tarih.getDate()).getTime();
  const gunFarki = Math.round((bugunBas - tarihBas) / 86_400_000);

  if (gunFarki === 0) return tr.baglanti.bugun(saat);
  if (gunFarki === 1) return tr.baglanti.dun(saat);
  return `${tarih.getDate()} ${AYLAR_TR[tarih.getMonth()]} ${saat}`;
}

/**
 * Formats remaining milliseconds as `m:ss` (e.g. `4:52`).
 * Kalan milisaniyeyi `d:ss` biçiminde yazar (ör. `4:52`).
 */
export function kalanSureBicimle(kalanMs: number): string {
  const toplamSn = Math.max(0, Math.ceil(kalanMs / 1000));
  const dk = Math.floor(toplamSn / 60);
  const sn = toplamSn % 60;
  return `${dk}:${String(sn).padStart(2, "0")}`;
}
