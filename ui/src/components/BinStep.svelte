<script lang="ts">
  import { onDestroy, untrack } from 'svelte';
  import {
    createBin,
    deleteBin,
    generateBinForTool,
    layoutBin,
    listBins,
    setOutline,
    updateBin,
    type BinOptions,
    type BinResult,
    type Placement,
    type SavedBin,
    type Tool,
  } from '../lib/api';
  import { formatBinInfo, outlineBox, parseOutline } from '../lib/outline';
  import {
    parseGrid,
    parseInset,
    parsePlacements,
    gridMm,
    type Grid,
  } from '../lib/layout';
  import {
    MIN_DEPTH_MM,
    SNAP_STEPS,
    addPlacement,
    binBody,
    depthNote,
    gridFor,
    maxDepthMm,
    modeFor,
    removePlacement,
    sameBoard,
    seedPlacement,
    upsertPlacement,
    type BoardSnapshot,
  } from '../lib/layoutState';
  import { cleanName, shouldRename } from '../lib/home';
  import BinViewer from './BinViewer.svelte';
  import LayoutPlane from './LayoutPlane.svelte';
  import OutlinePad from './OutlinePad.svelte';

  let {
    tool,
    tools = [],
    busy,
    initialBin,
    onupdated,
    onrename,
  }: {
    tool: Tool | null;
    /** Every stored tool: the board can hold more than the selected one. */
    tools?: Tool[];
    busy: boolean;
    /** A bin the app already generated (right after the tool was created). */
    initialBin: BinResult | null;
    onupdated: (tool: Tool) => void;
    onrename: (id: number, name: string) => void;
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
  // True from a change until its request starts, so Download never offers the old solid.
  let waiting = $state(false);

  /** The stored bin this board is (null until the first change is written) and its write state. */
  let savedBinId = $state<number | null>(null);
  let saveState = $state<'idle' | 'saving' | 'saved' | 'failed'>('idle');
  let saveTimer: ReturnType<typeof setTimeout> | null = null;
  let writeSeq = 0;
  /** What the stored row holds: a board identical to this is not written again. */
  let lastSaved: BoardSnapshot | null = null;

  // Bin options: the defaults are the backend's (lip + magnets on, depth 20, clearance 1).
  let heightUnits = $state('4');
  let cutoutDepth = $state('20');
  let chamfer = $state('0');
  let magnets = $state(true);
  let lip = $state(true);
  // Gap left around every tool, mm.
  let clearance = $state('1');
  /** The solid already downloaded, so the next steps are offered only after that. */
  let downloaded = $state('');

  const outline = $derived(tool?.outline ?? []);
  const toolMap = $derived(new Map(tools.map((t) => [t.id, t.outline])));
  const insetMm = $derived(parseInset(binResult?.inset) ?? 0);
  const unplaced = $derived(
    tools.filter(
      (t) => t.outline.length >= 3 && !placements.some((p) => p.tool_id === t.id),
    ),
  );

  /** Post the board. `fit` omits the grid (the API sizes it and centres the group); `keep`
   *  names the grid so the placements are honoured exactly as sent. A user change is queued
   *  for the store; a board that was just loaded is not. */
  async function request(mode: 'fit' | 'keep', save = true) {
    if (placements.length === 0) return;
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
      if (save) queueSave();
    } catch (e) {
      if (mine === seq) error = e instanceof Error ? e.message : String(e);
    } finally {
      if (mine === seq) generating = false;
    }
  }

  /** The board as it would be stored, or null when there is nothing to store. The stored grid
   *  is the numbered one the answer reported, never the "fit" intent: a fit re-centres the
   *  group, so storing it would move a dragged tool on reload. */
  function snapshot(): BoardSnapshot | null {
    if (!grid || placements.length === 0) return null;
    const opts = options();
    return {
      grid,
      placements,
      height_units: opts.height_units ?? 0,
      cutout_depth: opts.cutout_depth ?? 0,
      cutout_chamfer: opts.cutout_chamfer ?? 0,
      magnets: opts.magnets ?? true,
      stacking_lip: opts.stacking_lip ?? true,
      clearance: opts.clearance ?? 1,
    };
  }

  /** Write the board: POST the first time, PUT after. A stale write is dropped; a board
   *  identical to the stored row is not written at all. */
  async function saveNow() {
    const snap = snapshot();
    if (!snap) return;
    if (lastSaved && sameBoard(snap, lastSaved)) return;
    const body = binBody(snap);
    const mine = ++writeSeq;
    saveState = 'saving';
    try {
      const row = savedBinId === null ? await createBin(body) : await updateBin(savedBinId, body);
      if (mine !== writeSeq) return;
      savedBinId = row.id;
      lastSaved = snap;
      saveState = 'saved';
    } catch {
      if (mine !== writeSeq) return;
      saveState = 'failed';
    }
  }

  /** Store the board about 400 ms after the last change lands. */
  function queueSave() {
    if (saveTimer) clearTimeout(saveTimer);
    saveTimer = setTimeout(() => {
      saveTimer = null;
      void saveNow();
    }, 400);
  }

  /** Write a pending save now (a pending one only; a clean board costs nothing). */
  async function flushSave() {
    if (saveTimer) {
      clearTimeout(saveTimer);
      saveTimer = null;
      await saveNow();
    }
  }

  /** Show a stored bin: its grid, placements and options, and the mesh rebuilt from them. */
  function adopt(row: SavedBin) {
    savedBinId = row.id;
    grid = { x: row.grid_x, y: row.grid_y };
    placements = row.placements;
    heightUnits = String(row.height_units);
    cutoutDepth = String(row.cutout_depth);
    chamfer = String(row.cutout_chamfer);
    magnets = row.magnets;
    lip = row.stacking_lip;
    clearance = String(row.clearance);
    saveState = 'idle';
    lastSaved = snapshot();
    void request('keep', false);
  }

  /** Selecting a tool opens the bin that holds it; with none it starts a fresh board with
   *  that tool alone. Nothing is written on load — a row appears on the first change. */
  async function loadTool(t: Tool) {
    flushNudge();
    await flushSave();
    if (shownId !== t.id) return;
    let rows: SavedBin[] = [];
    try {
      rows = await listBins(t.id);
    } catch {
      rows = [];
    }
    if (shownId !== t.id) return;
    if (rows.length > 0) {
      adopt(rows[0]);
      return;
    }
    savedBinId = null;
    lastSaved = null;
    saveState = 'idle';
    if (initialBin) {
      // the bin built right after the trace: show it as it is, centred on its grid
      binResult = initialBin;
      const g = parseGrid(initialBin.grid);
      grid = g;
      placements =
        t.outline.length >= 3
          ? [seedPlacement(t.id, g, t.outline, parseInset(initialBin.inset) ?? 0)]
          : [];
      return;
    }
    if (binResult) {
      URL.revokeObjectURL(binResult.url);
      binResult = null;
    }
    grid = null;
    placements = [];
    if (t.outline.length < 3) return;
    placements = [seedPlacement(t.id, null, t.outline, insetMm)];
    void request('keep', false);
  }

  // A different tool opens its bin; the board is no longer whatever the last tool showed.
  let shownId: number | null | undefined = undefined;
  $effect(() => {
    const id = tool?.id ?? null;
    if (id === shownId) {
      // the same tool saved again (outline or depth profile): the solid on screen is stale
      if (tool) untrack(() => void request('keep', false));
      return;
    }
    shownId = id;
    outlineText = tool && tool.outline.length > 0 ? JSON.stringify(tool.outline) : '';
    error = null;
    outlineError = null;
    if (!tool) return;
    void loadTool(tool);
  });

  const note = $derived(depthNote(Number(cutoutDepth), Number(heightUnits)));
  const box = $derived(tool && tool.outline.length > 0 ? outlineBox(tool.outline) : null);

  function options(): BinOptions {
    return {
      height_units: Number(heightUnits),
      cutout_depth: Number(cutoutDepth),
      cutout_chamfer: Number(chamfer),
      magnets,
      stacking_lip: lip,
      clearance: Number(clearance),
    };
  }

  function validateOptions(opts: BinOptions): boolean {
    if (!Number.isFinite(opts.height_units) || maxDepthMm(opts.height_units ?? 0) < MIN_DEPTH_MM) {
      error = `height units are too low for a ${MIN_DEPTH_MM} mm pocket`;
      return false;
    }
    if (!Number.isFinite(opts.cutout_depth) || (opts.cutout_depth ?? 0) <= 0) {
      error = 'the depth must be a positive number';
      return false;
    }
    if (!Number.isFinite(opts.cutout_chamfer) || (opts.cutout_chamfer ?? 0) < 0) {
      error = 'the edge softening must be a number, 0 or more';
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
    waiting = false;
  }

  onDestroy(flushNudge);

  /** A drag keeps the grid; a turn can need a wider one, so it fits (see modeFor). */
  async function place(next: Placement) {
    flushNudge();
    const prev = placements.find((p) => p.tool_id === next.tool_id);
    placements = upsertPlacement(placements, next);
    await request(prev ? modeFor(prev, next) : 'keep');
  }

  /** Post the board once a burst of arrow nudges or bin option edits settles. */
  function settle() {
    if (nudgeTimer) clearTimeout(nudgeTimer);
    waiting = true;
    nudgeTimer = setTimeout(() => {
      nudgeTimer = null;
      waiting = false;
      void request('keep');
    }, 300);
  }

  /** An arrow nudge moves the board at once; the request lands once the burst settles. */
  function nudge(next: Placement) {
    placements = upsertPlacement(placements, next);
    settle();
  }

  /** Add a stored tool to the board; the grid fits the group again. */
  async function add(toolId: number) {
    flushNudge();
    const t = tools.find((x) => x.id === toolId);
    if (!t || placements.some((p) => p.tool_id === toolId)) return;
    placements = addPlacement(placements, toolId, t.outline, toolMap, grid, insetMm);
    await request('fit');
  }

  /** Take a tool off the board; the last one deletes the stored bin and clears the view. */
  async function removePlaced(toolId: number) {
    if (placements.length === 1 && savedBinId !== null && !confirm('Remove the last tool? This deletes the saved bin.')) return;
    flushNudge();
    placements = removePlacement(placements, toolId);
    if (placements.length === 0) {
      if (binResult) URL.revokeObjectURL(binResult.url);
      binResult = null;
      error = null;
      const id = savedBinId;
      savedBinId = null;
      lastSaved = null;
      if (saveTimer) {
        clearTimeout(saveTimer);
        saveTimer = null;
      }
      saveState = 'idle';
      if (id !== null) {
        try {
          await deleteBin(id);
        } catch {
          // the row is already gone
        }
      }
      return;
    }
    await request('fit');
  }

  /** Discard the board: delete its stored row, if any, and clear the view. */
  async function newBin() {
    if (savedBinId !== null && !confirm('Delete this saved bin and start a new one?')) return;
    flushNudge();
    if (saveTimer) {
      clearTimeout(saveTimer);
      saveTimer = null;
    }
    const id = savedBinId;
    savedBinId = null;
    lastSaved = null;
    saveState = 'idle';
    if (id !== null) {
      try {
        await deleteBin(id);
      } catch {
        // the row is already gone
      }
    }
    if (binResult) URL.revokeObjectURL(binResult.url);
    binResult = null;
    placements = [];
    grid = null;
    error = null;
  }

  async function fit() {
    flushNudge();
    await request('fit');
  }

  async function generate(event?: SubmitEvent) {
    event?.preventDefault();
    flushNudge();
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
  <h2>Bin</h2>

  {#if !tool}
    <p class="muted">Trace an outline first, or pick a stored tool from the library.</p>
  {:else}
    <p class="muted">
      <input
        class="tool-name"
        value={tool.name}
        aria-label="Tool name"
        data-testid="bin-tool-name"
        onchange={(e) => {
          if (shouldRename(tool.name, e.currentTarget.value)) onrename(tool.id, cleanName(e.currentTarget.value));
        }}
      />
      {#if tool.thickness_mm !== null}· {tool.thickness_mm} mm thick{/if}
      {#if box}
        · {box.width.toFixed(0)} × {box.height.toFixed(0)} mm
      {:else}
        · no outline yet
      {/if}
    </p>

    <form onsubmit={generate} oninput={settle} class="bin-form">
      <h3>Size</h3>
      <div class="heights">
        {#each [3, 4, 6] as units (units)}
          <button
            type="button"
            class={heightUnits === String(units) ? 'on' : ''}
            onclick={() => {
              heightUnits = String(units);
              settle();
            }}
            data-testid="height-{units}">{units * 7} mm tall</button
          >
        {/each}
      </div>
      <div class="row">
        <div>
          <label for="height-units">Height units (1 = 7 mm)</label>
          <input id="height-units" bind:value={heightUnits} inputmode="decimal" data-testid="height-units" />
        </div>
        <div>
          <label for="cutout-depth">How deep tools sit (mm)</label>
          <input id="cutout-depth" bind:value={cutoutDepth} inputmode="decimal" data-testid="cutout-depth" />
        </div>
        <div>
          <label for="fit">Fit around each tool</label>
          <select id="fit" bind:value={clearance} data-testid="fit">
            <option value="0.5">Snug · 0.5 mm</option>
            <option value="1">Normal · 1 mm</option>
            <option value="1.5">Loose · 1.5 mm</option>
          </select>
        </div>
      </div>
      {#if tool.thickness_mm !== null}
        <p class="muted" data-testid="thickness-note">
          This tool's pocket depth comes from its thickness, not from the depth above.
        </p>
      {:else if note}<p class="muted" data-testid="depth-note">{note}</p>{/if}
      <h3>Finish</h3>
      <div class="row">
        <div>
          <label for="chamfer">Soften the top edge (mm)</label>
          <input id="chamfer" bind:value={chamfer} inputmode="decimal" data-testid="chamfer" />
        </div>
      </div>
      <div class="row checks">
        <label class="check"><input type="checkbox" bind:checked={lip} /> stackable</label>
        <label class="check"><input type="checkbox" bind:checked={magnets} /> magnet holes</label>
      </div>
      {#if placements.length === 0}
        <button type="submit" disabled={generating || tool.outline.length === 0} data-testid="generate-bin">
          {generating ? 'Generating…' : 'Generate bin'}
        </button>
      {/if}
      {#if tool.outline.length === 0}
        <p class="muted">Save an outline first.</p>
      {/if}
    </form>

    {#if error}
      <p class="error" role="alert">
        {error}
        {#if placements.length > 0}
          <button type="button" onclick={() => request('keep')} data-testid="retry-bin">Try again</button>
        {/if}
      </p>
    {/if}

    {#if binResult}
      <p class="info" data-testid="bin-info" title={formatBinInfo(binResult.volume, binResult.triangles, binResult.grid)}>
        {#if grid}{grid.x} × {grid.y} squares · {gridMm(grid).width} × {gridMm(grid).height} mm{/if}
        {#if !binResult.watertight}· not watertight{/if}
      </p>
      {#if generating || waiting}
        <p class="muted" role="status" data-testid="updating">Updating the bin…</p>
      {:else if !error}
        <a class="download" href={binResult.url} download="bin.stl" data-testid="download-stl" onclick={() => (downloaded = binResult?.url ?? '')}>Download STL</a>
        {#if downloaded === binResult.url}
          <p class="muted" data-testid="next-steps">
            Downloaded. {unplaced.length > 0 ? 'Add another tool to this bin with its + button, or press' : 'Press'} 1 Photo to trace a new one.
          </p>
        {/if}
      {/if}
    {/if}

    <div class="board-bar" data-testid="board-bar">
      <span class="muted placed-count">
        {placements.length} {placements.length === 1 ? 'tool' : 'tools'} on the board
        {#if saveState === 'saving'}
          · saving…
        {:else if saveState === 'saved'}
          · saved
        {:else if saveState === 'failed'}
          · not saved
        {/if}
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
        <button type="button" onclick={newBin} disabled={generating} data-testid="new-bin" title="Discard this board and start a new bin">
          New bin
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
      <summary>Edit the outline</summary>
      <OutlinePad bind:text={outlineText} frame={tool.outline} />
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
    grid-template-columns: repeat(auto-fit, minmax(8rem, 1fr));
    gap: 0.5rem;
  }
  .row input,
  .row select {
    width: 100%;
    min-width: 0;
  }
  .heights {
    display: flex;
    gap: 0.4rem;
  }
  .heights .on {
    border-color: var(--accent);
    color: var(--accent);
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
  .download {
    display: inline-block;
    align-self: flex-start;
    background: var(--accent);
    color: var(--bg);
    font-weight: 600;
    text-decoration: none;
    border-radius: var(--radius-sm);
    padding: 0.5rem 1.4rem;
  }
  .tool-name {
    width: 14rem;
    color: var(--text);
    font-weight: 600;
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
  @media (max-width: 700px) {
    .download {
      display: block;
      text-align: center;
      position: sticky;
      bottom: 0.5rem;
    }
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
