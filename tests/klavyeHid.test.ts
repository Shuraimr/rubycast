/**
 * Unit tests for KeyboardEvent.code -> USB HID mapping, HID report state, SPS codec parsing and
 * binary IPC framing. Run with Node 22: `node --test tests/klavyeHid.test.ts`.
 *
 * KeyboardEvent.code -> USB HID eşlemesi, HID rapor durumu, SPS kodek ayrıştırma ve ikili IPC
 * çerçeveleme birim testleri. Node 22 ile çalıştır: `node --test tests/klavyeHid.test.ts`.
 */

import test from "node:test";
import assert from "node:assert/strict";
import {
  DEGISIRICI_BITLERI,
  HID_TUS_KODLARI,
  HidKlavyeDurumu,
  degistiriciBitiBul,
  hidKoduBul,
} from "../src/lib/klavyeHid.ts";
import {
  IPC_BAYRAK_ANAHTAR,
  IPC_TUR_KARE,
  IPC_TUR_OTURUM,
  ipcPaketiAyristir,
  spsKodekMetni,
} from "../src/lib/videoCozucu.ts";

test("USB HID key usage codes match standard HID page 0x07", () => {
  assert.equal(hidKoduBul("KeyA"), 0x04);
  assert.equal(hidKoduBul("KeyZ"), 0x1d);
  assert.equal(hidKoduBul("Digit1"), 0x1e);
  assert.equal(hidKoduBul("Digit0"), 0x27);
  assert.equal(hidKoduBul("Enter"), 0x28);
  assert.equal(hidKoduBul("Escape"), 0x29);
  assert.equal(hidKoduBul("Backspace"), 0x2a);
  assert.equal(hidKoduBul("Tab"), 0x2b);
  assert.equal(hidKoduBul("Space"), 0x2c);
  assert.equal(hidKoduBul("BracketLeft"), 0x2f);
  assert.equal(hidKoduBul("BracketRight"), 0x30);
  assert.equal(hidKoduBul("Semicolon"), 0x33);
  assert.equal(hidKoduBul("Quote"), 0x34);
  assert.equal(hidKoduBul("Comma"), 0x36);
  assert.equal(hidKoduBul("Period"), 0x37);
  assert.equal(hidKoduBul("Slash"), 0x38);
  assert.equal(hidKoduBul("F1"), 0x3a);
  assert.equal(hidKoduBul("F12"), 0x45);
  assert.equal(hidKoduBul("ArrowRight"), 0x4f);
  assert.equal(hidKoduBul("ArrowLeft"), 0x50);
  assert.equal(hidKoduBul("ArrowDown"), 0x51);
  assert.equal(hidKoduBul("ArrowUp"), 0x52);
  assert.equal(hidKoduBul("IntlBackslash"), 0x64);
  assert.equal(hidKoduBul("UnknownCode"), undefined);

  // Every key code is distinct / Her tuş kodu benzersizdir
  const degerler = Object.values(HID_TUS_KODLARI);
  assert.equal(new Set(degerler).size, degerler.length);
});

test("USB HID modifier bits cover LCtrl..RGui including AltGr", () => {
  assert.equal(degistiriciBitiBul("ControlLeft"), 0x01);
  assert.equal(degistiriciBitiBul("ShiftLeft"), 0x02);
  assert.equal(degistiriciBitiBul("AltLeft"), 0x04);
  assert.equal(degistiriciBitiBul("MetaLeft"), 0x08);
  assert.equal(degistiriciBitiBul("ControlRight"), 0x10);
  assert.equal(degistiriciBitiBul("ShiftRight"), 0x20);
  assert.equal(degistiriciBitiBul("AltRight"), 0x40);
  assert.equal(degistiriciBitiBul("MetaRight"), 0x80);
  assert.equal(Object.keys(DEGISIRICI_BITLERI).length, 8);
});

test("HidKlavyeDurumu tracks modifiers, ignores repeats, caps at 6 keys and resets on blur", () => {
  const hid = new HidKlavyeDurumu();

  // AltGr + KeyQ (e.g. '@' on Turkish Q)
  assert.deepEqual(hid.bas("AltRight"), [0x40, 0, 0, 0, 0, 0, 0, 0]);
  // Repeat while held produces null (Android handles repeat natively)
  assert.equal(hid.bas("AltRight"), null);
  assert.deepEqual(hid.bas("KeyQ"), [0x40, 0, 0x14, 0, 0, 0, 0, 0]);
  assert.equal(hid.bas("KeyQ"), null);

  // Release KeyQ, AltGr stays held
  assert.deepEqual(hid.birak("KeyQ"), [0x40, 0, 0, 0, 0, 0, 0, 0]);

  // Focus loss clears everything with one all-zero report
  assert.deepEqual(hid.sifirla(), [0, 0, 0, 0, 0, 0, 0, 0]);
  // Second reset when already clear returns null
  assert.equal(hid.sifirla(), null);

  // 6-key rollover cap: 7th simultaneous key is ignored
  for (const code of ["KeyA", "KeyB", "KeyC", "KeyD", "KeyE", "KeyF"]) {
    assert.notEqual(hid.bas(code), null);
  }
  assert.equal(hid.bas("KeyG"), null);
  assert.deepEqual(hid.rapor(), [0, 0, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09]);
});

test("spsKodekMetni extracts avc1.PPCCLL from Annex B SPS NAL units", () => {
  // 4-byte start code + SPS NAL (0x67) + High profile (0x64) + constraint 0x00 + level 5.1 (0x33)
  const sps4 = new Uint8Array([0x00, 0x00, 0x00, 0x01, 0x67, 0x64, 0x00, 0x33, 0xac]);
  assert.equal(spsKodekMetni(sps4), "avc1.640033");

  // 3-byte start code + Baseline profile (0x42) + constraint 0xC0 + level 3.1 (0x1F)
  const sps3 = new Uint8Array([0x00, 0x00, 0x01, 0x67, 0x42, 0xc0, 0x1f, 0xda]);
  assert.equal(spsKodekMetni(sps3), "avc1.42C01F");

  // Fallback when no SPS is present
  assert.equal(spsKodekMetni(new Uint8Array([0x00, 0x00, 0x00, 0x01, 0x65, 0x88])), "avc1.640033");
});

test("ipcPaketiAyristir parses session and video frame binary IPC packets", () => {
  const oturumBuf = new ArrayBuffer(16);
  const oturumView = new DataView(oturumBuf);
  oturumView.setUint8(0, IPC_TUR_OTURUM);
  oturumView.setUint32(4, 1080, false);
  oturumView.setUint32(8, 2400, false);
  assert.deepEqual(ipcPaketiAyristir(oturumBuf), { tur: "oturum", genislik: 1080, yukseklik: 2400 });

  const kareBuf = new ArrayBuffer(20);
  const kareView = new DataView(kareBuf);
  kareView.setUint8(0, IPC_TUR_KARE);
  kareView.setUint8(1, IPC_BAYRAK_ANAHTAR);
  kareView.setUint32(8, 0, false);
  kareView.setUint32(12, 123456, false);
  new Uint8Array(kareBuf, 16).set([0, 0, 0, 1]);

  const parsed = ipcPaketiAyristir(kareBuf);
  assert.ok(parsed && parsed.tur === "kare");
  assert.equal(parsed.anahtar, true);
  assert.equal(parsed.anahtarBekle, false);
  assert.equal(parsed.ptsUs, 123456);
  assert.deepEqual(Array.from(parsed.veri), [0, 0, 0, 1]);
});
