/**
 * Window sizing for the mirror view: the window wraps around the phone instead of leaving wide empty margins.
 * The maths is a pure function (`seritliPencereBoyutu`) so it can be unit-tested without Tauri; the small wrappers
 * below talk to the Tauri window API.
 *
 * Yansıtma görünümü için pencere boyutlandırma: pencere, geniş boş kenarlar bırakmak yerine telefona sarılır.
 * Hesap saf bir işlevdir (`seritliPencereBoyutu`), böylece Tauri olmadan birim testi yapılabilir; aşağıdaki küçük
 * sarmalayıcılar Tauri pencere API'siyle konuşur.
 */

import { currentMonitor, getCurrentWindow, LogicalSize } from "@tauri-apps/api/window";

/** Gap around the picture and between picture and toolbar, in px. / Görüntü çevresindeki ve görüntü ile şerit arasındaki boşluk (px). */
export const KENAR = 4;
/** Toolbar width in px (36px button + 4px padding each side). / Şerit genişliği (36px düğme + iki yanda 4px dolgu). */
export const SERIT_GENISLIGI = 44;
/** Everything in the window width that is not the picture: left gap + gap to the toolbar + toolbar + right gap. */
/** Pencere genişliğinde görüntü dışında kalan her şey: sol boşluk + şeride boşluk + şerit + sağ boşluk. */
export const YAN_PAYI = KENAR + KENAR + SERIT_GENISLIGI + KENAR;
/** Smallest window height in the mirror view: the toolbar's 12 buttons and 4 separators must fit without scrolling. */
/** Yansıtma görünümünde en küçük pencere yüksekliği: şeridin 12 düğmesi ve 4 ayırıcısı kaydırmadan sığmalı. */
export const EN_AZ_YUKSEKLIK = 500;
/** Smallest window width in the mirror view. / Yansıtma görünümünde en küçük pencere genişliği. */
export const EN_AZ_GENISLIK = 200;
/** Share of the monitor the window may fill. / Pencerenin kaplayabileceği ekran payı. */
export const EKRAN_PAYI = 0.9;

/** Normal (device list) minimum size; mirrors `minWidth`/`minHeight` in tauri.conf.json. */
/** Normal (cihaz listesi) en küçük boyut; tauri.conf.json'daki `minWidth`/`minHeight` ile aynı. */
export const NORMAL_EN_AZ = { genislik: 360, yukseklik: 520 } as const;

/**
 * Window widths below this many logical px use the one-column ("narrow") layout of the device screen: list first,
 * detail full width after a tap. At or above it the two-pane layout stays. One constant for the whole app.
 * Bu mantıksal px genişliğinin altındaki pencereler cihaz ekranında tek sütunlu ("dar") düzeni kullanır: önce liste,
 * dokununca tam genişlikte ayrıntı. Eşikte ve üstünde iki bölmeli düzen kalır. Bütün uygulama için tek sabit.
 */
export const DAR_PENCERE_PX = 640;

/** True when a window of this width gets the narrow layout. / Bu genişlikteki pencere dar düzen alır mı. */
export function darPencereMi(genislik: number): boolean {
  // A width of 0 means "not measured yet" (before the first layout), which must not flash the narrow layout.
  // 0 genişlik "henüz ölçülmedi" demektir (ilk yerleşimden önce); dar düzen göz kırpmasın.
  return genislik > 0 && genislik < DAR_PENCERE_PX;
}

export interface Boyut {
  genislik: number;
  yukseklik: number;
}

/**
 * Window size (logical px) that hugs a phone picture of `ekranG` x `ekranY`.
 * Height = current window height, but never above 90% of the monitor; width = picture width + 4 + 44 + 4 + 4, where the
 * picture is as tall as the window minus the 4px gaps. A very wide picture (landscape) is shrunk until the whole window
 * fits 90% of the monitor width, and the height follows it so the aspect ratio stays exact.
 *
 * Bir telefon görüntüsüne (`ekranG` x `ekranY`) sarılan pencere boyutu (mantıksal px).
 * Yükseklik = mevcut pencere yüksekliği, ama ekranın %90'ını geçmez; genişlik = görüntü genişliği + 4 + 44 + 4 + 4;
 * görüntü, pencere eksi 4px boşluklar kadar yüksektir. Çok geniş görüntü (yatay) bütün pencere ekran genişliğinin %90'ına
 * sığana dek küçültülür ve en-boy oranı bozulmasın diye yükseklik onu izler.
 */
