/**
 * Colour palettes shared with the RUBY launcher (Android). One file maps palette -> dark/light token set.
 * Values are copied verbatim from the launcher's `RubyColors.kt`; the `ton` tokens that the launcher computes with
 * `lerp(zemin, vurgu, 0.25)` (Oklab interpolation) are pre-computed here as plain hex so no colour maths runs at runtime.
 * Palettes are MIT licensed (Everforest, Catppuccin, Gruvbox, Nord, Rosé Pine, Tokyo Night); see the README credits.
 *
 * RUBY launcher ile ortak renk paletleri (Android). Tek dosya: palet -> koyu/açık token kümesi.
 * Değerler launcher'ın `RubyColors.kt` dosyasından aynen alındı; launcher'ın `lerp(zemin, vurgu, 0.25)` (Oklab ara değer)
 * ile hesapladığı `ton` token'ları burada düz hex olarak önceden hesaplandı, çalışma anında renk hesabı yapılmaz.
 * Paletler MIT lisanslı (Everforest, Catppuccin, Gruvbox, Nord, Rosé Pine, Tokyo Night); README teşekkürlerine bak.
 *
 * Why CSS custom properties set from here (not a stylesheet per palette): 7 palettes x light/dark x sub-choices
 * (RUBY scheme, Catppuccin flavour) would be dozens of CSS blocks; one resolver plus `setProperty` keeps them in one place.
 * Neden değerler buradan CSS değişkenine yazılıyor (palet başına stil dosyası değil): 7 palet x açık/koyu x alt seçimler
 * (RUBY şeması, Catppuccin tadı) onlarca CSS bloğu olurdu; tek çözücü ve `setProperty` hepsini tek yerde tutar.
 */

export type Tema = "sistem" | "koyu" | "acik";
export type PaletKimligi =
  | "ruby"
  | "everforest"
  | "catppuccin"
  | "gruvbox"
  | "nord"
  | "rosepine"
  | "tokyonight";
export type RubySema = "tela" | "yakut" | "gece" | "lavanta" | "kehribar";
export type CatppuccinTadi = "frappe" | "macchiato" | "mocha";

/** Token set; names match the launcher (`RubyColors`). / Token kümesi; adlar launcher'la (`RubyColors`) aynı. */
export interface Tokenlar {
  zemin: string;
  yuzey1: string;
  yuzey2: string;
  yuzey3: string;
  kenar: string;
  yazi: string;
  yazi2: string;
  ton: string;
  tonUstu: string;
  vurgu: string;
  vurguUstu: string;
  uyari: string;
  kritik: string;
  /** Launcher `durumTamam`: "done / OK" green. / Launcher `durumTamam`: "tamam / başarılı" yeşili. */
  tamam: string;
}

/** Palette choices the settings screen needs. / Ayarlar ekranının ihtiyaç duyduğu seçimler. */
export interface PaletSecimi {
  tema: Tema;
  palet: PaletKimligi;
  rubySema: RubySema;
  catppuccinTadi: CatppuccinTadi;
}

export const VARSAYILAN_PALET: Omit<PaletSecimi, "tema"> = {
  palet: "ruby",
  rubySema: "tela",
  catppuccinTadi: "mocha",
};

// --- RUBY schemes (Tela's neutral surfaces + a different accent) / RUBY şemaları (Tela'nın nötr yüzeyleri + başka vurgu) ---

const TELA_KOYU: Tokenlar = {
  zemin: "#101414",
  yuzey1: "#161B1B",
  yuzey2: "#1C2222",
  yuzey3: "#242B2B",
  kenar: "#34403F",
  yazi: "#E6EDEC",
  yazi2: "#9DAAA8",
  ton: "#12403C",
  tonUstu: "#B5F0E6",
  vurgu: "#5ED8C6",
  vurguUstu: "#00201C",
  uyari: "#F2C14E",
  kritik: "#EF6B6B",
  tamam: "#7FD8A8",
};

