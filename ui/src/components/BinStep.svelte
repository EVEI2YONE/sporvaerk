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
  import { clampPlacement, gridCentre, parseGrid, type Grid } from '../lib/layout';
  import BinViewer from './BinViewer.svelte';
  import LayoutPlane from './LayoutPlane.svelte';

  let {
    tool,
    busy,
    initialBin,
    onupdated,
  }: {
    tool: Tool | null;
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

  /** The placed tool on the 2D plane and the grid the API answered for it. */
  let grid = $state<Grid | null>(null);
  let placement = $state<Placement | null>(null);

  // Bin options: the defaults are the backend's (lip + magnets on, depth 20, clearance 1).
  let heightUnits = $state('4');
  let cutoutDepth = $state('20');
  let chamfer = $state('0');
  let magnets = $state(true);
  let lip = $state(true);

  const outline = $derived(tool?.outline ?? []);
  // The plane looks tools up by id; only the selected tool is placed for now.
  const toolMap = $derived(new Map<number, typeof outline>(tool ? [[tool.id, outline]] : []));
  const placements = $derived(placement ? [placement] : []);

  /** Take the grid the API answered and centre the tool's pocket on it. */
  function seedFromResult(res: BinResult | null) {
    if (!res || !tool) return;
    const g = parseGrid(res.grid);
    grid = g;
    placement = g
      ? clampPlacement(
          { tool_id: tool.id, x_mm: gridCentre(g).x, y_mm: gridCentre(g).y, rotation_deg: 0 },
          g,
          tool.outline,
        )
      : null;
  }

  // A different tool shows its own outline; a freshly created one arrives with its bin.
  // A stored tool opened from a card has no bin yet: it is built straight away, so the step
  // never shows an empty viewer waiting for a click.
  let shownId: number | null | undefined = undefined;
  $effect(() => {
    const id = tool?.id ?? null;
    if (id === shownId) return;
    shownId = id;
    outlineText = tool && tool.outline.length > 0 ? JSON.stringify(tool.outline) : '';
    binResult = initialBin;
    seedFromResult(initialBin);
    error = null;
    outlineError = null;
    if (id !== null && initialBin === null && tool && tool.outline.length >= 3) {
      const pending = tool;
      queueMicrotask(() => {
        if (shownId === pending.id) void generate();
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

  /** Post a placement to the API and show the bin it answers. */
  async function place(next: Placement) {
    if (!tool || !grid || generating) return;
    const opts = options();
    if (!validateOptions(opts)) return;
    const previous = placement;
    placement = next;
    generating = true;
    error = null;
    try {
      const res = await layoutBin({ grid_x: grid.x, grid_y: grid.y }, [next], opts);
      if (binResult) URL.revokeObjectURL(binResult.url);
      binResult = res;
      const g = parseGrid(res.grid);
      if (g) grid = g;
    } catch (e) {
      placement = previous;
      error = e instanceof Error ? e.message : String(e);
    } finally {
      generating = false;
    }
  }

  async function generate(event?: SubmitEvent) {
    event?.preventDefault();
    if (!tool) return;
    const opts = options();
    if (!validateOptions(opts)) return;
    generating = true;
    error = null;
    try {
      if (grid && placement) {
        // regenerate at the placed layout with the new options
        const res = await layoutBin({ grid_x: grid.x, grid_y: grid.y }, [placement], opts);
        if (binResult) URL.revokeObjectURL(binResult.url);
        binResult = res;
        const g = parseGrid(res.grid);
        if (g) grid = g;
      } else {
        const res = await generateBinForTool(tool.id, opts);
        if (binResult) URL.revokeObjectURL(binResult.url);
        binResult = res;
        seedFromResult(res);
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
        {#if grid && placement}
          <LayoutPlane {grid} {placements} tools={toolMap} busy={generating} onplace={place} />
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
