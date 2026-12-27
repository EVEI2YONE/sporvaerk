<script lang="ts">
  import {
    generateBinForTool,
    layoutBin,
    setOutline,
    type BinOptions,
    type BinResult,
    type Placement,
    type Tool,
  } from '../lib/api';
  import { formatBinInfo, outlineBox, parseOutline } from '../lib/outline';
  import {
    parseGrid,
    parseInset,
    parsePlacements,
    type Grid,
  } from '../lib/layout';
  import {
    SNAP_STEPS,
    addPlacement,
    gridFor,
    modeFor,
    removePlacement,
    seedPlacement,
    upsertPlacement,
  } from '../lib/layoutState';
  import BinViewer from './BinViewer.svelte';
  import LayoutPlane from './LayoutPlane.svelte';

  let {
    tool,
    tools = [],
    busy,
    initialBin,
    onupdated,
  }: {
    tool: Tool | null;
    /** Every stored tool: the board can hold more than the selected one. */
    tools?: Tool[];
    busy: boolean;
    /** A bin the app already generated (right after the tool was created). */
    initialBin: BinResult | null;
    onupdated: (tool: Tool) => void;
  } = $props();

  let outlineText = $state('');
  let outlineError = $state<string | null>(null);
  let error = $state<string | null>(null);
  let binResult = $state<BinResult | null>(null);
  let generating = $state(false);

  /** The board: every placed tool, and the grid the API answered for it. */
  let grid = $state<Grid | null>(null);
  let placements = $state<Placement[]>([]);
  /** A request sequence number: a stale answer must not overwrite a newer board. */
  let seq = 0;
  /** Snap a dropped tool to this step (0 = off). */
  let snapStep = $state(0);
  /** An arrow-key burst coalesces into one request (trailing debounce). */
  let nudgeTimer: ReturnType<typeof setTimeout> | null = null;

  // Bin options: the defaults are the backend's (lip + magnets on, depth 20, clearance 1).
  let heightUnits = $state('4');
  let cutoutDepth = $state('20');
  let chamfer = $state('0');
  let magnets = $state(true);
  let lip = $state(true);

  const outline = $derived(tool?.outline ?? []);
  const toolMap = $derived(new Map(tools.map((t) => [t.id, t.outline])));
  const insetMm = $derived(parseInset(binResult?.inset) ?? 0);
  const unplaced = $derived(
    tools.filter(
      (t) => t.outline.length >= 3 && !placements.some((p) => p.tool_id === t.id),
    ),
  );

  /** Post the board. `fit` omits the grid (the API sizes it and centres the group); `keep`
   *  names the grid so the placements are honoured exactly as sent. */
  async function request(mode: 'fit' | 'keep') {
    if (placements.length === 0 || generating) return;
    const opts = options();
    if (!validateOptions(opts)) return;
    const mine = ++seq;
    generating = true;
    error = null;
    try {
      const res = await layoutBin(gridFor(mode, grid), placements, opts);
      if (mine !== seq) {
        URL.revokeObjectURL(res.url);
        return;
      }
      if (binResult) URL.revokeObjectURL(binResult.url);
      binResult = res;
      const g = parseGrid(res.grid);
      if (g) grid = g;
      // adopt where the API actually cut: after a fit the group has been re-centred
      const answered = parsePlacements(res.placements);
      if (answered && answered.length === placements.length) placements = answered;
    } catch (e) {
      if (mine === seq) error = e instanceof Error ? e.message : String(e);
    } finally {
      if (mine === seq) generating = false;
    }
  }

  // A different tool joins the board; one already on it is simply selected.
  let shownId: number | null | undefined = undefined;
  $effect(() => {
    const id = tool?.id ?? null;
    if (id === shownId) return;
    shownId = id;
    outlineText = tool && tool.outline.length > 0 ? JSON.stringify(tool.outline) : '';
    error = null;
    outlineError = null;
    if (!tool) return;
    if (placements.some((p) => p.tool_id === tool.id)) return;
    if (placements.length === 0 && initialBin) {
      // the bin built right after the trace: show it as it is, centred on its grid
      binResult = initialBin;
      const g = parseGrid(initialBin.grid);
      grid = g;
      if (tool.outline.length >= 3) {
        placements = [
          seedPlacement(tool.id, g, tool.outline, parseInset(initialBin.inset) ?? 0),
        ];
      }
      return;
    }
    if (tool.outline.length >= 3) {
      placements = addPlacement(placements, tool.id, tool.outline, toolMap, grid, insetMm);
      const pending = tool.id;
      queueMicrotask(() => {
        if (shownId === pending) void request('fit');
      });
    }
  });

  const box = $derived(tool && tool.outline.length > 0 ? outlineBox(tool.outline) : null);

  function options(): BinOptions {
    return {
      height_units: Number(heightUnits),
      cutout_depth: Number(cutoutDepth),
      cutout_chamfer: Number(chamfer),
      magnets,
      stacking_lip: lip,
    };
  }

  function validateOptions(opts: BinOptions): boolean {
    if (!Number.isFinite(opts.height_units) || (opts.height_units ?? 0) <= 0) {
      error = 'height units must be a positive number';
      return false;
    }
    if (!Number.isFinite(opts.cutout_depth) || (opts.cutout_depth ?? 0) <= 0) {
      error = 'cutout depth must be a positive number';
      return false;
    }
    return true;
  }

  async function saveOutline(event: SubmitEvent) {
    event.preventDefault();
    if (!tool) return;
    let points;
    try {
      points = parseOutline(outlineText);
    } catch (e) {
      outlineError = e instanceof Error ? e.message : String(e);
      return;
    }
    generating = true;
    try {
      const updated = await setOutline(tool.id, points);
      onupdated(updated);
      outlineError = null;
    } catch (e) {
      outlineError = e instanceof Error ? e.message : String(e);
    } finally {
      generating = false;
    }
  }

  /** Drop a pending nudge burst: whatever action comes next posts the board itself. */
  function flushNudge() {
    if (nudgeTimer) {
      clearTimeout(nudgeTimer);
      nudgeTimer = null;
    }
  }

  /** A drag keeps the grid; a turn can need a wider one, so it fits (see modeFor). */
  async function place(next: Placement) {
    flushNudge();
    const prev = placements.find((p) => p.tool_id === next.tool_id);
    placements = upsertPlacement(placements, next);
    await request(prev ? modeFor(prev, next) : 'keep');
  }

  /** An arrow nudge moves the board at once; the request lands once the burst settles. */
  function nudge(next: Placement) {
    placements = upsertPlacement(placements, next);
    if (nudgeTimer) clearTimeout(nudgeTimer);
    nudgeTimer = setTimeout(() => {
      nudgeTimer = null;
      void request('keep');
    }, 300);
  }

  /** Add a stored tool to the board; the grid fits the group again. */
  async function add(toolId: number) {
    flushNudge();
    const t = tools.find((x) => x.id === toolId);
    if (!t || placements.some((p) => p.tool_id === toolId)) return;
    placements = addPlacement(placements, toolId, t.outline, toolMap, grid, insetMm);
    await request('fit');
  }

  /** Take a tool off the board; the last one leaves an empty view (the API refuses no tools). */
  async function removePlaced(toolId: number) {
    flushNudge();
    placements = removePlacement(placements, toolId);
    if (placements.length === 0) {
      if (binResult) URL.revokeObjectURL(binResult.url);
      binResult = null;
      error = null;
      return;
    }
    await request('fit');
  }

  async function fit() {
    flushNudge();
    await request('fit');
  }

  async function generate(event?: SubmitEvent) {
    event?.preventDefault();
    if (!tool) return;
    if (placements.length > 0 && grid) {
      await request('keep');
      return;
    }
    const opts = options();
    if (!validateOptions(opts)) return;
    generating = true;
    error = null;
    try {
      const res = await generateBinForTool(tool.id, opts);
      if (binResult) URL.revokeObjectURL(binResult.url);
      binResult = res;
      const g = parseGrid(res.grid);
      grid = g;
      if (tool.outline.length >= 3) {
        placements = [seedPlacement(tool.id, g, tool.outline, parseInset(res.inset) ?? 0)];
      }
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
      binResult = null;
    } finally {
      generating = false;
    }
  }