const TELA_ACIK: Tokenlar = {
  zemin: "#EEF4F3",
  yuzey1: "#F6FAF9",
  yuzey2: "#FFFFFF",
  yuzey3: "#E3ECEA",
  kenar: "#C3D1CE",
  yazi: "#0E1716",
  yazi2: "#4B5B59",
  ton: "#C9EEE7",
  tonUstu: "#00332D",
  vurgu: "#006B5F",
  vurguUstu: "#FFFFFF",
  uyari: "#C28200",
  kritik: "#C93030",
  tamam: "#1B7A4A",
};

const RUBY_SEMALARI: Record<RubySema, { koyu: Tokenlar; acik: Tokenlar }> = {
  tela: { koyu: TELA_KOYU, acik: TELA_ACIK },
  yakut: {
    koyu: { ...TELA_KOYU, vurgu: "#FF8A9A", vurguUstu: "#3A0010", ton: "#4A1824", tonUstu: "#FFD9DF" },
    acik: { ...TELA_ACIK, vurgu: "#B4233F", vurguUstu: "#FFFFFF", ton: "#FFDDE2", tonUstu: "#5C0A1F" },
  },
  gece: {
    koyu: { ...TELA_KOYU, vurgu: "#9DB4FF", vurguUstu: "#0A1433", ton: "#1F2A4D", tonUstu: "#D6DFFF" },
    acik: { ...TELA_ACIK, vurgu: "#2F55D4", vurguUstu: "#FFFFFF", ton: "#DCE5FF", tonUstu: "#14306E" },
  },
  lavanta: {
    koyu: { ...TELA_KOYU, vurgu: "#D2BEFF", vurguUstu: "#24104F", ton: "#352659", tonUstu: "#EBDDFF" },
    acik: { ...TELA_ACIK, vurgu: "#6A45C8", vurguUstu: "#FFFFFF", ton: "#EBE0FF", tonUstu: "#2E1468" },
  },
  kehribar: {
    koyu: { ...TELA_KOYU, vurgu: "#FFD77A", vurguUstu: "#3B2800", ton: "#3F300D", tonUstu: "#FFE3A6" },
    acik: { ...TELA_ACIK, vurgu: "#8A5A00", vurguUstu: "#FFFFFF", ton: "#FFEBC2", tonUstu: "#4A3000" },
  },
};

// --- External palettes / Harici paletler ---

const EVERFOREST_KOYU: Tokenlar = {
  zemin: "#2D353B",
  yuzey1: "#343F44",
  yuzey2: "#3D484D",
  yuzey3: "#475258",
  kenar: "#56635F",
  yazi: "#D3C6AA",
  yazi2: "#B2BCB3",
  ton: "#49554D", // lerp(#2D353B, #A7C080, 0.25)
  tonUstu: "#E3F0CC",
  vurgu: "#A7C080",
  vurguUstu: "#232A2E",
  uyari: "#DBBC7F",
  kritik: "#E67E80",
  tamam: "#83C092",
};

const EVERFOREST_ACIK: Tokenlar = {
  zemin: "#FDF6E3",
  yuzey1: "#F4F0D9",
  yuzey2: "#EFEBD4",
  yuzey3: "#E6E2CC",
  kenar: "#C5C8B5",
  yazi: "#5C6A72",
  yazi2: "#56635E",
  ton: "#E0E1B6", // lerp(#FDF6E3, #8DA101, 0.25)
  tonUstu: "#2A3200",
  vurgu: "#8DA101",
  vurguUstu: "#1F2629",
  uyari: "#DFA000",
  kritik: "#F85552",
  tamam: "#35A77C",
};

