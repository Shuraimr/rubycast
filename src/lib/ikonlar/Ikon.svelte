<script lang="ts">
  // Renders a 24px stroke icon from `yollar.ts` using `currentColor`.
  // `yollar.ts` içinden 24px çizgi ikonu `currentColor` ile çizer.
  import { ikonYollari, type IkonAdi } from "./yollar";

  interface Props {
    ad: IkonAdi;
    boyut?: number;
    kalinlik?: number;
  }

  let { ad, boyut = 18, kalinlik = 1.8 }: Props = $props();
  const parcalar = $derived(ikonYollari[ad]);
</script>

<svg
  width={boyut}
  height={boyut}
  viewBox="0 0 24 24"
  fill="none"
  stroke="currentColor"
  stroke-width={kalinlik}
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
  class="ikon"
>
  {#each parcalar as p}
    {#if p.t === "path"}
      <path d={p.d} />
    {:else if p.t === "circle"}
      <circle cx={p.cx} cy={p.cy} r={p.r} />
    {:else if p.t === "rect"}
      <rect x={p.x} y={p.y} width={p.width} height={p.height} rx={p.rx} />
    {:else if p.t === "line"}
      <line x1={p.x1} y1={p.y1} x2={p.x2} y2={p.y2} />
    {:else if p.t === "polyline"}
      <polyline points={p.points} />
    {:else if p.t === "polygon"}
      <polygon points={p.points} />
    {/if}
  {/each}
</svg>

<style>
  .ikon {
    display: block;
    flex-shrink: 0;
  }
</style>
