/**
 * Physical key (`KeyboardEvent.code`) to USB HID Keyboard Usage ID (Page 0x07) mapping and 8-byte
 * HID input report state tracker for scrcpy's UHID virtual keyboard ("rubycast").
 *
 * Why `KeyboardEvent.code` instead of `KeyboardEvent.key`: `code` identifies the physical key on the
 * keyboard independent of the PC's active layout, so Android applies its own physical keyboard layout
 * (e.g. Turkish Q/F) and produces ç, ğ, ı, İ, ö, ş, ü and AltGr symbols cleanly.
 *
 * Fiziksel tuş (`KeyboardEvent.code`) → USB HID Klavye Kullanım Kodu (Sayfa 0x07) eşlemesi ve
 * scrcpy'nin sanal UHID klavyesi ("rubycast") için 8 baytlık HID giriş raporu durum izleyicisi.
 *
 * Neden `KeyboardEvent.key` yerine `KeyboardEvent.code`: `code` bilgisayarın etkin düzeninden bağımsız
 * olarak fiziksel tuşu verir; böylece telefon kendi fiziksel klavye düzenini (ör. Türkçe Q/F) uygular
 * ve ç, ğ, ı, İ, ö, ş, ü ile AltGr simgeleri sorunsuz üretilir.
 */

/** Modifier bitmask positions in byte 0 of the 8-byte USB HID boot keyboard report.
 *  8 baytlık USB HID klavye raporunun 0. baytındaki değiştirici bit konumları. */
export const DEGISIRICI_BITLERI: Readonly<Record<string, number>> = {
  ControlLeft: 0x01,
  ShiftLeft: 0x02,
  AltLeft: 0x04,
  MetaLeft: 0x08,
  ControlRight: 0x10,
  ShiftRight: 0x20,
  AltRight: 0x40, // AltGr on Turkish Q / Türkçe Q'da AltGr
  MetaRight: 0x80,
};

/** Physical DOM `KeyboardEvent.code` -> USB HID Keyboard/Keypad Usage ID (0x04..0x65).
 *  Fiziksel DOM `KeyboardEvent.code` → USB HID Klavye Kullanım Kodu (0x04..0x65). */
export const HID_TUS_KODLARI: Readonly<Record<string, number>> = {
  KeyA: 0x04,
  KeyB: 0x05,
  KeyC: 0x06,
  KeyD: 0x07,
  KeyE: 0x08,
  KeyF: 0x09,
  KeyG: 0x0a,
  KeyH: 0x0b,
  KeyI: 0x0c,
  KeyJ: 0x0d,
  KeyK: 0x0e,
  KeyL: 0x0f,
  KeyM: 0x10,
  KeyN: 0x11,
  KeyO: 0x12,
  KeyP: 0x13,
  KeyQ: 0x14,
  KeyR: 0x15,
  KeyS: 0x16,
  KeyT: 0x17,
  KeyU: 0x18,
  KeyV: 0x19,
  KeyW: 0x1a,
  KeyX: 0x1b,
  KeyY: 0x1c,
  KeyZ: 0x1d,

  Digit1: 0x1e,
  Digit2: 0x1f,
  Digit3: 0x20,
  Digit4: 0x21,
  Digit5: 0x22,
  Digit6: 0x23,
  Digit7: 0x24,
  Digit8: 0x25,
  Digit9: 0x26,
  Digit0: 0x27,

  Enter: 0x28,
  Escape: 0x29,
  Backspace: 0x2a,
  Tab: 0x2b,
  Space: 0x2c,
  Minus: 0x2d,
  Equal: 0x2e,
  BracketLeft: 0x2f,
  BracketRight: 0x30,
  Backslash: 0x31,
  IntlHash: 0x32,
  Semicolon: 0x33,
  Quote: 0x34,
  Backquote: 0x35,
  Comma: 0x36,
  Period: 0x37,
  Slash: 0x38,
  CapsLock: 0x39,

  F1: 0x3a,
  F2: 0x3b,
  F3: 0x3c,
  F4: 0x3d,
  F5: 0x3e,
  F6: 0x3f,
  F7: 0x40,
  F8: 0x41,
  F9: 0x42,
  F10: 0x43,
  F11: 0x44,
  F12: 0x45,

  PrintScreen: 0x46,
  ScrollLock: 0x47,
  Pause: 0x48,
  Insert: 0x49,
  Home: 0x4a,
  PageUp: 0x4b,
  Delete: 0x4c,
  End: 0x4d,
  PageDown: 0x4e,
  ArrowRight: 0x4f,
  ArrowLeft: 0x50,
  ArrowDown: 0x51,
  ArrowUp: 0x52,

  NumLock: 0x53,
  NumpadDivide: 0x54,
  NumpadMultiply: 0x55,
  NumpadSubtract: 0x56,
  NumpadAdd: 0x57,
  NumpadEnter: 0x58,
  Numpad1: 0x59,
  Numpad2: 0x5a,
  Numpad3: 0x5b,
  Numpad4: 0x5c,
  Numpad5: 0x5d,
  Numpad6: 0x5e,
  Numpad7: 0x5f,
  Numpad8: 0x60,
  Numpad9: 0x61,
  Numpad0: 0x62,
  NumpadDecimal: 0x63,

  IntlBackslash: 0x64,
  ContextMenu: 0x65,
};