const CATPPUCCIN_KOYU: Record<CatppuccinTadi, Tokenlar> = {
  mocha: {
    zemin: "#11111B",
    yuzey1: "#181825",
    yuzey2: "#1E1E2E",
    yuzey3: "#313244",
    kenar: "#45475A",
    yazi: "#CDD6F4",
    yazi2: "#A6ADC8",
    ton: "#39314A", // lerp(#11111B, #CBA6F7, 0.25)
    tonUstu: "#EFE3FE",
    vurgu: "#CBA6F7",
    vurguUstu: "#11111B",
    uyari: "#F9E2AF",
    kritik: "#F38BA8",
    tamam: "#A6E3A1",
  },
  macchiato: {
    zemin: "#181926",
    yuzey1: "#1E2030",
    yuzey2: "#24273A",
    yuzey3: "#363A4F",
    kenar: "#494D64",
    yazi: "#CAD3F5",
    yazi2: "#A5ADCB",
    ton: "#3E3754", // lerp(#181926, #C6A0F6, 0.25)
    tonUstu: "#ECE0FD",
    vurgu: "#C6A0F6",
    vurguUstu: "#181926",
    uyari: "#EED49F",
    kritik: "#ED8796",
    tamam: "#A6DA95",
  },
  frappe: {
    zemin: "#232634",
    yuzey1: "#292C3C",
    yuzey2: "#303446",
    yuzey3: "#414559",
    kenar: "#51576D",
    yazi: "#C6D0F5",
    yazi2: "#A5ADCE",
    ton: "#49415C", // lerp(#232634, #CA9EE6, 0.25)
    tonUstu: "#EFE0FA",
    vurgu: "#CA9EE6",
    vurguUstu: "#232634",
    uyari: "#E5C890",
    kritik: "#E78284",
    tamam: "#A6D189",
  },
};

// Latte is the only light Catppuccin flavour. / Latte tek açık Catppuccin tadıdır.
const CATPPUCCIN_LATTE: Tokenlar = {
  zemin: "#EFF1F5",
  yuzey1: "#E6E9EF",
  yuzey2: "#F7F8FB",
  yuzey3: "#DCE0E8",
  kenar: "#BCC0CC",
  yazi: "#4C4F69",
  yazi2: "#5C5F77",
  ton: "#D3C8F8", // lerp(#EFF1F5, #8839EF, 0.25)
  tonUstu: "#38106E",
  vurgu: "#8839EF",
  vurguUstu: "#FFFFFF",
  uyari: "#DF8E1D",
  kritik: "#D20F39",
  tamam: "#40A02B",
};

const GRUVBOX_KOYU: Tokenlar = {
  zemin: "#282828",
  yuzey1: "#3C3836",
  yuzey2: "#504945",
  yuzey3: "#665C54",
  kenar: "#7C6F64",
  yazi: "#EBDBB2",
  yazi2: "#CBBBA0",
  ton: "#574A33", // lerp(#282828, #FABD2F, 0.25)
  tonUstu: "#FFF0BE",
  vurgu: "#FABD2F",
  vurguUstu: "#1D2021",
  uyari: "#FE8019",
  kritik: "#FB4934",
  tamam: "#8EC07C",
};

const GRUVBOX_ACIK: Tokenlar = {
  zemin: "#FBF1C7",
  yuzey1: "#F2E5BC",
  yuzey2: "#FBF1C7",
  yuzey3: "#EBDBB2",
  kenar: "#D5C4A1",
  yazi: "#3C3836",
  yazi2: "#665C54",
  ton: "#F3DBA3", // lerp(#FBF1C7, #D79921, 0.25)
  tonUstu: "#3B2600",
  vurgu: "#D79921",
  vurguUstu: "#1D2021",
  uyari: "#AF3A03",
  kritik: "#CC241D",
  tamam: "#427B58",
};

