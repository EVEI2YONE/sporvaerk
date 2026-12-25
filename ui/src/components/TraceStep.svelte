<script lang="ts">
  import type { Point, TraceSession, Traced, TracedOutline, Uploaded } from '../lib/api';
  import {
    clampPoint,
    cornersFromPairs,
    cornersToPairs,
    insetQuad,
    orderCorners,
    outlinePaths,
    polygonPoints,
    ringPath,
  } from '../lib/trace';

  let {
    uploaded,
    session,
    photoUrl,
    correctedUrl,
    traced,
    picked,
    busy,
    error,
    tracing,
    onsheet,
    onreference,
    ontrace,
    onpick,
  }: {
    uploaded: Uploaded | null;
    session: TraceSession | null;
    photoUrl: string | null;
    correctedUrl: string | null;
    traced: Traced | null;
    picked: number | null;
    busy: boolean;
    tracing: boolean;
    error: string | null;
    onsheet: (corners: [number, number][], paper: string) => void;
    onreference: (start: [number, number], end: [number, number], lengthMm: number) => void;
    ontrace: (model: string) => void;
    onpick: (index: number) => void;
  } = $props();

  type Mode = 'sheet' | 'reference';

  const PAPERS = [
    { id: 'a4', label: 'A4 — 210 × 297 mm' },
    { id: 'a3', label: 'A3 — 297 × 420 mm' },
    { id: 'letter', label: 'Letter — 216 × 279 mm' },
    { id: 'tabloid', label: 'Tabloid — 279 × 432 mm' },
  ];

  const MODELS = [
    { id: 'birefnet-general-lite', label: 'BiRefNet lite — most accurate' },
    { id: 'isnet-general-use', label: 'ISNet — fastest' },
  ];

  // Local handle state: the user drags these before applying the scale.
  let mode = $state<Mode>('sheet');
  let paper = $state('a4');
  let corners = $state<Point[]>([]);
  let refStart = $state<Point | null>(null);
  let refEnd = $state<Point | null>(null);
  let refLength = $state('100');
  let model = $state('birefnet-general-lite');

  // A new upload seeds the handles from what the backend detected.
  $effect(() => {
    const up = uploaded;
    if (!up) {
      corners = [];
      refStart = null;
      refEnd = null;
      return;
    }
    const w = up.trace.width;
    const h = up.trace.height;
    const detected = up.trace.corners;
    corners = detected ? cornersFromPairs(detected) : insetQuad(w, h);
    const cx = w / 2;
    const cy = h / 2;
    const half = Math.min(w, h) * 0.25;
    refStart = { x: cx - half, y: cy };
    refEnd = { x: cx + half, y: cy };
    paper = up.paper ?? 'a4';
    mode = up.trace.mode === 'reference' ? 'reference' : 'sheet';
  });

  // What the backend said the scale is: shown, never recomputed locally.
  const mmPerPx = $derived(session?.mm_per_px ?? null);
  const scaled = $derived(mmPerPx !== null);
  const outlineCount = $derived(traced?.outlines.length ?? 0);

  /** Map a pointer event to image pixels through the wrapper's own box. */
  function toImage(event: PointerEvent, box: HTMLElement): Point | null {
    const up = uploaded;
    if (!up) return null;
    const r = box.getBoundingClientRect();
    if (r.width === 0 || r.height === 0) return null;
    const x = ((event.clientX - r.left) / r.width) * up.trace.width;
    const y = ((event.clientY - r.top) / r.height) * up.trace.height;
    return clampPoint({ x, y }, up.trace.width, up.trace.height);
  }

  // One pointer drag handler shared by corners and caliper handles.
  let drag: { kind: 'corner'; index: number } | { kind: 'ref'; which: 'start' | 'end' } | null =
    null;

  function startDrag(
    event: PointerEvent,
    target: { kind: 'corner'; index: number } | { kind: 'ref'; which: 'start' | 'end' },
  ) {
    event.preventDefault();
    const box = (event.currentTarget as Element).closest('[data-testid="photo-wrap"]') as HTMLElement | null;
    if (!box) return;
    drag = target;
    const move = (e: PointerEvent) => {
      if (!drag) return;
      const p = toImage(e, box);
      if (!p) return;
      if (drag.kind === 'corner') {
        const next = corners.slice();
        next[drag.index] = p;
        corners = next;
      } else if (drag.which === 'start') {
        refStart = p;
      } else {
        refEnd = p;
      }
    };
    const up = () => {
      drag = null;
      window.removeEventListener('pointermove', move);
      window.removeEventListener('pointerup', up);
    };
    window.addEventListener('pointermove', move);
    window.addEventListener('pointerup', up);
  }

  function applySheet() {
    if (corners.length !== 4) return;
    const ordered = orderCorners(corners);
    corners = ordered;
    onsheet(cornersToPairs(ordered), paper);
  }

  function applyReference() {
    if (!refStart || !refEnd) return;
    const mm = Number(refLength);
    if (!Number.isFinite(mm) || mm <= 0) return;
    onreference([refStart.x, refStart.y], [refEnd.x, refEnd.y], mm);
  }

  const sheetPolygon = $derived(corners.length === 4 ? polygonPoints(corners) : '');
  const caliperPath = $derived(
    refStart && refEnd
      ? `M ${refStart.x.toFixed(1)} ${refStart.y.toFixed(1)} L ${refEnd.x.toFixed(1)} ${refEnd.y.toFixed(1)}`
      : '',
  );

  function ringOf(o: TracedOutline): string[] {
    return outlinePaths(o);
  }
