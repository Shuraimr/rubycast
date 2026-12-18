/**
 * 24×24 Lucide-style stroke icons used across rubycast.
 * Stored as SVG path/shape arrays (never HTML strings) so `Ikon.svelte` renders them cleanly with `currentColor`
 * and strict CSP compliance.
 *
 * rubycast boyunca kullanılan 24×24 Lucide benzeri çizgi ikonlar.
 * Ham HTML dizgesi yerine SVG yol/şekil dizileri olarak saklanır; `Ikon.svelte` bunları `currentColor` ile ve
 * sıkı CSP'ye uyumlu biçimde çizer.
 */

export type IkonParcasi =
  | { t: "path"; d: string }
  | { t: "circle"; cx: number; cy: number; r: number }
  | { t: "rect"; x: number; y: number; width: number; height: number; rx?: number }
  | { t: "line"; x1: number; y1: number; x2: number; y2: number }
  | { t: "polyline"; points: string }
  | { t: "polygon"; points: string };

export const ikonYollari = {
  wifi: [
    { t: "path", d: "M12 20h.01" },
    { t: "path", d: "M2 8.82a15 15 0 0 1 20 0" },
    { t: "path", d: "M5 12.859a10 10 0 0 1 14 0" },
    { t: "path", d: "M8.5 16.429a5 5 0 0 1 7 0" },
  ],
  usb: [
    { t: "circle", cx: 10, cy: 7, r: 1.5 },
    { t: "circle", cx: 4, cy: 20, r: 1.5 },
    { t: "path", d: "M4.7 19.3 19 5" },
    { t: "path", d: "m21 3-3 1 2 2Z" },
    { t: "path", d: "M9.26 7.68 5 12l2 5" },
    { t: "path", d: "m10 14 5 2 3.5-3.5" },
    { t: "path", d: "m18 12 1-1 1 1-1 1Z" },
  ],
  telefon: [
    { t: "rect", x: 5, y: 2, width: 14, height: 20, rx: 2 },
    { t: "path", d: "M12 18h.01" },
  ],
  qr: [
    { t: "rect", x: 3, y: 3, width: 5, height: 5, rx: 1 },
    { t: "rect", x: 16, y: 3, width: 5, height: 5, rx: 1 },
    { t: "rect", x: 3, y: 16, width: 5, height: 5, rx: 1 },
    { t: "path", d: "M21 16h-3a2 2 0 0 0-2 2v3" },
    { t: "path", d: "M21 21v.01" },
    { t: "path", d: "M12 7v3a2 2 0 0 1-2 2H7" },
    { t: "path", d: "M3 12h.01" },
    { t: "path", d: "M12 3h.01" },
    { t: "path", d: "M12 16v.01" },
    { t: "path", d: "M16 12h1" },
    { t: "path", d: "M21 12v.01" },
    { t: "path", d: "M12 21v-1" },
  ],
  anahtar: [
    { t: "circle", cx: 7.5, cy: 15.5, r: 4.5 },
    { t: "path", d: "m21 2-9.6 9.6" },
    { t: "path", d: "m15.5 7.5 3 3L22 7l-3-3" },
  ],
  yenile: [
    { t: "path", d: "M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8" },
    { t: "path", d: "M21 3v5h-5" },
    { t: "path", d: "M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16" },
    { t: "path", d: "M8 16H3v5" },
  ],
  oynat: [{ t: "polygon", points: "6 4 20 12 6 20 6 4" }],
  durdur: [{ t: "rect", x: 6, y: 6, width: 12, height: 12, rx: 2 }],
  geri: [{ t: "polygon", points: "17 4 5 12 17 20 17 4" }],
  ana: [{ t: "circle", cx: 12, cy: 12, r: 7 }],
  son: [{ t: "rect", x: 5, y: 5, width: 14, height: 14, rx: 2 }],
  sesArti: [
    { t: "polygon", points: "11 5 6 9 2 9 2 15 6 15 11 19 11 5" },
    { t: "path", d: "M15.54 8.46a5 5 0 0 1 0 7.07" },
    { t: "path", d: "M19.07 4.93a10 10 0 0 1 0 14.14" },
  ],
  sesEksi: [
    { t: "polygon", points: "11 5 6 9 2 9 2 15 6 15 11 19 11 5" },
    { t: "path", d: "M15.54 8.46a5 5 0 0 1 0 7.07" },
  ],
  kamera: [
    { t: "path", d: "M14.5 4h-5L7 7H4a2 2 0 0 0-2 2v9a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2V9a2 2 0 0 0-2-2h-3l-2.5-3z" },
    { t: "circle", cx: 12, cy: 13, r: 3 },
  ],
  webKamerasi: [
    { t: "circle", cx: 12, cy: 10, r: 7 },
    { t: "circle", cx: 12, cy: 10, r: 3 },
    { t: "path", d: "M7 22h10" },
    { t: "path", d: "M12 17v5" },
  ],
  kameraCevir: [
    { t: "path", d: "M11 19H4a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2h5" },
    { t: "path", d: "M13 5h7a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2h-5" },
    { t: "circle", cx: 12, cy: 12, r: 3 },
    { t: "path", d: "m18 22-3-3 3-3" },
    { t: "path", d: "m6 2 3 3-3 3" },
  ],
  fener: [
    { t: "path", d: "M18 6c0 2-2 2-2 4v10a2 2 0 0 1-2 2h-4a2 2 0 0 1-2-2V10c0-2-2-2-2-4V2h12z" },
    { t: "line", x1: 6, y1: 6, x2: 18, y2: 6 },
    { t: "line", x1: 12, y1: 12, x2: 12, y2: 12.01 },
  ],
  mikrofon: [
    { t: "path", d: "M12 2a3 3 0 0 0-3 3v7a3 3 0 0 0 6 0V5a3 3 0 0 0-3-3Z" },
    { t: "path", d: "M19 10v2a7 7 0 0 1-14 0v-2" },
    { t: "line", x1: 12, y1: 19, x2: 12, y2: 22 },
  ],
  mikrofonKapali: [
    { t: "line", x1: 2, y1: 2, x2: 22, y2: 22 },
    { t: "path", d: "M18.89 13.23A7.12 7.12 0 0 0 19 12v-2" },
    { t: "path", d: "M5 10v2a7 7 0 0 0 12 5" },
    { t: "path", d: "M15 9.34V5a3 3 0 0 0-5.68-1.33" },
    { t: "path", d: "M9 9v3a3 3 0 0 0 5.12 2.12" },
    { t: "line", x1: 12, y1: 19, x2: 12, y2: 22 },
  ],
  kopyala: [
    { t: "rect", x: 9, y: 9, width: 13, height: 13, rx: 2 },
    { t: "path", d: "M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1" },
  ],
  guc: [
    { t: "path", d: "M12 2v10" },
    { t: "path", d: "M18.4 6.6a9 9 0 1 1-12.77.04" },
  ],
  klavye: [
    { t: "rect", x: 2, y: 4, width: 20, height: 16, rx: 2 },
    { t: "path", d: "M6 8h.001" },
    { t: "path", d: "M10 8h.001" },
    { t: "path", d: "M14 8h.001" },
    { t: "path", d: "M18 8h.001" },
    { t: "path", d: "M8 12h.001" },
    { t: "path", d: "M12 12h.001" },
    { t: "path", d: "M16 12h.001" },
    { t: "path", d: "M7 16h10" },
  ],
  kisayol: [
    { t: "path", d: "M15 6v12a3 3 0 1 0 3-3H6a3 3 0 1 0 3 3V6a3 3 0 1 0-3 3h12a3 3 0 1 0-3-3" },
  ],
  ayar: [
    { t: "line", x1: 4, y1: 8, x2: 20, y2: 8 },
    { t: "line", x1: 4, y1: 16, x2: 20, y2: 16 },
    { t: "circle", cx: 9, cy: 8, r: 2 },
    { t: "circle", cx: 15, cy: 16, r: 2 },
  ],
  arti: [
    { t: "path", d: "M12 5v14" },
    { t: "path", d: "M5 12h14" },
  ],
  kapat: [
    { t: "path", d: "M18 6 6 18" },
    { t: "path", d: "m6 6 12 12" },
  ],
  tamam: [{ t: "polyline", points: "20 6 9 17 4 12" }],
  uyari: [
    { t: "path", d: "m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3Z" },
    { t: "path", d: "M12 9v4" },
    { t: "path", d: "M12 17h.01" },
  ],
  tamEkran: [
    { t: "path", d: "M8 3H5a2 2 0 0 0-2 2v3" },
    { t: "path", d: "M21 8V5a2 2 0 0 0-2-2h-3" },
    { t: "path", d: "M3 16v3a2 2 0 0 0 2 2h3" },
    { t: "path", d: "M16 21h3a2 2 0 0 0 2-2v-3" },
  ],
  dahaFazla: [
    { t: "circle", cx: 12, cy: 5, r: 1.5 },
    { t: "circle", cx: 12, cy: 12, r: 1.5 },
    { t: "circle", cx: 12, cy: 19, r: 1.5 },
  ],
  ara: [
    { t: "circle", cx: 11, cy: 11, r: 8 },
    { t: "path", d: "m21 21-4.3-4.3" },
  ],
  ileri: [{ t: "polyline", points: "9 18 15 12 9 6" }],
  asagi: [{ t: "polyline", points: "6 9 12 15 18 9" }],
  solOk: [
    { t: "path", d: "m12 19-7-7 7-7" },
    { t: "path", d: "M19 12H5" },
  ],
  baglanti: [
    { t: "path", d: "M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71" },
    { t: "path", d: "M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71" },
  ],
} as const satisfies Record<string, readonly IkonParcasi[]>;

export type IkonAdi = keyof typeof ikonYollari;
