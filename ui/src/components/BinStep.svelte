<script lang="ts">
  import {
    generateBinForTool,
    setOutline,
    type BinOptions,
    type BinResult,
    type Tool,
    type Traced,
    type TracedOutline,
  } from '../lib/api';
  import { formatBinInfo, outlineBox, parseOutline } from '../lib/outline';
  import BinViewer from './BinViewer.svelte';

  let {
    tool,
    traced,
    picked,
    busy,
    initialBin,
    onCreate,
    onupdated,
  }: {
    tool: Tool | null;
    traced: Traced | null;
    picked: number | null;
    busy: boolean;
    /** A bin the app already generated (right after the tool was created). */
    initialBin: BinResult | null;
    onCreate: (name: string, thicknessMm: number | null, outline: TracedOutline) => void;
    onupdated: (tool: Tool) => void;
  } = $props();

  let name = $state('');
  let thickness = $state('');
  let createError = $state<string | null>(null);

  let outlineText = $state('');
  let outlineError = $state<string | null>(null);
  let error = $state<string | null>(null);
  let binResult = $state<BinResult | null>(null);
  let generating = $state(false);

  // Bin options: the defaults are the backend's (lip + magnets on, depth 20, clearance 1).
  let heightUnits = $state('4');
  let cutoutDepth = $state('20');
  let chamfer = $state('0');
  let magnets = $state(true);
  let lip = $state(true);

  const candidate = $derived(traced && picked !== null ? (traced.outlines[picked] ?? null) : null);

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
    error = null;
    outlineError = null;
    if (id !== null && initialBin === null && tool && tool.outline.length >= 3) {
      const pending = tool;
      queueMicrotask(() => {
        if (shownId === pending.id) void generate();
      });
    }
  });

  // A fresh candidate seeds the name field so the common case is one click.
  $effect(() => {
    if (candidate && name === '') name = 'traced tool';
  });

  const box = $derived(tool && tool.outline.length > 0 ? outlineBox(tool.outline) : null);

  async function create(event: SubmitEvent) {
    event.preventDefault();
    const trimmed = name.trim();
    if (trimmed === '') {
      createError = 'a name is required';
      return;
    }
    const thicknessMm = thickness.trim() === '' ? null : Number(thickness);
    if (thicknessMm !== null && !Number.isFinite(thicknessMm)) {
      createError = 'thickness must be a number';
      return;
    }
    if (!candidate) {
      createError = 'pick an outline on the trace step first';
      return;
    }
    createError = null;
    onCreate(trimmed, thicknessMm, candidate);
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

  async function generate(event?: SubmitEvent) {
    event?.preventDefault();
    if (!tool) return;
    const opts: BinOptions = {
      height_units: Number(heightUnits),
      cutout_depth: Number(cutoutDepth),
      cutout_chamfer: Number(chamfer),
      magnets,
      stacking_lip: lip,
    };
    if (!Number.isFinite(opts.height_units) || (opts.height_units ?? 0) <= 0) {
      error = 'height units must be a positive number';
      return;
    }
    if (!Number.isFinite(opts.cutout_depth) || (opts.cutout_depth ?? 0) <= 0) {
      error = 'cutout depth must be a positive number';
      return;
    }
    generating = true;
    error = null;
    try {
      if (binResult) URL.revokeObjectURL(binResult.url);
      binResult = await generateBinForTool(tool.id, opts);
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
      binResult = null;
    } finally {
      generating = false;
    }
  }
</script>

<section class="step">
  <h2>Step 3 · Bin &amp; 3D</h2>

  {#if !tool}
    {#if candidate}
      <form onsubmit={create} class="create">
        <p class="muted">
          Turning the chosen outline ({candidate.width_mm.toFixed(1)} × {candidate.height_mm.toFixed(1)} mm,
          {candidate.points.length} points) into a stored tool.
        </p>
        <label for="tool-name">Tool name</label>
        <input id="tool-name" bind:value={name} placeholder="Bahco 2101G-160" data-testid="tool-name" />
        <label for="tool-thickness">Thickness (mm, optional)</label>
        <input id="tool-thickness" bind:value={thickness} placeholder="20" inputmode="decimal" data-testid="tool-thickness" />
        <button type="submit" class="primary" disabled={busy} data-testid="create-tool">
          {busy ? 'Creating…' : 'Create tool & build bin'}
        </button>
        {#if createError}
          <p class="error" role="alert">{createError}</p>
        {/if}
      </form>
    {:else}
      <p class="muted">Trace an outline first, or pick a stored tool from the library.</p>
    {/if}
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
      <BinViewer url={binResult.url} />
    {/if}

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
  .primary:not(:disabled) {
    border-color: var(--accent);
    color: var(--accent);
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
