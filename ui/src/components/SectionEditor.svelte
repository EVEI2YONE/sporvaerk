<script lang="ts">
  import type { Point } from '../lib/api';
  import { bounds } from '../lib/selection';
  import { curve, frame, placeAcross, reread, type Knot, type Mark, type Section } from '../lib/section';

  /** A crosshair on the tool's outline and the floor's cross section along each of its lines,
   *  as points to drag. `guess` is what the photos give; `value` is the user's own, when tuned. */
  let {
    outline,
    guess,
    value,
    onchange,
    photo = undefined,
  }: {
    outline: Point[];
    guess: Section;
    value: Section | null;
    onchange: (next: Section | null) => void;
    /** The traced photo behind the outline, placed in the outline's frame. */
    photo?: { url: string; width: number; height: number; transform: string };
  } = $props();

  type Key = 'length' | 'width';

  const box = $derived(bounds(outline));
  const pad = $derived(Math.max(box.maxX - box.minX, box.maxY - box.minY) * 0.12);
  let centre = $state<Point | null>(null);
  let turned = $state<number | null>(null);
  const mark = $derived<Mark>({
    ...(centre ?? { x: (box.minX + box.maxX) / 2, y: (box.minY + box.maxY) / 2 }),
    deg: value?.deg ?? turned ?? guess.deg,
  });
  const model = $derived(value ?? (mark.deg === guess.deg ? guess : reread(outline, guess, mark)));

  const lines = $derived(frame(outline, model.deg));
  const here = $derived(lines.at(mark));
  const f = $derived(Math.min(1, Math.max(0, here.f)));
  const cross = $derived(lines.across(f));
  /** The two lines' ends: A to B along, C to D across. */
  const ends = $derived({
    A: lines.point(0, here.v),
    B: lines.point(1, here.v),
    C: lines.point(f, cross[0]),
    D: lines.point(f, cross[1]),
  });
  const knob = $derived(pad / 3);
  const handle = $derived(lines.point(-knob / (Math.hypot(ends.B.x - ends.A.x, ends.B.y - ends.A.y) || 1) / 0.5, here.v));

  /** Each graph: its points, what the other line adds under one of them and the mm one unit of
   *  rise stands for. */
  const graphs = $derived.by(() => {
    const beside = (t: number) => {
      const at = placeAcross(lines, t, here.v);
      return curve(model.width, at.t) * at.width;
    };
    const wide = cross[1] - cross[0];
    const under = curve(model.length, f);
    return [
      { key: 'length' as Key, title: 'A to B', knots: model.length, off: beside, mm: 1 },
      { key: 'width' as Key, title: 'C to D', knots: model.width, off: () => under, mm: wide },
    ];
  });
  type Graph = (typeof graphs)[number];
  const SAMPLES = Array.from({ length: 101 }, (_, i) => i / 100);
  const level = (g: Graph, t: number) => g.off(t) + curve(g.knots, t) * g.mm;

  /** The graphs' height in mm; kept still while a point is dragged. */
  let held = $state<number | null>(null);
  const top = $derived(
    held ?? Math.max(20, Math.ceil(Math.max(...graphs.flatMap((g) => SAMPLES.map((t) => level(g, t)))) / 8) * 10),
  );
  const X = (t: number) => 8 + t * 284;
  const Y = (mm: number) => 92 - (mm / top) * 84;
  const path = (g: Graph) => SAMPLES.map((t, i) => `${i ? 'L' : 'M'} ${X(t)} ${Y(level(g, t))}`).join(' ');

  let picked = $state<{ key: Key; i: number } | null>(null);
  let dragging = $state<'centre' | 'turn' | 'knot' | null>(null);
  let turnFrom: Section | null = null;

  function svgPoint(e: MouseEvent): Point {
    const svg = (e.currentTarget as Element).closest('svg') ?? (e.currentTarget as SVGSVGElement);
    const m = svg.getScreenCTM();
    if (!m) return { x: 0, y: 0 };
    const p = new DOMPoint(e.clientX, e.clientY).matrixTransform(m.inverse());
    return { x: p.x, y: p.y };
  }

  function grab(e: PointerEvent, what: 'centre' | 'turn' | 'knot') {
    e.preventDefault();
    (e.currentTarget as Element).setPointerCapture?.(e.pointerId);
    dragging = what;
    turnFrom = value;
    held = top;
  }

  function release() {
    dragging = null;
    held = null;
  }

  function dragMark(e: PointerEvent) {
    const p = svgPoint(e);
    if (dragging === 'centre') {
      centre = { x: Math.min(box.maxX, Math.max(box.minX, p.x)), y: Math.min(box.maxY, Math.max(box.minY, p.y)) };
    } else if (dragging === 'turn') {
      let deg = (Math.atan2(mark.y - p.y, mark.x - p.x) * 180) / Math.PI;
      const square = Math.round(deg / 90) * 90;
      deg = Math.abs(deg - square) < 4 ? square : Math.round(deg);
      turned = deg;
      if (turnFrom) onchange(reread(outline, turnFrom, { ...mark, deg }));
    }
  }

  function setKnots(key: Key, knots: Knot[]) {
    onchange({ ...model, [key]: knots });
  }

  /** Put point `i` at `at` along and `mm` high, between its neighbours; the ends stay ends. */
  function moveKnot(g: Graph, i: number, at: number, mm: number) {
    const last = g.knots.length - 1;
    const x = i === 0 ? 0 : i === last ? 1 : Math.min(g.knots[i + 1].at, Math.max(g.knots[i - 1].at, at));
    const rise = Math.max(0, (mm - g.off(x)) / g.mm);
    setKnots(g.key, g.knots.map((k, j) => (j === i ? { ...k, at: x, rise: g.key === 'width' ? Math.min(1, rise) : rise } : k)));
  }

  function dragKnot(e: PointerEvent, g: Graph) {
    if (dragging !== 'knot' || picked?.key !== g.key) return;
    const p = svgPoint(e);
    moveKnot(g, picked.i, (p.x - 8) / 284, ((92 - p.y) / 84) * top);
  }

  function addKnot(g: Graph, at: number) {
    const i = g.knots.findIndex((k) => k.at > at);
    if (i <= 0) return;
    const knot = { at, rise: curve(g.knots, at) };
    setKnots(g.key, [...g.knots.slice(0, i), knot, ...g.knots.slice(i)]);
    picked = { key: g.key, i };
  }

  /** The middle of the widest gap between points. */
  function gap(knots: Knot[]): number {
    const gaps = knots.slice(1).map((k, i) => [k.at - knots[i].at, (k.at + knots[i].at) / 2]);
    return gaps.sort((a, b) => b[0] - a[0])[0][1];
  }

  function nudge(e: KeyboardEvent, g: Graph, i: number) {
    const [dx, dy] = { ArrowLeft: [-0.01, 0], ArrowRight: [0.01, 0], ArrowUp: [0, 0.5], ArrowDown: [0, -0.5] }[e.key] ?? [0, 0];
    if (!dx && !dy) return;
    e.preventDefault();
    const k = g.knots[i];
    moveKnot(g, i, k.at + dx, g.off(k.at) + k.rise * g.mm + dy);
  }