export function seritliPencereBoyutu(
  ekranG: number,
  ekranY: number,
  mevcutYukseklik: number,
  monitor: Boyut | null,
): Boyut {
  const enBoy = ekranG / ekranY;
  const maksY = monitor ? monitor.yukseklik * EKRAN_PAYI : Number.POSITIVE_INFINITY;
  const maksG = monitor ? monitor.genislik * EKRAN_PAYI : Number.POSITIVE_INFINITY;

  let yukseklik = Math.max(EN_AZ_YUKSEKLIK, Math.min(mevcutYukseklik, maksY));
  let goruntuY = yukseklik - KENAR * 2;
  let goruntuG = goruntuY * enBoy;

  if (goruntuG + YAN_PAYI > maksG) {
    goruntuG = Math.max(EN_AZ_GENISLIK, maksG - YAN_PAYI);
    goruntuY = goruntuG / enBoy;
    yukseklik = Math.max(EN_AZ_YUKSEKLIK, Math.min(goruntuY + KENAR * 2, maksY));
  }

  return {
    genislik: Math.max(EN_AZ_GENISLIK, Math.round(goruntuG + YAN_PAYI)),
    yukseklik: Math.round(yukseklik),
  };
}

/** The window size to put back when the mirror view closes. / Yansıtma kapanınca geri konacak pencere boyutu. */
export interface PencereHatirasi {
  boyut: Boyut;
}

/**
 * Lowers the minimum size (a phone window is narrower than the device list's 720px minimum) and resizes the window
 * around the picture. Returns the size the window had before so the caller can restore it; `onceki` is passed on
 * later calls (rotation) so the original size is remembered only once.
 *
 * En küçük boyutu düşürür (telefon penceresi cihaz listesinin 720px alt sınırından dardır) ve pencereyi görüntüye
 * sarar. Pencerenin önceki boyutunu döndürür ki çağıran geri koyabilsin; `onceki` sonraki çağrılarda (döndürme)
 * verilir, böylece asıl boyut yalnızca bir kez hatırlanır.
 */
export async function pencereyiTelefonaSar(
  ekranG: number,
  ekranY: number,
  onceki: PencereHatirasi | null,
): Promise<PencereHatirasi> {
  const pencere = getCurrentWindow();
  const olcek = await pencere.scaleFactor();
  const simdi = (await pencere.innerSize()).toLogical(olcek);
  const hatira: PencereHatirasi = onceki ?? { boyut: { genislik: simdi.width, yukseklik: simdi.height } };

  const monitor = await currentMonitor();
  const monitorBoyutu = monitor
    ? (() => {
        const m = monitor.size.toLogical(monitor.scaleFactor);
        return { genislik: m.width, yukseklik: m.height };
      })()
    : null;

  // Keep the CURRENT height (not the remembered one) so a height the user dragged to meanwhile is respected.
  // MEVCUT yüksekliği koru (hatırlanan değil), böylece kullanıcının bu arada sürüklediği yükseklik saygı görür.
  const hedef = seritliPencereBoyutu(ekranG, ekranY, simdi.height, monitorBoyutu);
  await pencere.setMinSize(new LogicalSize(EN_AZ_GENISLIK, EN_AZ_YUKSEKLIK));
  await pencere.setSize(new LogicalSize(hedef.genislik, hedef.yukseklik));
  return hatira;
}

/** Puts the window back to the size it had before the mirror view. / Pencereyi yansıtmadan önceki boyuta geri koyar. */
export async function pencereyiGeriYukle(hatira: PencereHatirasi): Promise<void> {
  const pencere = getCurrentWindow();
  await pencere.setMinSize(new LogicalSize(NORMAL_EN_AZ.genislik, NORMAL_EN_AZ.yukseklik));
  await pencere.setSize(new LogicalSize(hatira.boyut.genislik, hatira.boyut.yukseklik));
}
