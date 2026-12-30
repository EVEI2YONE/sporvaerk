<script lang="ts">
  import type { Point } from '../lib/api';
  import { ringPath } from '../lib/trace';

  /** A tool outline as a filled-and-stroked shape, fitted to its own bounding box. */
  let {
    points,
    stroke = 'var(--accent)',
    fill = 'var(--accent-muted)',
    empty = 'no outline',
  }: { points: Point[]; stroke?: string; fill?: string; empty?: string } = $props();

  // The viewBox the shape is drawn in: its bounding box plus a 10 % pad, so the stroke
  // never clips at the card's edge.
  const box = $derived.by(() => {
    if (points.length === 0) return null;
    let minX = Infinity;
    let minY = Infinity;
    let maxX = -Infinity;
    let maxY = -Infinity;
    for (const p of points) {
      minX = Math.min(minX, p.x);
      minY = Math.min(minY, p.y);
      maxX = Math.max(maxX, p.x);
      maxY = Math.max(maxY, p.y);
    }
    const w = Math.max(maxX - minX, 1e-6);
    const h = Math.max(maxY - minY, 1e-6);
    const pad = Math.max(w, h) * 0.1;
    return { x: minX - pad, y: minY - pad, w: w + pad * 2, h: h + pad * 2 };
  });
  const d = $derived(box ? ringPath(points) : '');
</script>

{#if box}
  <svg viewBox="{box.x} {box.y} {box.w} {box.h}" preserveAspectRatio="xMidYMid meet" role="img" aria-label="tool outline">
    <path {d} style:fill style:stroke stroke-width={Math.max(box.w, box.h) * 0.018} stroke-linejoin="round" />
  </svg>
{:else}
  <span class="empty">{empty}</span>
{/if}

<style>
  svg {
    width: 100%;
    height: 100%;
    display: block;
  }
  .empty {
    color: var(--dim);
    font-size: 0.78rem;
  }
</style>