</script>

<section class="step">
  <h2>Step 2 · Scale &amp; trace</h2>
  {#if !uploaded || !photoUrl}
    <p class="muted">Upload a photo first.</p>
  {:else}
    <div class="grid">
      <div class="pane">
        <div class="modes">
          <button class={mode === 'sheet' ? 'active' : ''} onclick={() => (mode = 'sheet')} data-testid="mode-sheet">
            Paper corners
          </button>
          <button
            class={mode === 'reference' ? 'active' : ''}
            onclick={() => (mode = 'reference')}
            data-testid="mode-reference"
          >
            Caliper measure
          </button>
        </div>

        <div class="wrap" data-testid="photo-wrap">
          <img src={photoUrl} alt="" draggable="false" />
          <svg
            viewBox="0 0 {uploaded.trace.width} {uploaded.trace.height}"
            preserveAspectRatio="none"
            class="overlay"
          >
            {#if mode === 'sheet' && sheetPolygon}
              <polygon points={sheetPolygon} fill="rgba(122,184,255,0.12)" stroke="#7ab8ff" stroke-width="3" />
              {#each corners as c, i (i)}
                <circle
                  cx={c.x}
                  cy={c.y}
                  r="22"
                  class="handle"
                  role="slider"
                  tabindex="0"
                  aria-label="sheet corner {i + 1}"
                  aria-valuenow={Math.round(c.x)}
                  aria-valuemin={0}
                  aria-valuemax={uploaded.trace.width}
                  aria-valuetext="{Math.round(c.x)}, {Math.round(c.y)} px"
                  onpointerdown={(e) => startDrag(e, { kind: 'corner', index: i })}
                  data-testid="corner-{i}"
                />
              {/each}
            {/if}
            {#if mode === 'reference' && refStart && refEnd}
              <path d={caliperPath} stroke="#ffb74d" stroke-width="4" fill="none" />
              <circle
                cx={refStart.x}
                cy={refStart.y}
                r="22"
                class="handle ref"
                role="slider"
                tabindex="0"
                aria-label="caliper start"
                aria-valuenow={Math.round(refStart.x)}
                aria-valuemin={0}
                aria-valuemax={uploaded.trace.width}
                aria-valuetext="{Math.round(refStart.x)}, {Math.round(refStart.y)} px"
                onpointerdown={(e) => startDrag(e, { kind: 'ref', which: 'start' })}
                data-testid="ref-start"
              />
              <circle
                cx={refEnd.x}
                cy={refEnd.y}
                r="22"
                class="handle ref"
                role="slider"
                tabindex="0"
                aria-label="caliper end"
                aria-valuenow={Math.round(refEnd.x)}
                aria-valuemin={0}
                aria-valuemax={uploaded.trace.width}
                aria-valuetext="{Math.round(refEnd.x)}, {Math.round(refEnd.y)} px"
                onpointerdown={(e) => startDrag(e, { kind: 'ref', which: 'end' })}
                data-testid="ref-end"
              />
            {/if}
          </svg>
        </div>
      </div>

      <div class="controls">
        {#if mode === 'sheet'}
          <label for="paper">Sheet size</label>
          <select id="paper" bind:value={paper} data-testid="paper-select">
            {#each PAPERS as p (p.id)}
              <option value={p.id}>{p.label}</option>
            {/each}
          </select>
          <p class="muted small">
            {uploaded.paper
              ? `Detected: ${uploaded.paper.toUpperCase()}. Drag the four corners onto the sheet's corners.`
              : 'No sheet detected — drag the four corners onto the sheet, or use the caliper measure.'}
          </p>
          <button class="primary" onclick={applySheet} disabled={busy || corners.length !== 4} data-testid="apply-sheet">
            Apply paper scale
          </button>
        {:else}
          <label for="ref-length">Measured length (mm)</label>
          <input id="ref-length" bind:value={refLength} inputmode="decimal" data-testid="ref-length" />
          <p class="muted small">Drag the two handles onto the ends of the part you measured with a caliper.</p>
          <button class="primary" onclick={applyReference} disabled={busy || !refStart || !refEnd} data-testid="apply-reference">
            Apply caliper scale
          </button>
        {/if}

        <p class="scale" data-testid="mm-per-px">
          {#if mmPerPx !== null}
            Scale set: {mmPerPx.toFixed(4)} mm/px
            {#if session?.mode === 'sheet' && session.sheet}· {session.sheet.toUpperCase()}{/if}
          {:else}
            Not scaled yet
          {/if}
        </p>

        <hr />

        <label for="model">Trace model</label>
        <select id="model" bind:value={model} data-testid="model-select">
          {#each MODELS as m (m.id)}
            <option value={m.id}>{m.label}</option>
          {/each}
        </select>
        <button class="primary" onclick={() => ontrace(model)} disabled={busy || tracing || !scaled} data-testid="run-trace">
          {tracing ? 'Tracing…' : 'Trace the tool'}
        </button>
        {#if !scaled}
          <p class="muted small">Set the scale first.</p>
        {/if}
        {#if error}
          <p class="error" role="alert">{error}</p>
        {/if}
      </div>
    </div>

    {#if traced}
      <div class="result">
        <div class="pane">
          <h3>Outline over the corrected photo</h3>
          {#if correctedUrl}
            <div class="wrap corrected" data-testid="corrected-wrap">
              <img src={correctedUrl} alt="" />
              <svg viewBox="0 0 {traced.photo_mm[0]} {traced.photo_mm[1]}" preserveAspectRatio="none" class="overlay">
                {#each traced.outlines as o, i (i)}
                  {#each ringOf(o) as d, k (k)}
                    <path
                      d={d}
                      class={picked === i ? 'chosen' : ''}
                      stroke={picked === i ? '#7ab8ff' : '#ffb74d'}
                      stroke-width={picked === i ? 1.2 : 0.6}
                      fill={picked === i ? 'rgba(122,184,255,0.18)' : 'none'}
                    />
                  {/each}
                {/each}
              </svg>
            </div>
          {/if}
          <p class="muted small">
            {traced.model} · {traced.photo_mm[0].toFixed(0)} × {traced.photo_mm[1].toFixed(0)} mm ·
            {outlineCount} candidate(s)
          </p>
        </div>

        <div class="candidates">
          <h3>Pick the tool outline</h3>
          <ul>
            {#each traced.outlines as o, i (i)}
              <li>
                <button class={picked === i ? 'active' : ''} onclick={() => onpick(i)} data-testid="candidate-{i}">
                  <span>{o.width_mm.toFixed(1)} × {o.height_mm.toFixed(1)} mm</span>
                  <span class="muted">{o.points.length} pts{o.holes.length > 0 ? ` · ${o.holes.length} hole(s)` : ''}</span>
                </button>
              </li>
            {:else}
              <li class="muted">The model found nothing — try the other model.</li>
            {/each}
          </ul>
        </div>
      </div>
    {/if}
  {/if}
</section>

<style>
  .step {
    border: 1px solid var(--line);
    border-radius: 8px;
    padding: 1rem;
    background: var(--panel);
  }
  h2 {
    margin: 0 0 0.5rem;
    font-size: 1.05rem;
  }
  h3 {
    margin: 0.75rem 0 0.5rem;
    font-size: 0.9rem;
    color: var(--muted);
    font-weight: 500;
  }
  .muted {
    color: var(--muted);
  }
  .small {
    font-size: 0.82rem;
    margin: 0;
  }
  .grid {
    display: grid;
    grid-template-columns: minmax(0, 1.4fr) minmax(220px, 1fr);
    gap: 1rem;
    align-items: start;
  }
  .result {
    display: grid;
    grid-template-columns: minmax(0, 1.4fr) minmax(220px, 1fr);
    gap: 1rem;
    align-items: start;
    margin-top: 1rem;
    border-top: 1px solid var(--line);
  }
  .pane {
    min-width: 0;
  }
  .modes {
    display: flex;
    gap: 0.4rem;
    margin-bottom: 0.5rem;
  }
  .modes button.active {
    border-color: var(--accent);
    color: var(--accent);
  }
  .wrap {
    position: relative;
    line-height: 0;
    border: 1px solid var(--line);
    border-radius: 6px;
    overflow: hidden;
    user-select: none;
    touch-action: none;
  }
  .wrap img {
    width: 100%;
    height: auto;
    display: block;
  }
  .overlay {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }
  .overlay path {
    fill: none;
  }
  .overlay path.chosen {
    fill: rgba(122, 184, 255, 0.18);
  }
  .handle {
    fill: rgba(122, 184, 255, 0.55);
    stroke: #fff;
    stroke-width: 2;
    cursor: grab;
  }
  .handle.ref {
    fill: rgba(255, 183, 77, 0.6);
  }
  .controls {
    display: flex;
    flex-direction: column;
    gap: 0.4rem;
  }
  .controls hr {
    border: none;
    border-top: 1px solid var(--line);
    margin: 0.5rem 0;
    width: 100%;
  }
  .controls select {
    background: var(--bg);
    color: var(--text);
    border: 1px solid var(--line);
    border-radius: 6px;
    padding: 0.35rem 0.5rem;
    font: inherit;
  }
  .primary:not(:disabled) {
    border-color: var(--accent);
    color: var(--accent);
  }
  .scale {
    color: var(--muted);
    font-variant-numeric: tabular-nums;
    margin: 0.25rem 0 0;
    font-size: 0.9rem;
  }
  .error {
    color: var(--danger);
    margin: 0.25rem 0 0;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
  }
  ul button {
    width: 100%;
    display: flex;
    justify-content: space-between;
    gap: 0.5rem;
    text-align: left;
  }
  ul button.active {
    border-color: var(--accent);
  }
  @media (max-width: 900px) {
    .grid,
    .result {
      grid-template-columns: 1fr;
    }
  }
</style>