const NORD_KOYU: Tokenlar = {
  zemin: "#2E3440",
  yuzey1: "#3B4252",
  yuzey2: "#434C5E",
  yuzey3: "#4C566A",
  kenar: "#5E6A82",
  yazi: "#ECEFF4",
  yazi2: "#B8C3D4",
  ton: "#435461", // lerp(#2E3440, #88C0D0, 0.25)
  tonUstu: "#E1F5FA",
  vurgu: "#88C0D0",
  vurguUstu: "#1E242E",
  uyari: "#EBCB8B",
  kritik: "#BF616A",
  tamam: "#A3BE8C",
};

const NORD_ACIK: Tokenlar = {
  zemin: "#ECEFF4",
  yuzey1: "#E5E9F0",
  yuzey2: "#F7F9FC",
  yuzey3: "#D8DEE9",
  kenar: "#BAC4D6",
  yazi: "#2E3440",
  yazi2: "#4C566A",
  ton: "#BFCDDC", // lerp(#ECEFF4, #3F6C94, 0.25)
  tonUstu: "#162B40",
  vurgu: "#3F6C94",
  vurguUstu: "#FFFFFF",
  uyari: "#B8860B",
  kritik: "#B44852",
  tamam: "#4F7A48",
};

const ROSEPINE_KOYU: Tokenlar = {
  zemin: "#191724",
  yuzey1: "#1F1D2E",
  yuzey2: "#26233A",
  yuzey3: "#403D52",
  kenar: "#524F67",
  yazi: "#E0DEF4",
  yazi2: "#908CAA",
  ton: "#463B46", // lerp(#191724, #EBBCBA, 0.25)
  tonUstu: "#FCEAE9",
  vurgu: "#EBBCBA",
  vurguUstu: "#191724",
  uyari: "#F6C177",
  kritik: "#EB6F92",
  tamam: "#9CCFD8",
};

const ROSEPINE_ACIK: Tokenlar = {
  zemin: "#FAF4ED",
  yuzey1: "#F2E9E1",
  yuzey2: "#FFFAF3",
  yuzey3: "#DFDAD9",
  kenar: "#CECACD",
  yazi: "#575279",
  yazi2: "#666282",
  ton: "#F3D7D0", // lerp(#FAF4ED, #D7827E, 0.25)
  tonUstu: "#4A1C20",
  vurgu: "#D7827E",
  vurguUstu: "#23181C",
  uyari: "#EA9D34",
  kritik: "#B4637A",
  tamam: "#56949F",
};

const TOKYONIGHT_KOYU: Tokenlar = {
  zemin: "#16161E",
  yuzey1: "#1A1B26",
  yuzey2: "#24283B",
  yuzey3: "#292E42",
  kenar: "#414868",
  yazi: "#C0CAF5",
  yazi2: "#A9B1D6",
  ton: "#2D354D", // lerp(#16161E, #7AA2F7, 0.25)
  tonUstu: "#DCE8FE",
  vurgu: "#7AA2F7",
  vurguUstu: "#15161E",
  uyari: "#E0AF68",
  kritik: "#F7768E",
  tamam: "#9ECE6A",
};

const TOKYONIGHT_ACIK: Tokenlar = {
  zemin: "#E1E2E7",
  yuzey1: "#E9EBEF",
  yuzey2: "#F4F5F8",
  yuzey3: "#D0D5E3",
  kenar: "#B4B8CC",
  yazi: "#343B58",
  yazi2: "#535A75",
  ton: "#B4C2DF", // lerp(#E1E2E7, #3760BF, 0.25)
  tonUstu: "#182C5C",
  vurgu: "#3760BF",
  vurguUstu: "#FFFFFF",
  uyari: "#8C6C3E",
  kritik: "#F52A65",
  tamam: "#587539",
};

/** Palette list for the settings cards (order = display order). / Ayar kartları için palet listesi (sıra = görünüm sırası). */
export const PALETLER: readonly PaletKimligi[] = [
  "ruby",
  "everforest",
  "catppuccin",
  "gruvbox",
  "nord",
  "rosepine",
  "tokyonight",
];

