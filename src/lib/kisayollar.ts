/**
 * In-app mirror shortcuts: modifier (M) + key -> phone action. The app listens itself while the mirror view is
 * shown (like a browser's own shortcuts), so it works on every Wayland desktop without compositor bindings.
 * Same keys as scrcpy's own shortcuts. M is Alt by default because GNOME/KDE/niri swallow Super.
 *
 * Uygulama içi yansıtma kısayolları: değiştirici (M) + tuş -> telefon eylemi. Yansıtma görünümü açıkken uygulama
 * tuşları kendisi dinler (tarayıcının kendi kısayolları gibi); böylece kompozitör ayarı gerekmeden her Wayland
 * masaüstünde çalışır. Tuşlar scrcpy'nin kendi kısayollarıyla aynıdır. M varsayılan olarak Alt: GNOME/KDE/niri
 * Super'i yutar.
 */

export type KisayolTusu = "alt" | "super";

export type KisayolEylemi = "geri" | "ana" | "son" | "sesArti" | "sesEksi" | "guc";

/** The single mapping table (physical `KeyboardEvent.code` -> action); change keys here only.
 *  Tek eşleme tablosu (fiziksel `KeyboardEvent.code` -> eylem); tuşlar yalnızca burada değişir. */
export const KISAYOL_TABLOSU: Readonly<Record<string, KisayolEylemi>> = {
  KeyB: "geri",
  Backspace: "geri",
  KeyH: "ana",
  KeyS: "son",
  ArrowUp: "sesArti",
  ArrowDown: "sesEksi",
  KeyP: "guc",
};

/** Actions that may repeat while the key is held (volume). / Tuş basılı tutulunca tekrarlanabilen eylemler (ses). */
const TEKRARLANABILIR: ReadonlySet<KisayolEylemi> = new Set(["sesArti", "sesEksi"]);

export function tekrarlanabilirMi(eylem: KisayolEylemi): boolean {
  return TEKRARLANABILIR.has(eylem);
}

/** Minimal slice of a KeyboardEvent so the matcher is testable without a DOM.
 *  Eşleştiricinin DOM olmadan sınanabilmesi için KeyboardEvent'in küçük bir dilimi. */
export interface TusOlayi {
  code: string;
  altKey: boolean;
  metaKey: boolean;
  ctrlKey: boolean;
  shiftKey: boolean;
  /** True while AltGr (Level 3 shift) is held. / AltGr (3. düzey) basılıyken true. */
  altGr: boolean;
}

/** Returns the action for `olay` when exactly the chosen modifier (and nothing else) is held, else `null`.
 *  Why "nothing else": Ctrl+Alt / AltGr combinations type symbols on Turkish Q and must stay phone input.
 *  Yalnızca seçilen değiştirici (başka bir şey değil) basılıyken `olay`'ın eylemini döndürür, yoksa `null`.
 *  Neden "başka bir şey değil": Türkçe Q'da Ctrl+Alt / AltGr birleşimleri simge yazar; telefon girdisi kalmalı. */
export function kisayolEylemiBul(olay: TusOlayi, tus: KisayolTusu): KisayolEylemi | null {
  if (olay.ctrlKey || olay.shiftKey || olay.altGr) return null;
  const dogruTus = tus === "alt" ? olay.altKey && !olay.metaKey : olay.metaKey && !olay.altKey;
  if (!dogruTus) return null;
  return KISAYOL_TABLOSU[olay.code] ?? null;
}

/** Physical key codes of the chosen modifier; not forwarded to the phone while shortcuts are on (AltGr stays).
 *  Seçilen değiştiricinin fiziksel tuş kodları; kısayollar açıkken telefona iletilmez (AltGr hariç). */
export function degistiriciKodlari(tus: KisayolTusu): readonly string[] {
  return tus === "alt" ? ["AltLeft"] : ["MetaLeft", "MetaRight"];
}
