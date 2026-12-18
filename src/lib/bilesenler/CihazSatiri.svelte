<script lang="ts">
  // Material 3 device list row: 64px height, 12px radius, 40×40 connection icon container,
  // Body L title, Body M subtitle, status chip and overflow (⋮) menu button.
  // Selected row fills with secondary-container and highlights its icon container with primary.
  // Material 3 cihaz satırı: 64px yükseklik, 12px köşe, 40×40 bağlantı ikonu kabı,
  // Body L başlık, Body M alt satır, durum çipi ve diğer işlemler (⋮) düğmesi.
  // Seçili satır ikincil kap rengini, ikon kabı ise birincil rengi alır.
  import type { Cihaz } from "../api";
  import { tr } from "../metin/tr";
  import { sonGorulmeBicimle } from "../zaman";
  import Ikon from "../ikonlar/Ikon.svelte";
  import type { IkonAdi } from "../ikonlar/yollar";
  import DurumCipi from "./DurumCipi.svelte";
  import IkonDugmesi from "./IkonDugmesi.svelte";

  interface Props {
    cihaz: Cihaz;
    secili: boolean;
    onsec: () => void;
    onyansit: () => void;
    ongoruntuAc: () => void;
    ondurdur: () => void;
    onkameraDurdur: () => void;
    oneslestir: (tetik: HTMLElement | null) => void;
    onbaglan: () => void;
  }

  let { cihaz, secili, onsec, onyansit, ongoruntuAc, ondurdur, onkameraDurdur, oneslestir, onbaglan }: Props = $props();

  let menuDugme = $state<HTMLButtonElement | null>(null);
  let menuEl = $state<HTMLDivElement | null>(null);
  let menuAcik = $state(false);
  let menuUst = $state(0);
  let menuSol = $state(0);

  const ayrinti = $derived.by(() => {
    if (cihaz.baglanti === "usb") {
      return `${tr.baglanti.usb} · ${cihaz.kimlik}`;
    }
    if (cihaz.durum === "ulasilamiyor") {
      const parcalar: string[] = [];
      if (cihaz.adres) parcalar.push(cihaz.adres);
      if (cihaz.sonGorulme) {
        parcalar.push(sonGorulmeBicimle(cihaz.sonGorulme));
      } else if (parcalar.length === 0) {
        parcalar.push(tr.baglanti.wifi);
      }
      return parcalar.join(" · ");
    }
    const parcalar: string[] = [];
    if (cihaz.adres) parcalar.push(cihaz.adres);
    if (cihaz.durum === "eslesmemis" || cihaz.durum === "eslestirmeBekliyor") {
      parcalar.push(tr.baglanti.ilkKezGoruluyor);
    } else {
      parcalar.push(tr.baglanti.wifi);
    }
    return parcalar.join(" · ");
  });

  interface MenuOgesi {
    kimlik: string;
    etiket: string;
    ikon: IkonAdi;
    calistir: () => void;
  }

  const menuOgeleri = $derived.by((): MenuOgesi[] => {
    const ogeler: MenuOgesi[] = [];
    if (cihaz.durum === "hazir") {
      ogeler.push({ kimlik: "yansit", etiket: tr.eylem.yansit, ikon: "oynat", calistir: onyansit });
    } else if (cihaz.durum === "yansitiliyor") {
      ogeler.push({ kimlik: "goruntuAc", etiket: tr.eylem.goruntuyeDon, ikon: "oynat", calistir: ongoruntuAc });
      ogeler.push({ kimlik: "durdur", etiket: tr.eylem.durdur, ikon: "kapat", calistir: ondurdur });
    } else if (cihaz.durum === "kamerada") {
      ogeler.push({ kimlik: "kameraDurdur", etiket: tr.eylem.kamerayiDurdur, ikon: "kapat", calistir: onkameraDurdur });
    } else if (cihaz.durum === "eslesmemis" || cihaz.durum === "eslestirmeBekliyor") {
      ogeler.push({
        kimlik: "eslestir",
        etiket: tr.eylem.eslestir,
        ikon: "anahtar",
        calistir: () => oneslestir(menuDugme),
      });
    } else if (cihaz.durum === "ulasilamiyor") {
      ogeler.push({ kimlik: "baglan", etiket: tr.eylem.baglan, ikon: "baglanti", calistir: onbaglan });
    }

    if (!secili || ogeler.length === 0) {
      ogeler.push({ kimlik: "sec", etiket: tr.eylem.ayrintilar, ikon: "telefon", calistir: onsec });
    }
    return ogeler;
  });

  function menuKonumla() {
    if (!menuDugme) return;
    const kenar = 12;
    const r = menuDugme.getBoundingClientRect();
    const w = menuEl?.offsetWidth ?? 180;
    const h = menuEl?.offsetHeight ?? 56;
    const vw = window.innerWidth;
    const vh = window.innerHeight;

    let sol = r.right - w;
    sol = Math.max(kenar, Math.min(sol, vw - w - kenar));

    let ust = r.bottom + 4;
    if (ust + h > vh - kenar && r.top - 4 - h >= kenar) {
      ust = r.top - 4 - h;
    } else {
      ust = Math.max(kenar, Math.min(ust, vh - h - kenar));
    }

    menuSol = Math.round(sol);
    menuUst = Math.round(ust);
  }

  $effect(() => {
    if (!menuAcik) return;
    menuKonumla();
    const raf = requestAnimationFrame(menuKonumla);

    const disari = (olay: PointerEvent) => {
      const hedef = olay.target as Node | null;
      if (!hedef) return;
      if (menuEl?.contains(hedef) || menuDugme?.contains(hedef)) return;
      menuAcik = false;
    };
    const tus = (olay: KeyboardEvent) => {
      if (olay.key === "Escape") {
        olay.stopPropagation();
        menuAcik = false;
      }
    };
    const boyut = () => menuKonumla();

    window.addEventListener("pointerdown", disari, true);
    window.addEventListener("keydown", tus, true);
    window.addEventListener("resize", boyut);

    return () => {
      cancelAnimationFrame(raf);
      window.removeEventListener("pointerdown", disari, true);
      window.removeEventListener("keydown", tus, true);
      window.removeEventListener("resize", boyut);
    };
  });

  function satirTikla(olay: MouseEvent) {
    // Clicking the overflow button or its menu must not double-trigger row selection.
    // Diğer işlemler düğmesine ya da menüsüne tıklayınca satır seçimiyle çakışmasın.
    if ((olay.target as HTMLElement | null)?.closest(".satir-menu-kap")) return;
    onsec();
  }

  function satirTus(olay: KeyboardEvent) {
    if (olay.key === "Enter" || olay.key === " ") {
      olay.preventDefault();
      onsec();
    }
  }

  function ogeSec(oge: MenuOgesi) {
    menuAcik = false;
    oge.calistir();
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_to_interactive_role -->
<div
  class="satir"
  class:secili
  role="option"
  tabindex="0"
  aria-selected={secili}
  onclick={satirTikla}
  onkeydown={satirTus}
>
  <div class="simge-kutu" class:secili aria-hidden="true">
    <Ikon ad={cihaz.baglanti === "usb" ? "usb" : "wifi"} boyut={24} kalinlik={1.75} />
  </div>

  <div class="bilgi">
    <div class="ad m3-body-l">{cihaz.ad}</div>
    <div class="ayrinti m3-body-m">{ayrinti}</div>
  </div>

  <div class="sag">
    <DurumCipi durum={cihaz.durum} />

    <div class="satir-menu-kap">
      <IkonDugmesi
        bind:el={menuDugme}
        ikon="dahaFazla"
        etiket={tr.eylem.dahaFazla}
        onclick={() => (menuAcik = !menuAcik)}
      />

      {#if menuAcik}
        <div
          bind:this={menuEl}
          class="menu"
          role="menu"
          aria-label={cihaz.ad}
          style="top: {menuUst}px; left: {menuSol}px;"
        >
          {#each menuOgeleri as oge (oge.kimlik)}
            <button type="button" role="menuitem" class="menu-oge m3-body-m" onclick={() => ogeSec(oge)}>
              <Ikon ad={oge.ikon} boyut={18} />
              <span>{oge.etiket}</span>
            </button>
          {/each}
        </div>
      {/if}
    </div>
  </div>
</div>

<style>
  .satir {
    position: relative;
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 64px;
    padding: 8px 12px;
    border-radius: var(--sekil-m);
    background: transparent;
    color: var(--m3-on-surface);
    cursor: pointer;
    transition:
      background-color var(--sure-kisa) var(--egri-standart),
      color var(--sure-kisa) var(--egri-standart);
  }

  /* M3 state layer / M3 durum katmanı */
  .satir::before {
    content: "";
    position: absolute;
    inset: 0;
    border-radius: inherit;
    pointer-events: none;
    background: transparent;
    transition: background-color var(--sure-kisa) var(--egri-standart);
  }

  .satir:hover::before {
    background: color-mix(in srgb, currentColor 8%, transparent);
  }

  .satir:focus-visible::before {
    background: color-mix(in srgb, currentColor 10%, transparent);
  }

  .satir:active::before {
    background: color-mix(in srgb, currentColor 12%, transparent);
  }

  .satir.secili {
    background: var(--m3-secondary-container);
    color: var(--m3-on-secondary-container);
  }

  .simge-kutu {
    position: relative;
    display: flex;
    align-items: center;
    justify-content: center;
    width: 40px;
    height: 40px;
    border-radius: var(--sekil-m);
    background: var(--m3-surface-container-high);
    color: var(--m3-on-surface-variant);
    flex-shrink: 0;
    transition:
      background-color var(--sure-kisa) var(--egri-standart),
      color var(--sure-kisa) var(--egri-standart);
  }

  .simge-kutu.secili {
    background: var(--m3-primary);
    color: var(--m3-on-primary);
  }

  .bilgi {
    position: relative;
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }

  .ad {
    color: inherit;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .ayrinti {
    color: var(--m3-on-surface-variant);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .satir.secili .ayrinti {
    color: var(--m3-on-secondary-container);
    opacity: 0.85;
  }

  .sag {
    position: relative;
    display: flex;
    align-items: center;
    gap: 4px;
    flex-shrink: 0;
  }

  .satir-menu-kap {
    display: inline-flex;
  }

  .menu {
    position: fixed;
    z-index: 70;
    min-width: 176px;
    padding: 4px 0;
    border-radius: var(--sekil-xs);
    background: var(--m3-surface-container-high);
    box-shadow: var(--kat-2);
    display: flex;
    flex-direction: column;
  }

  .menu-oge {
    position: relative;
    display: flex;
    align-items: center;
    gap: 12px;
    width: 100%;
    min-height: 44px;
    padding: 0 16px;
    color: var(--m3-on-surface);
    text-align: left;
    white-space: nowrap;
  }

  .menu-oge::before {
    content: "";
    position: absolute;
    inset: 0;
    pointer-events: none;
    background: transparent;
    transition: background-color var(--sure-kisa) var(--egri-standart);
  }

  .menu-oge:hover::before {
    background: color-mix(in srgb, currentColor 8%, transparent);
  }

  .menu-oge:focus-visible {
    outline-offset: -2px;
  }

  .menu-oge:focus-visible::before {
    background: color-mix(in srgb, currentColor 10%, transparent);
  }

  .menu-oge:active::before {
    background: color-mix(in srgb, currentColor 12%, transparent);
  }
</style>
