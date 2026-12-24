<script lang="ts">
  import { generateBinForTool, setOutline, type BinOptions, type BinResult, type Tool } from '../lib/api';
  import { formatBinInfo, outlineBox, parseOutline } from '../lib/outline';
  import BinViewer from './BinViewer.svelte';

  let { tool, onupdated }: { tool: Tool; onupdated: (tool: Tool) => void } = $props();

  let outlineText = $state('');
  let binResult = $state<BinResult | null>(null);
  let error = $state<string | null>(null);
  let outlineError = $state<string | null>(null);
  let busy = $state(false);

  // Bin options: the defaults are the backend's (lip + magnets on, depth 20, clearance 1).
  let heightUnits = $state('4');
  let cutoutDepth = $state('20');
  let chamfer = $state('0');
  let magnets = $state(true);
  let lip = $state(true);

  // A different tool shows its own outline and drops the previous solid.
  $effect(() => {
    outlineText = tool.outline.length > 0 ? JSON.stringify(tool.outline) : '';
    binResult = null;
    error = null;
    outlineError = null;
  });

  const box = $derived(tool.outline.length > 0 ? outlineBox(tool.outline) : null);

  async function saveOutline(event: SubmitEvent) {
    event.preventDefault();
    let points;
    try {
      points = parseOutline(outlineText);
    } catch (e) {
      outlineError = e instanceof Error ? e.message : String(e);
      return;
    }
    busy = true;
    try {
      const updated = await setOutline(tool.id, points);
      onupdated(updated);
      outlineError = null;
    } catch (e) {
      outlineError = e instanceof Error ? e.message : String(e);
    } finally {
      busy = false;
    }
  }

  async function generate(event: SubmitEvent) {
    event.preventDefault();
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
    busy = true;
    error = null;
    try {
      binResult?.url && URL.revokeObjectURL(binResult.url);
      binResult = await generateBinForTool(tool.id, opts);
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
      binResult = null;
    } finally {
      busy = false;
    }
  }
</script>

<section class="detail">
  <h2>{tool.name}</h2>
  <p class="muted">
    measured thickness: {tool.thickness_mm === null ? 'not set' : `${tool.thickness_mm} mm`}
    {#if box}
      · outline {box.width.toFixed(1)} × {box.height.toFixed(1)} mm · {tool.outline.length} points
    {:else}
      · no outline yet
    {/if}
  </p>

  <form onsubmit={saveOutline}>
    <h3>Outline</h3>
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
    <button type="submit" disabled={busy} data-testid="save-outline">
      {busy ? 'Saving…' : 'Save outline'}
    </button>
  </form>
  {#if outlineError}
    <p class="error" role="alert">{outlineError}</p>
  {/if}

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
    <button type="submit" disabled={busy || tool.outline.length === 0} data-testid="generate-bin">
      {busy ? 'Generating…' : 'Generate bin'}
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
</section>

<style>
  .detail {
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
</style>
