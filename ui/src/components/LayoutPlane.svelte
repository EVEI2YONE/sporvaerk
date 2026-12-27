<script lang="ts">
  import type { Placement, Point } from '../lib/api';
  import {
    GRID_PITCH_MM,
    dragPlacement,
    gridMm,
    outlineCentre,
    placedPoints,
    turnPlacement,
    type Grid,
  } from '../lib/layout';
  import { ringPath } from '../lib/trace';

  /**
   * The 2D layout plane: the bin's grid drawn to scale, every placed tool as its own pocket
   * outline, with a drag handle on the tool and a quarter-turn rotate handle beside it.
   * Dragging or turning emits the new placement; the parent posts it and the 3D pane follows.
   * No size, inset or clearance rule is computed here — the grid comes from the API's header
   * and the pocket is the tool's traced outline drawn where the placement says.
   */
  let {
    grid,
    placements,
    tools,
    busy = false,
    onplace,
  }: {
    grid: Grid;
    placements: Placement[];
    /** The stored tools by id: their outlines feed the drawn pockets. */
    tools: Map<number, Point[]>;
    busy?: boolean;
    onplace: (placement: Placement) => void;
  } = $props();

  const { width, height } = $derived(gridMm(grid));
  // The viewBox is the bin in millimetres plus a small margin so handles are reachable.
  const pad = 6;
  const viewBox = $derived(`${-pad} ${-pad} ${width + pad * 2} ${height + pad * 2}`);

  // Grid lines at every pitch and a lighter one at every unit's half? No: the grid is whole
  // cells, the pitch is the cell.
  const vLines = $derived(Array.from({ length: Math.floor(grid.x) + 1 }, (_, i) => i * GRID_PITCH_MM));
  const hLines = $derived(Array.from({ length: Math.floor(grid.y) + 1 }, (_, i) => i * GRID_PITCH_MM));

  let svg: SVGSVGElement | null = null;
  /** A pointer position in the plane's millimetres (the viewBox frame). */
  let dragging = $state<{ toolId: number; start: Point; startPlacement: Placement } | null>(null);
  let dragPreview = $state<Placement | null>(null);

  const shown = $derived(
    placements.map((p) => (dragging && dragging.toolId === p.tool_id && dragPreview ? dragPreview : p)),
  );
  // Every placed tool's drawn geometry, computed once per change (a draw-time const tag is
  // deprecated in runes mode).
  const items = $derived(
    shown.map((p) => {
      const pts = placedPoints(tools.get(p.tool_id) ?? [], p);
      return { p, pts, c: outlineCentre(pts), rot: handleAt(p) };
    }),
  );

  function toMm(e: PointerEvent): Point {
    if (!svg) return { x: 0, y: 0 };
    const pt = svg.createSVGPoint();
    pt.x = e.clientX;
    pt.y = e.clientY;
    const m = svg.getScreenCTM();
    if (!m) return { x: 0, y: 0 };
    const p = pt.matrixTransform(m.inverse());
    return { x: p.x, y: p.y };
  }

  function startDrag(e: PointerEvent, placement: Placement) {
    if (busy) return;
    e.preventDefault();
    (e.currentTarget as Element).setPointerCapture?.(e.pointerId);
    dragging = {
      toolId: placement.tool_id,
      start: toMm(e),
      startPlacement: placement,
    };
    dragPreview = placement;
  }

  function moveDrag(e: PointerEvent) {
    const d = dragging;
    if (!d) return;
    const now = toMm(e);
    const dx = now.x - d.start.x;
    const dy = now.y - d.start.y;
    dragPreview = dragPlacement(d.startPlacement, dx, dy, grid, tools.get(d.toolId) ?? []);
  }

  function endDrag(e: PointerEvent) {
    const d = dragging;
    if (!d) return;
    (e.currentTarget as Element).releasePointerCapture?.(e.pointerId);
    const final = dragPreview;
    dragging = null;
    dragPreview = null;
    if (final && (final.x_mm !== d.startPlacement.x_mm || final.y_mm !== d.startPlacement.y_mm)) {
      onplace(final);
    }
  }

  /** The rotate handle sits out along +x from the tool's centre, beyond its drawn extent. */
  function handleAt(p: Placement): { x: number; y: number } {
    const outline = tools.get(p.tool_id);
    if (!outline || outline.length === 0) return { x: p.x_mm, y: p.y_mm };
    const pts = placedPoints(outline, p);
    const c = outlineCentre(pts);
    const reach = Math.max(...pts.map((q) => Math.hypot(q.x - c.x, q.y - c.y)), 4) + 5;
    return { x: c.x + reach, y: c.y };
  }
