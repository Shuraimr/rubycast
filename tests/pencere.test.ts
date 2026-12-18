/**
 * Unit tests for the mirror window sizing maths. Run with Node 22: `node --test tests/pencere.test.ts`.
 * Yansıtma penceresi boyutlandırma hesabının birim testleri. Node 22 ile çalıştır: `node --test tests/pencere.test.ts`.
 */

import test from "node:test";
import assert from "node:assert/strict";
import { DAR_PENCERE_PX, EN_AZ_YUKSEKLIK, YAN_PAYI, darPencereMi, seritliPencereBoyutu } from "../src/lib/pencere.ts";

const monitor = { genislik: 1920, yukseklik: 1080 };

test("dikey telefon: genislik = goruntu genisligi + 4 + 44 + 4 + 4", () => {
  // 864x1920 phone, window 800 tall -> picture 792 tall, 792 * 864/1920 = 356.4 wide.
  // 864x1920 telefon, pencere 800 yüksek -> görüntü 792 yüksek, 792 * 864/1920 = 356,4 geniş.
  const b = seritliPencereBoyutu(864, 1920, 800, monitor);
  assert.equal(b.yukseklik, 800);
  assert.equal(b.genislik, Math.round(792 * (864 / 1920) + YAN_PAYI));
  assert.equal(YAN_PAYI, 56);
});

test("yukseklik ekranin %90'ini gecmez", () => {
  const b = seritliPencereBoyutu(1080, 2400, 5000, monitor);
  assert.equal(b.yukseklik, Math.round(1080 * 0.9));
});

test("yatay goruntu: pencere ekran genisliginin %90'ina sigar, oran korunur", () => {
  const b = seritliPencereBoyutu(2400, 1080, 1000, monitor);
  assert.ok(b.genislik <= 1920 * 0.9 + 1);
  // Picture aspect ratio is preserved within rounding. / Görüntü oranı yuvarlama payıyla korunur.
  const g = b.genislik - YAN_PAYI;
  const y = b.yukseklik - 8;
  assert.ok(Math.abs(g / y - 2400 / 1080) < 0.02 || b.yukseklik === EN_AZ_YUKSEKLIK);
});

test("monitor bilinmiyorsa mevcut yukseklik korunur", () => {
  const b = seritliPencereBoyutu(1080, 2400, 900, null);
  assert.equal(b.yukseklik, 900);
});

test("dar duzen esigi: 640 alti dar, 640 ve ustu iki bolmeli", () => {
  assert.equal(DAR_PENCERE_PX, 640);
  assert.equal(darPencereMi(639), true);
  assert.equal(darPencereMi(640), false);
  assert.equal(darPencereMi(1280), false);
  // Not measured yet (0) must not flash the narrow layout. / Ölçülmedi (0) dar düzeni göstermemeli.
  assert.equal(darPencereMi(0), false);
});