/** Returns the USB HID usage ID for a non-modifier `KeyboardEvent.code`, or `undefined`.
 *  Değiştirici olmayan bir `KeyboardEvent.code` için USB HID kullanım kodunu döndürür. */
export function hidKoduBul(code: string): number | undefined {
  return HID_TUS_KODLARI[code];
}

/** Returns the modifier bit for a modifier `KeyboardEvent.code`, or `0`.
 *  Bir değiştirici `KeyboardEvent.code` için bit maskesini döndürür, değilse `0`. */
export function degistiriciBitiBul(code: string): number {
  return DEGISIRICI_BITLERI[code] ?? 0;
}

/**
 * Tracks currently pressed modifiers and up to 6 simultaneous keys, producing standard 8-byte USB HID
 * keyboard input reports `[modifiers, 0, k0, k1, k2, k3, k4, k5]`.
 *
 * Şu an basılı değiştiricileri ve en çok 6 eşzamanlı tuşu izler; standart 8 baytlık USB HID klavye
 * giriş raporu üretir `[değiştiriciler, 0, k0, k1, k2, k3, k4, k5]`.
 */
export class HidKlavyeDurumu {
  private degistiriciler = 0;
  private tuslar: number[] = [];

  /** Handles `keydown` for `code`. Returns an 8-byte report if state changed, or `null` (unknown/already held).
   *  `keydown` olayını işler. Durum değiştiyse 8 baytlık rapor, aksi hâlde `null` döndürür. */
  bas(code: string): number[] | null {
    const bit = degistiriciBitiBul(code);
    if (bit !== 0) {
      if ((this.degistiriciler & bit) !== 0) return null;
      this.degistiriciler |= bit;
      return this.rapor();
    }
    const hid = hidKoduBul(code);
    if (hid === undefined) return null;
    if (this.tuslar.includes(hid)) return null;
    if (this.tuslar.length >= 6) return null;
    this.tuslar.push(hid);
    return this.rapor();
  }

  /** Handles `keyup` for `code`. Returns an 8-byte report if state changed, or `null`.
   *  `keyup` olayını işler. Durum değiştiyse 8 baytlık rapor, aksi hâlde `null` döndürür. */
  birak(code: string): number[] | null {
    const bit = degistiriciBitiBul(code);
    if (bit !== 0) {
      if ((this.degistiriciler & bit) === 0) return null;
      this.degistiriciler &= ~bit;
      return this.rapor();
    }
    const hid = hidKoduBul(code);
    if (hid === undefined) return null;
    const indeks = this.tuslar.indexOf(hid);
    if (indeks === -1) return null;
    this.tuslar.splice(indeks, 1);
    return this.rapor();
  }

  /** Releases every held key and modifier (called on focus loss so no key gets stuck on the phone).
   *  Returns an all-zero 8-byte report if anything was held, or `null` if already clear.
   *  Basılı bütün tuş ve değiştiricileri bırakır (odak kaybında telefonda tuş takılı kalmasın diye).
   *  Basılı bir şey vardıysa tamamı sıfır 8 baytlık rapor, yoksa `null` döndürür. */
  sifirla(): number[] | null {
    if (this.degistiriciler === 0 && this.tuslar.length === 0) return null;
    this.degistiriciler = 0;
    this.tuslar = [];
    return [0, 0, 0, 0, 0, 0, 0, 0];
  }

  /** Produces the current 8-byte HID report array. / Güncel 8 baytlık HID rapor dizisini üretir. */
  rapor(): number[] {
    return [
      this.degistiriciler,
      0,
      this.tuslar[0] ?? 0,
      this.tuslar[1] ?? 0,
      this.tuslar[2] ?? 0,
      this.tuslar[3] ?? 0,
      this.tuslar[4] ?? 0,
      this.tuslar[5] ?? 0,
    ];
  }
}