</script>

<section class="step">
  <h2>Bin &amp; 3D</h2>

  {#if !tool}
    <p class="muted">Trace an outline first, or pick a stored tool from the library.</p>
  {:else}
    <p class="muted">
      {tool.name}
      · measured thickness: {tool.thickness_mm === null ? 'not set' : `${tool.thickness_mm} mm`}
      {#if box}
        · outline {box.width.toFixed(1)} × {box.height.toFixed(1)} mm · {tool.outline.length} points
      {:else}
        · no outline yet
      {/if}
    </p>

    <form onsubmit={generate} class="bin-form">
      <h3>Bin</h3>
      <div class="row">
        <div>
          <label for="height-units">Height units</label>
          <input id="height-units" bind:value={heightUnits} inputmode="decimal" data-testid="height-units" />
        </div>
        <div>
          <label for="cutout-depth">Cutout depth (mm)</label>
          <input id="cutout-depth" bind:value={cutoutDepth} inputmode="decimal" data-testid="cutout-depth" />
        </div>
        <div>
          <label for="chamfer">Top chamfer (mm)</label>
          <input id="chamfer" bind:value={chamfer} inputmode="decimal" data-testid="chamfer" />
        </div>
      </div>
      <div class="row checks">
        <label class="check"><input type="checkbox" bind:checked={lip} /> stacking lip</label>
        <label class="check"><input type="checkbox" bind:checked={magnets} /> magnets</label>
      </div>
      <button type="submit" disabled={generating || tool.outline.length === 0} data-testid="generate-bin">
        {generating ? 'Generating…' : 'Generate bin'}
      </button>
      {#if tool.outline.length === 0}
        <p class="muted">Save an outline first.</p>
      {/if}
    </form>

    <div class="board-bar" data-testid="board-bar">
      <span class="muted placed-count">
        {placements.length} {placements.length === 1 ? 'tool' : 'tools'} on the board
      </span>
      {#each unplaced as t (t.id)}
        <button type="button" onclick={() => add(t.id)} disabled={generating} data-testid={`add-tool-${t.id}`}>
          + {t.name}
        </button>
      {/each}
      {#if placements.length > 0}
        <button type="button" onclick={fit} disabled={generating} data-testid="fit-grid" title="Fit the grid to the placed tools">
          Fit grid
        </button>
      {/if}
      <label class="snap-pick">
        Snap
        <select bind:value={snapStep} data-testid="snap-step" title="Snap a dropped tool to this step">
          {#each SNAP_STEPS as s (s)}
            <option value={s}>{s === 0 ? 'Off' : `${s} mm`}</option>
          {/each}
        </select>
      </label>
    </div>

    {#if error}
      <p class="error" role="alert">{error}</p>
    {/if}

    {#if binResult}
      <p class="info" data-testid="bin-info">
        {formatBinInfo(binResult.volume, binResult.triangles, binResult.grid)}
        {#if !binResult.watertight}· not watertight{/if}
      </p>
      <a href={binResult.url} download="bin.stl" data-testid="download-stl">Download STL</a>
    {/if}

    <div class="split">
      <div class="pane pane-2d" data-testid="layout-pane">
        {#if grid && placements.length > 0}
          <LayoutPlane
            {grid}
            {placements}
            tools={toolMap}
            {insetMm}
            {snapStep}
            busy={generating}
            onplace={place}
            onnudge={nudge}
            onremove={removePlaced}
          />
        {:else}
          <p class="muted placeholder">Generate a bin to lay out its pocket.</p>
        {/if}
      </div>
      <div class="pane pane-3d">
        <BinViewer url={binResult?.url ?? null} />
      </div>
    </div>

    <details class="outline-edit">
      <summary>Edit the outline points</summary>
      <form onsubmit={saveOutline}>
        <label for="outline">
          Points in millimetres, centred on the tool — JSON or one "x y" per line
        </label>
        <textarea
          id="outline"
          rows="5"
          bind:value={outlineText}
          placeholder="-20 -10&#10;20 -10&#10;20 10&#10;-20 10"
          data-testid="outline-input"
        ></textarea>
        <button type="submit" disabled={generating} data-testid="save-outline">
          {generating ? 'Saving…' : 'Save outline'}
        </button>
      </form>
      {#if outlineError}
        <p class="error" role="alert">{outlineError}</p>
      {/if}
    </details>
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
    margin: 0 0 0.25rem;
    font-size: 1.05rem;
  }
  h3 {
    margin: 1rem 0 0.5rem;
    font-size: 0.9rem;
    color: var(--muted);
    font-weight: 500;
  }
  .muted {
    color: var(--muted);
    margin: 0 0 0.75rem;
  }
  form {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
    max-width: 460px;
  }
  .row {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 0.5rem;
  }
  .row.checks {
    display: flex;
    gap: 1rem;
    align-items: center;
  }
  .check {
    display: flex;
    align-items: center;
    gap: 0.35rem;
    color: var(--text);
    margin: 0;
  }
  .check input {
    width: auto;
  }
  textarea {
    font-family: ui-monospace, monospace;
    resize: vertical;
  }
  .error {
    color: var(--danger);
  }
  .info {
    color: var(--accent);
    font-variant-numeric: tabular-nums;
    margin: 0.75rem 0 0.25rem;
  }
  a {
    color: var(--accent);
  }
  .board-bar {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
    align-items: center;
    margin-top: 0.75rem;
  }
  .board-bar .placed-count {
    margin: 0;
  }
  .board-bar button {
    font-size: 0.8rem;
    padding: 0.25rem 0.55rem;
  }
  .snap-pick {
    display: flex;
    align-items: center;
    gap: 0.35rem;
    font-size: 0.8rem;
    color: var(--muted);
    margin: 0;
  }
  .snap-pick select {
    font-size: 0.75rem;
    padding: 0.15rem 0.3rem;
    width: auto;
  }
  .split {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0.75rem;
    margin-top: 0.75rem;
    align-items: stretch;
  }
  .pane {
    min-width: 0;
    height: 420px;
  }
  .placeholder {
    margin: 0;
  }
  @media (max-width: 900px) {
    .split {
      grid-template-columns: 1fr;
    }
  }
  .outline-edit {
    margin-top: 1.25rem;
    border-top: 1px solid var(--line);
    padding-top: 0.75rem;
  }
  .outline-edit summary {
    cursor: pointer;
    color: var(--muted);
    font-size: 0.85rem;
    margin-bottom: 0.5rem;
  }
</style>
