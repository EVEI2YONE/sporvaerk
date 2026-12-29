<script lang="ts">
  import type { Point } from '../lib/api';
  import { deletePoint, insertPointOnEdge, midpoints, movePoint } from '../lib/edit';
  import { outlineBox, parseOutline } from '../lib/outline';
  import { ringPath } from '../lib/trace';
  import { NUDGE_MM, nudgeDelta } from '../lib/zoom';

  // A saved tool's outline, edited by hand with no photo. It rewrites the same text the box
  // below holds, so "Save outline" stores what is drawn here.
  let { text = $bindable(), frame }: { text: string; frame: Point[] } = $props();

  const points = $derived.by(() => {
    try {
      return parseOutline(text);
    } catch {
      return [];
    }
  });
  // The view holds still while a point is dragged: it frames the saved outline, not the edit.
  const PAD = 6;
  const viewBox = $derived.by(() => {
    const box = outlineBox(frame);
    const x = Math.min(...frame.map((p) => p.x));
    const y = Math.min(...frame.map((p) => p.y));
    return `${x - PAD} ${y - PAD} ${box.width + PAD * 2} ${box.height + PAD * 2}`;
  });
  const dot = $derived(Math.max(outlineBox(frame).width, outlineBox(frame).height) / 90);

  let svg = $state<SVGSVGElement>();
  let dragging: number | null = null;

  function write(next: Point[] | null) {
    if (next) text = JSON.stringify(next.map((p) => ({ x: +p.x.toFixed(2), y: +p.y.toFixed(2) })));
  }

  function move(e: PointerEvent) {
    const m = svg?.getScreenCTM();
    if (dragging === null || !m) return;
    const p = new DOMPoint(e.clientX, e.clientY).matrixTransform(m.inverse());
    write(movePoint(points, dragging, { x: p.x, y: p.y }));
  }

  function key(e: KeyboardEvent, i: number) {
    const d = nudgeDelta(e.key, NUDGE_MM);
    if (d) write(movePoint(points, i, { x: points[i].x + d.dx, y: points[i].y + d.dy }));
    else if (e.key === 'Delete' || e.key === 'Backspace') write(deletePoint(points, i));
    else return;
    e.preventDefault();
  }
</script>

<svelte:window onpointermove={move} onpointerup={() => (dragging = null)} />

{#if points.length >= 3 && frame.length >= 3}
  <p class="hint">Drag a point · press a green dot to add one · double-click or Delete removes.</p>
  <svg bind:this={svg} {viewBox} role="application" aria-label="Outline editor" data-testid="outline-pad">
    <path d={ringPath(points)} class="ring" stroke-width={dot / 3} />
    {#each midpoints(points) as m, i (i)}
      <circle
        cx={m.x}
        cy={m.y}
        r={dot * 0.6}
        class="add"
        role="button"
        tabindex="-1"
        aria-label="add a point after {i + 1}"
        onpointerdown={(e) => {
          e.preventDefault();
          write(insertPointOnEdge(points, i, m));
          dragging = i + 1;
        }}
      />
    {/each}
    {#each points as p, i (i)}
      <circle
        cx={p.x}
        cy={p.y}
        r={dot}
        class="node"
        role="button"
        tabindex="0"
        aria-label="point {i + 1}"
        data-testid="pad-point-{i}"
        onpointerdown={(e) => {
          e.preventDefault();
          e.currentTarget.focus();
          dragging = i;
        }}
        ondblclick={() => write(deletePoint(points, i))}
        onkeydown={(e) => key(e, i)}
      />
    {/each}
  </svg>
{/if}

<style>
  svg {
    width: 100%;
    max-height: 420px;
    background: var(--inset);
    border-radius: var(--radius);
    touch-action: none;
  }
  .ring {
    fill: var(--accent-muted);
    stroke: var(--accent);
  }
  .node {
    fill: var(--node);
    stroke: var(--node-edge);
    stroke-width: 0.3;
    cursor: grab;
  }
  .add {
    fill: var(--node-create);
    cursor: copy;
  }
  .hint {
    color: var(--muted);
    margin: 0 0 0.4rem;
  }
</style>