</script>

<div class="plane" data-testid="layout-plane">
  <svg
    bind:this={svg}
    {viewBox}
    preserveAspectRatio="xMidYMid meet"
    role="application"
    aria-label="Bin layout"
    data-testid="layout-svg"
  >
    <!-- the bin floor -->
    <rect x="0" y="0" width={width} height={height} class="floor" rx="2" />
    <!-- the grid at its pitch -->
    {#each vLines as x (x)}
      <line x1={x} y1="0" x2={x} y2={height} class="grid-line" />
    {/each}
    {#each hLines as y (y)}
      <line x1="0" y1={y} x2={width} y2={y} class="grid-line" />
    {/each}

    {#each items as it (it.p.tool_id)}
      <g class="placed" data-testid={`placed-${it.p.tool_id}`}>
        {#if it.pts.length >= 3}
          <path
            d={ringPath(it.pts)}
            class={dragging?.toolId === it.p.tool_id ? 'pocket dragging' : 'pocket'}
            role="button"
            tabindex="0"
            aria-label="Move the placed tool"
            data-testid={`pocket-${it.p.tool_id}`}
            onpointerdown={(e) => startDrag(e, it.p)}
            onpointermove={moveDrag}
            onpointerup={endDrag}
            onpointercancel={endDrag}
          />
        {/if}
        <!-- the grip: the whole pocket is the handle, this marks its centre -->
        <circle cx={it.c.x} cy={it.c.y} r="1.6" class="grip" pointer-events="none" />
        <!-- the quarter-turn handle, out along +x -->
        <line x1={it.c.x} y1={it.c.y} x2={it.rot.x} y2={it.rot.y} class="arm" pointer-events="none" />
        <g
          transform={`translate(${it.rot.x} ${it.rot.y})`}
          class="rotate-handle"
          role="button"
          tabindex="0"
          aria-label="Turn the placed tool a quarter turn"
          data-testid={`rotate-${it.p.tool_id}`}
          onpointerdown={(e) => {
            e.preventDefault();
            if (!busy) onplace(turnPlacement(it.p, 90, grid, tools.get(it.p.tool_id) ?? []));
          }}
        >
          <circle r="3.2" class="rot-bg" />
          <path d="M -0.9 1.9 A 2.1 2.1 0 1 1 1.9 -0.9" class="rot-arrow" />
        </g>
      </g>
    {/each}
  </svg>
</div>

<style>
  .plane {
    position: relative;
    width: 100%;
    height: 100%;
    min-height: 320px;
    background: var(--bg);
    border: 1px solid var(--line);
    border-radius: 8px;
    overflow: hidden;
    display: flex;
    align-items: center;
    justify-content: center;
  }
  svg {
    width: 100%;
    height: 100%;
    max-height: 100%;
    user-select: none;
    touch-action: none;
  }
  .floor {
    fill: #1b2534;
    stroke: rgba(255, 255, 255, 0.12);
    stroke-width: 0.5;
  }
  .grid-line {
    stroke: rgba(255, 255, 255, 0.08);
    stroke-width: 0.3;
  }
  .pocket {
    fill: rgba(59, 158, 206, 0.22);
    stroke: var(--accent);
    stroke-width: 0.6;
    cursor: grab;
  }
  .pocket.dragging {
    cursor: grabbing;
    fill: rgba(59, 158, 206, 0.34);
  }
  .grip {
    fill: var(--accent);
  }
  .arm {
    stroke: rgba(255, 255, 255, 0.35);
    stroke-width: 0.3;
    stroke-dasharray: 1.2 0.8;
  }
  .rotate-handle {
    cursor: pointer;
  }
  .rot-bg {
    fill: var(--panel);
    stroke: var(--accent);
    stroke-width: 0.5;
  }
  .rot-arrow {
    fill: none;
    stroke: var(--accent);
    stroke-width: 0.6;
    stroke-linecap: round;
  }
  .rotate-handle:hover .rot-bg {
    fill: var(--accent);
  }
</style>
