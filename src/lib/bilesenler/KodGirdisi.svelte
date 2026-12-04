<script lang="ts">
  // Six individual Material 3 outlined numeric boxes (56px height, 4px radius, 1px outline, 2px primary on focus)
  // for Android's 6-digit wireless pairing code. Preserves paste distribution, digit filtering and arrow navigation.
  // Android'in 6 haneli kablosuz eşleştirme kodu için 6 ayrı Material 3 çizgili rakam kutusu
  // (56px yükseklik, 4px köşe, 1px çerçeve, odakta 2px birincil). Yapıştırma ve klavye gezintisini korur.
  import { tr } from "../metin/tr";

  interface Props {
    deger: string;
    etiket?: string;
    devreDisi?: boolean;
    otomatikOdak?: boolean;
    onchange: (yeni: string) => void;
    onenter?: () => void;
  }

  let {
    deger,
    etiket = tr.eslestirme.kodEtiket,
    devreDisi = false,
    otomatikOdak = true,
    onchange,
    onenter,
  }: Props = $props();

  let kutular = $state<(HTMLInputElement | null)[]>([null, null, null, null, null, null]);

  const haneler = $derived(Array.from({ length: 6 }, (_, i) => deger[i] ?? ""));

  $effect(() => {
    if (otomatikOdak && !devreDisi) {
      kutular[0]?.focus();
    }
  });

  function guncelle(dizi: string[]) {
    onchange(dizi.join(""));
  }

  function odakla(indeks: number) {
    const hedef = Math.max(0, Math.min(5, indeks));
    kutular[hedef]?.focus();
    kutular[hedef]?.select();
  }

  function girdi(indeks: number, olay: Event) {
    const alan = olay.currentTarget as HTMLInputElement;
    const rakamlar = alan.value.replace(/\D/g, "");
    const dizi = [...haneler];

    if (!rakamlar) {
      dizi[indeks] = "";
      guncelle(dizi);
      return;
    }

    // Handle multi-digit input (e.g. mobile autofill or paste via input event).
    // Birden çok rakam girilirse (ör. yapıştırma) sonraki kutulara dağıt.
    for (let k = 0; k < rakamlar.length && indeks + k < 6; k++) {
      dizi[indeks + k] = rakamlar[k];
    }
    guncelle(dizi);
    const sonraki = Math.min(5, indeks + rakamlar.length);
    odakla(sonraki);
  }

  function tusBas(indeks: number, olay: KeyboardEvent) {
    if (olay.key === "Backspace") {
      olay.preventDefault();
      const dizi = [...haneler];
      if (dizi[indeks]) {
        dizi[indeks] = "";
        guncelle(dizi);
      } else if (indeks > 0) {
        dizi[indeks - 1] = "";
        guncelle(dizi);
        odakla(indeks - 1);
      }
    } else if (olay.key === "ArrowLeft" && indeks > 0) {
      olay.preventDefault();
      odakla(indeks - 1);
    } else if (olay.key === "ArrowRight" && indeks < 5) {
      olay.preventDefault();
      odakla(indeks + 1);
    } else if (olay.key === "Enter") {
      onenter?.();
    }
  }

  function yapistir(indeks: number, olay: ClipboardEvent) {
    const metin = olay.clipboardData?.getData("text") ?? "";
    const rakamlar = metin.replace(/\D/g, "").slice(0, 6);
    if (!rakamlar) return;
    olay.preventDefault();
    const dizi = [...haneler];
    const baslangic = rakamlar.length === 6 ? 0 : indeks;
    for (let k = 0; k < rakamlar.length && baslangic + k < 6; k++) {
      dizi[baslangic + k] = rakamlar[k];
    }
    guncelle(dizi);
    odakla(Math.min(5, baslangic + rakamlar.length));
  }
</script>

<div class="kod-alan" role="group" aria-label={etiket}>
  {#if etiket}
    <span class="etiket m3-body-s">{etiket}</span>
  {/if}
  <div class="kod-satir">
    {#each haneler as hane, i (i)}
      <input
        bind:this={kutular[i]}
        type="text"
        inputmode="numeric"
        autocomplete="one-time-code"
        maxlength={6}
        value={hane}
        disabled={devreDisi}
        aria-label={tr.eslestirme.haneEtiketi(i + 1)}
        class="hane"
        oninput={(e) => girdi(i, e)}
        onkeydown={(e) => tusBas(i, e)}
        onpaste={(e) => yapistir(i, e)}
      />
    {/each}
  </div>
</div>

<style>
  .kod-alan {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .etiket {
    color: var(--m3-on-surface-variant);
    transition: color var(--sure-kisa) var(--egri-standart);
  }

  .kod-alan:focus-within .etiket {
    color: var(--m3-primary);
  }

  .kod-satir {
    display: grid;
    grid-template-columns: repeat(6, 1fr);
    gap: 8px;
  }

  .hane {
    width: 100%;
    height: 56px;
    border-radius: var(--sekil-xs);
    border: 1px solid var(--m3-outline);
    background: transparent;
    color: var(--m3-on-surface);
    text-align: center;
    font-family: var(--yazi-kod);
    font-size: 20px;
    font-weight: 500;
    caret-color: var(--m3-primary);
    transition:
      border-color var(--sure-kisa) var(--egri-standart),
      box-shadow var(--sure-kisa) var(--egri-standart);
  }

  .hane:hover:not(:disabled) {
    border-color: var(--m3-on-surface);
  }

  /* 2px primary border on focus without shifting layout / Odakta düzeni kaydırmadan 2px birincil çerçeve */
  .hane:focus {
    outline: none;
    border-color: var(--m3-primary);
    box-shadow: inset 0 0 0 1px var(--m3-primary);
  }

  .hane:disabled {
    opacity: 0.38;
  }
</style>