</script>

<div class="section" data-testid="section-editor">
  <p class="muted">Drag the crosshair's middle to move it, and its circle to turn it.</p>
  <svg
    class="outline"
    viewBox="{box.minX - pad} {box.minY - pad} {box.maxX - box.minX + pad * 2} {box.maxY - box.minY + pad * 2}"
    role="application"
    aria-label="Cross section crosshair"
  >
    {#if photo}
      <image href={photo.url} width={photo.width} height={photo.height} transform={photo.transform} preserveAspectRatio="none" />
    {/if}
    <path class="ring" d={`M ${outline.map((p) => `${p.x} ${p.y}`).join(' L ')} Z`} />
    <path class="cut" d={`M ${handle.x} ${handle.y} L ${ends.B.x} ${ends.B.y} M ${ends.C.x} ${ends.C.y} L ${ends.D.x} ${ends.D.y}`} />
    {#each Object.entries(ends) as [name, p] (name)}
      <text x={p.x + knob * 0.6} y={p.y - knob * 0.4} font-size={knob * 2}>{name}</text>
    {/each}
    <circle
      class="grip"
      cx={handle.x}
      cy={handle.y}
      r={knob}
      role="button"
      tabindex="-1"
      aria-label="Turn the crosshair"
      data-testid="section-turn"
      onpointerdown={(e) => grab(e, 'turn')}
      onpointermove={dragMark}
      onpointerup={release}
    />
    <circle
      class="grip"
      cx={mark.x}
      cy={mark.y}
      r={knob}
      role="button"
      tabindex="-1"
      aria-label="Move the crosshair"
      data-testid="section-move"
      onpointerdown={(e) => grab(e, 'centre')}
      onpointermove={dragMark}
      onpointerup={release}
    />
  </svg>

  <p class="muted">The pocket floor along each line, seen from the side. A higher point is a shallower spot. Double-click adds a point.</p>
  {#each graphs as g (g.key)}
    {@render graph(g)}
  {/each}
  {#if value}
    <button type="button" class="ghost" onclick={() => ((picked = null), (turned = null), onchange(null))} data-testid="section-reset">
      Back to the best guess
    </button>
  {/if}
</div>

{#snippet graph(g: Graph)}
  <h5>{g.title}</h5>
  <svg
    class="graph"
    viewBox="0 0 300 100"
    role="application"
    aria-label="Floor from {g.title}"
    data-testid="section-{g.key}"
    onpointermove={(e) => dragKnot(e, g)}
    onpointerup={release}
    ondblclick={(e) => addKnot(g, (svgPoint(e).x - 8) / 284)}
  >
    <path class="floor" d={`${path(g)} L 292 96 L 8 96 Z`} />
    <path class="line" d={path(g)} />
    {#each g.knots as k, i (i)}
      <circle
        class={['grip', { picked: picked?.key === g.key && picked.i === i }]}
        cx={X(k.at)}
        cy={Y(g.off(k.at) + k.rise * g.mm)}
        r="4"
        role="slider"
        tabindex="0"
        aria-label="Point {i + 1}"
        aria-valuenow={Math.round((g.off(k.at) + k.rise * g.mm) * 10) / 10}
        data-testid="section-{g.key}-{i}"
        onpointerdown={(e) => ((picked = { key: g.key, i }), grab(e, 'knot'))}
        onfocus={() => (picked = { key: g.key, i })}
        onkeydown={(e) => nudge(e, g, i)}
      />
    {/each}
  </svg>
  <div class="row">
    <button type="button" class="ghost" onclick={() => addKnot(g, gap(g.knots))} data-testid="section-{g.key}-add">Add point</button>
    {#if picked?.key === g.key && g.knots[picked.i]}
      {@render point(g, picked.i)}
    {/if}
  </div>
{/snippet}

{#snippet point(g: Graph, i: number)}
  <label>
    Rise (mm)
    <input
      type="number"
      step="0.5"
      min="0"
      value={Math.round((g.off(g.knots[i].at) + g.knots[i].rise * g.mm) * 10) / 10}
      data-testid="section-rise"
      onchange={(e) => moveKnot(g, i, g.knots[i].at, Number(e.currentTarget.value))}
    />
  </label>
  <button
    type="button"
    class="ghost"
    aria-pressed={!!g.knots[i].sharp}
    data-testid="section-sharp"
    onclick={() => setKnots(g.key, g.knots.map((k, j) => (j === i ? { ...k, sharp: !k.sharp } : k)))}
  >
    {g.knots[i].sharp ? 'Sharp turn' : 'Smooth turn'}
  </button>
  <button
    type="button"
    class="ghost"
    disabled={i === 0 || i === g.knots.length - 1}
    data-testid="section-remove"
    onclick={() => (setKnots(g.key, g.knots.filter((_, j) => j !== i)), (picked = null))}
  >
    Remove point
  </button>
{/snippet}

<style>
  .section {
    display: grid;
    gap: var(--space-2);
    font-size: var(--text-xs);
  }
  p,
  h5 {
    margin: 0;
  }
  svg {
    width: 100%;
    background: var(--bg);
    border: 1px solid var(--line);
    border-radius: 8px;
    touch-action: none;
    user-select: none;
  }
  .outline {
    max-height: 22rem;
  }
  .ring,
  .floor,
  .line,
  .cut {
    fill: none;
    vector-effect: non-scaling-stroke;
    stroke-width: 1.5;
  }
  .ring {
    stroke: #7ab8ff;
  }
  .cut {
    stroke: var(--danger);
  }
  .floor {
    stroke: none;
    fill: var(--accent-muted);
  }
  .line {
    stroke: var(--accent);
  }
  text {
    fill: var(--danger);
    pointer-events: none;
  }
  .grip {
    fill: var(--bg);
    fill-opacity: 0.6;
    stroke: var(--accent);
    stroke-width: 2;
    vector-effect: non-scaling-stroke;
    cursor: grab;
  }
  .grip.picked {
    fill: var(--accent);
    fill-opacity: 1;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--space-2);
  }
  label {
    margin: 0;
    font-size: var(--text-xs);
  }
  input {
    display: block;
    width: 5rem;
  }
</style>