export const RUBY_SEMA_LISTESI: readonly RubySema[] = ["tela", "yakut", "gece", "lavanta", "kehribar"];
export const CATPPUCCIN_TAT_LISTESI: readonly CatppuccinTadi[] = ["frappe", "macchiato", "mocha"];

const ALAN_ADLARI: Record<keyof Tokenlar, string> = {
  zemin: "--zemin",
  yuzey1: "--yuzey-1",
  yuzey2: "--yuzey-2",
  yuzey3: "--yuzey-3",
  kenar: "--kenar",
  yazi: "--yazi",
  yazi2: "--yazi-2",
  ton: "--ton",
  tonUstu: "--ton-ustu",
  vurgu: "--vurgu",
  vurguUstu: "--vurgu-ustu",
  uyari: "--uyari",
  kritik: "--kritik",
  tamam: "--tamam",
};

/**
 * Resolves the token set of one palette for dark or light. Unknown ids (e.g. a settings file from a newer version)
 * fall back to RUBY / Tela so the app never ends up unstyled.
 * Bir paletin koyu ya da açık token kümesini çözer. Bilinmeyen kimlikler (ör. daha yeni sürümden kalan ayar dosyası)
 * RUBY / Tela'ya düşer; uygulama stilsiz kalmaz.
 */
export function tokenlariCoz(
  palet: string,
  koyu: boolean,
  rubySema: string = VARSAYILAN_PALET.rubySema,
  catppuccinTadi: string = VARSAYILAN_PALET.catppuccinTadi,
): Tokenlar {
  switch (palet) {
    case "everforest":
      return koyu ? EVERFOREST_KOYU : EVERFOREST_ACIK;
    case "catppuccin":
      if (!koyu) return CATPPUCCIN_LATTE;
      return CATPPUCCIN_KOYU[catppuccinTadi as CatppuccinTadi] ?? CATPPUCCIN_KOYU.mocha;
    case "gruvbox":
      return koyu ? GRUVBOX_KOYU : GRUVBOX_ACIK;
    case "nord":
      return koyu ? NORD_KOYU : NORD_ACIK;
    case "rosepine":
      return koyu ? ROSEPINE_KOYU : ROSEPINE_ACIK;
    case "tokyonight":
      return koyu ? TOKYONIGHT_KOYU : TOKYONIGHT_ACIK;
    default: {
      const sema = RUBY_SEMALARI[rubySema as RubySema] ?? RUBY_SEMALARI.tela;
      return koyu ? sema.koyu : sema.acik;
    }
  }
}

/** Whether the choice resolves to dark given the OS preference. / Seçimin, işletim sistemi tercihine göre koyu olup olmadığı. */
export function koyuMu(tema: Tema, sistemKoyu: boolean): boolean {
  return tema === "koyu" || (tema === "sistem" && sistemKoyu);
}

/**
 * Writes the tokens onto the root element together with `data-palet` / `data-tema`, so every component keeps using
 * `var(--...)` only. `color-scheme` follows the resolved mode so native controls (scrollbars, inputs) match.
 * Token'ları `data-palet` / `data-tema` ile birlikte kök öğeye yazar; bileşenler yalnızca `var(--...)` kullanmaya devam
 * eder. `color-scheme` çözülen kipi izler ki yerel denetimler (kaydırma çubuğu, girdi) uyumlu olsun.
 */
export function paletiUygula(kok: HTMLElement, secim: PaletSecimi, sistemKoyu: boolean): void {
  const koyu = koyuMu(secim.tema, sistemKoyu);
  const tokenlar = tokenlariCoz(secim.palet, koyu, secim.rubySema, secim.catppuccinTadi);
  for (const [alan, ad] of Object.entries(ALAN_ADLARI)) {
    kok.style.setProperty(ad, tokenlar[alan as keyof Tokenlar]);
  }
  kok.style.setProperty("color-scheme", koyu ? "dark" : "light");
  kok.dataset.palet = secim.palet;
  kok.dataset.tema = secim.tema;
}
