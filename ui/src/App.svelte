<script lang="ts">
  import { onMount } from 'svelte';
  import {
    correctedPreviewUrl,
    createTool,
    emptyTrash,
    generateBinForTool,
    listTools,
    listTrashed,
    maskPreviewUrl,
    purgeTool,
    renameTool,
    restoreTool,
    trashTool,
    saveTraceOutline,
    setTraceReference,
    setTraceSheet,
    smoothTrace,
    tracePhoto,
    uploadTrace,
    type BinResult,
    type Point,
    type Tool,
    type TraceSession,
    type Traced,
    type TracedOutline,
    type Uploaded,
  } from './lib/api';
  import { largestOutline } from './lib/trace';
  import { outlineBox } from './lib/outline';
  import { cleanName, nextToolName } from './lib/home';
  import HomeStep from './components/HomeStep.svelte';
  import TraceStep from './components/TraceStep.svelte';
  import BinStep from './components/BinStep.svelte';
  import ToolDetail from './components/ToolDetail.svelte';
  import { steps, type View } from './lib/nav';

  let tools = $state<Tool[]>([]);
  /** The tools waiting in the trash: hidden from the library, restorable until emptied. */
  let trashed = $state<Tool[]>([]);
  let selectedId = $state<number | null>(null);
  let libraryError = $state<string | null>(null);

  // The workflow: one upload, its scale, its trace and the tool it becomes.
  let step = $state<View>('home');
  // Whether the workbench shows the scale handles rather than the traced result.
  let scaleShown = $state(false);
  let uploaded = $state<Uploaded | null>(null);
  let session = $state<TraceSession | null>(null);
  let photoUrl = $state<string | null>(null);
  let correctedRev = $state(0);
  let maskRev = $state(0);
  let traced = $state<Traced | null>(null);
  let picked = $state<number | null>(null);
  let autoBin = $state<BinResult | null>(null);
  // The trace model, and how long the last trace took (the API does not report it).
  let model = $state('birefnet-v2');
  // The outline smoothing level the traced ring is drawn (and cut) at; the backend's default
  // until the trace answers its own.
  let smoothLevel = $state(0.5);
  let smoothing = $state(false);
  // Whether the traced outline is enforced mirror-symmetric (a symmetric tool like pliers).
  let symmetrize = $state(false);
  let traceMs = $state<number | null>(null);

  let busy = $state(false);
  let tracing = $state(false);
  let photoError = $state<string | null>(null);
  let traceError = $state<string | null>(null);

  // Hand-edited points live only in this trace: whatever redraws the outline drops them.
  let handEdited = false;
  function keepEdits(): boolean {
    if (handEdited && !confirm('This redraws the outline and drops your point edits. Go ahead?')) return true;
    handEdited = false;
    return false;
  }

  let selected = $derived(tools.find((t) => t.id === selectedId) ?? null);
  const bar = $derived(
    steps({
      view: step,
      scaleShown,
      hasPhoto: uploaded !== null,
      traced: traced !== null,
      hasTool: selectedId !== null,
    }),
  );

  const correctedUrl = $derived(
    session && session.mm_per_px != null
      ? correctedPreviewUrl(session.id, correctedRev)
      : null,
  );

  // The mask overlay exists only once the trace answered its URL.
  const maskUrl = $derived(
    traced && session && traced.mask_url ? maskPreviewUrl(session.id, maskRev) : null,
  );

  async function refresh() {
    try {
      const [live, dead] = await Promise.all([listTools(), listTrashed()]);
      tools = live;
      trashed = dead;
      libraryError = null;
    } catch (e) {
      libraryError = e instanceof Error ? e.message : String(e);
    }
  }

  /** Move a tool to the trash. A trashed tool is no longer the selection. */
  async function ontrash(id: number) {
    try {
      await trashTool(id);
      if (selectedId === id) {
        selectedId = null;
        autoBin = null;
      }
      await refresh();
    } catch (e) {
      libraryError = e instanceof Error ? e.message : String(e);
    }
  }

  async function onrestore(id: number) {
    try {
      await restoreTool(id);
      await refresh();
    } catch (e) {
      libraryError = e instanceof Error ? e.message : String(e);
    }
  }

  /** Rename a tool; the answer is the whole tool, so the library and the aside follow. */
  async function onrename(id: number, name: string) {
    try {
      const tool = await renameTool(id, name);
      upsert(tool);
    } catch (e) {
      libraryError = e instanceof Error ? e.message : String(e);
    }
  }

  async function onpurge(id: number) {
    try {
      await purgeTool(id);
      await refresh();
    } catch (e) {
      libraryError = e instanceof Error ? e.message : String(e);
    }
  }

  async function onemptied() {
    try {
      await emptyTrash();
      await refresh();
      if (selectedId !== null && !tools.some((t) => t.id === selectedId)) {
        selectedId = null;
        autoBin = null;
      }
    } catch (e) {
      libraryError = e instanceof Error ? e.message : String(e);
    }
  }

  onMount(refresh);

  function upsert(tool: Tool) {
    const i = tools.findIndex((t) => t.id === tool.id);
    if (i >= 0) tools[i] = tool;
    else tools = [...tools, tool];
  }

  function selectTool(id: number) {
    selectedId = id;
    autoBin = null;
    step = 'bin';
  }

  /**
   * One drop of a photo uploads it and opens the trace step with the detected corners seeded.
   * Nothing is scaled or traced until the user confirms the paper corners (or the caliper
   * measure) on that step.
   */
  async function onfile(file: File) {
    if (keepEdits()) return;
    busy = true;
    photoError = null;
    traceError = null;
    try {
      if (photoUrl) URL.revokeObjectURL(photoUrl);
      const res = await uploadTrace(file);
      uploaded = res;
      session = res.trace;
      photoUrl = URL.createObjectURL(file);
      correctedRev += 1;
      traced = null;
      picked = null;
      traceMs = null;
      step = 'trace';
    } catch (e) {
      photoError = e instanceof Error ? e.message : String(e);
    } finally {
      busy = false;
    }
  }

  /** The trace itself, shared by the auto path and the trace step's button. */
  async function runTrace(id: number, modelId: string) {
    tracing = true;
    traceError = null;
    const started = performance.now();
    try {
      const res = await tracePhoto(id, modelId, smoothLevel, symmetrize);
      traced = res;
      scaleShown = false;
      smoothLevel = res.level ?? smoothLevel;
      symmetrize = res.symmetrize ?? symmetrize;
      // The largest candidate is the tool, not the speck beside it.
      picked = largestOutline(res.outlines);
      traceMs = performance.now() - started;
      maskRev += 1;
    } catch (e) {
      traceError = e instanceof Error ? e.message : String(e);
      traced = null;
      picked = null;
      traceMs = null;
    } finally {
      tracing = false;
    }
  }

  async function onsheet(corners: [number, number][], paper: string) {
    if (!session || keepEdits()) return;
    busy = true;
    traceError = null;
    try {
      session = await setTraceSheet(session.id, corners, paper);
      correctedRev += 1;
      traced = null;
      picked = null;
      traceMs = null;
    } catch (e) {
      traceError = e instanceof Error ? e.message : String(e);
      busy = false;
      return;
    }
    busy = false;
    // Confirming the scale is one step: the trace starts on its own in the chosen model.
    await ontrace(model);
  }

  async function onreference(start: [number, number], end: [number, number], lengthMm: number) {
    if (!session || keepEdits()) return;
    busy = true;
    traceError = null;
    try {
      session = await setTraceReference(session.id, start, end, lengthMm);
      correctedRev += 1;
      traced = null;
      picked = null;
      traceMs = null;
    } catch (e) {
      traceError = e instanceof Error ? e.message : String(e);
      busy = false;
      return;
    }
    busy = false;
    await ontrace(model);
  }

  async function ontrace(modelId: string) {
    if (!session || keepEdits()) return;
    await runTrace(session.id, modelId);
  }

  async function onsmooth(level: number, sym: boolean = symmetrize) {
    if (!session || !traced || keepEdits()) return;
    smoothing = true;
    traceError = null;
    try {
      traced = await smoothTrace(session.id, { level, symmetrize: sym });
      smoothLevel = traced.level ?? level;
      symmetrize = traced.symmetrize ?? sym;
      picked = largestOutline(traced.outlines);
    } catch (e) {
      traceError = e instanceof Error ? e.message : String(e);
      // the flag did not take: put the checkbox back where the session left it
      symmetrize = traced.symmetrize ?? false;
    } finally {
      smoothing = false;
    }
  }

  async function onsymmetry(on: boolean) {
    if (keepEdits()) return;
    symmetrize = on;
    await onsmooth(smoothLevel, on);
  }

  // A hand-edited ring from the trace step: store it on the session and show it as the picked
  // candidate, so the tool created next cuts exactly this ring.
  async function onoutline(points: Point[]): Promise<boolean> {
    if (!session || !traced) return false;
    const at = picked;
    if (at === null) return false;
    // A retrace or re-smooth replaces `traced` while the save is in flight: the answer
    // belongs to a ring that no longer exists, so drop it.
    const base = traced;
    traceError = null;
    try {
      const saved = await saveTraceOutline(session.id, points);
      if (traced !== base) return false;
      const box = outlineBox(points);
      traced = {
        ...traced,
        outlines: traced.outlines.map((o, i) =>
          i === at ? { ...o, points, width_mm: box.width, height_mm: box.height } : o,
        ),
      };
      session = { ...session, outline: saved.outline };
      handEdited = true;
      return true;
    } catch (e) {
      traceError = e instanceof Error ? e.message : String(e);
      return false;
    }
  }

  /** The workbench's one primary button: store the traced ring under the typed name, else
   *  "tool N", build its bin and open the bin view on the result. */
  async function generateFromTrace(name: string, thicknessMm: number | null) {
    if (busy || !traced || picked === null) return;
    const outline = traced.outlines[picked];
    if (!outline) return;
    await createFromOutline(cleanName(name) || nextToolName(tools), thicknessMm, outline);
  }

  async function createFromOutline(name: string, thicknessMm: number | null, outline: TracedOutline) {
    busy = true;
    traceError = null;
    try {
      // The traced outline is already the smoothed ring the user calibrated: the pocket must
      // cut it as drawn, so the tool keeps its vertices.
      const tool = await createTool(name, thicknessMm, outline.points, false);
      upsert(tool);
      handEdited = false;
      // Build the bin with the backend's defaults straight away, so the 3D view is the first
      // thing the step shows. The tool is stored by now: if this fails, the Bin step asks
      // again and shows why.
      autoBin = await generateBinForTool(tool.id).catch(() => null);
      selectedId = tool.id;
      step = 'bin';
    } catch (e) {
      traceError = e instanceof Error ? e.message : String(e);
    } finally {
      busy = false;
    }
  }

</script>

<header>
  <button class="brand" onclick={() => (step = 'home')} data-testid="brand-home" title="Home library">
    <span class="mark" aria-hidden="true">◈</span>
    <h1>sporvaerk</h1>
  </button>
  <span class="muted">tool storage pipeline</span>
  <nav class="steps" aria-label="Steps" data-testid="nav-steps">
    {#each bar as s, i (s.label)}
      <button
        class={s.current ? 'current' : ''}
        aria-current={s.current ? 'step' : undefined}
        disabled={!s.enabled}
        onclick={() => {
          step = s.view;
          if (s.scale !== undefined) scaleShown = s.scale;
        }}
        data-testid="step-{s.label.toLowerCase()}">{i + 1} {s.label}</button
      >
    {/each}
  </nav>
</header>

{#if libraryError}
  <p class="error" role="alert">{libraryError}</p>
{/if}

{#if step === 'home'}
  <HomeStep
    {tools}
    {trashed}
    busy={busy}
    error={photoError}
    onfile={onfile}
    onopen={selectTool}
    {ontrash}
    {onrestore}
    {onpurge}
    {onemptied}
    {onrename}
  />
{:else}
  <main class={step === 'bin' ? 'with-library' : ''}>
    {#if step === 'bin'}
      <aside class="library">
      <ul>
        {#each tools as tool (tool.id)}
          <li>
            <button
              class={tool.id === selectedId ? 'active' : ''}
              onclick={() => selectTool(tool.id)}
              data-testid="tool-row"
            >
              <span>{tool.name}</span>
              <span class="muted">{tool.thickness_mm === null ? '—' : `${tool.thickness_mm} mm`}</span>
            </button>
          </li>
        {:else}
          <li class="muted">No tools yet.</li>
        {/each}
      </ul>
      </aside>
    {/if}
    <div class="stack">
      {#if step === 'trace'}
        <TraceStep
          {uploaded}
          {session}
          {photoUrl}
          {scaleShown}
          {correctedUrl}
          {maskUrl}
          {traced}
          {picked}
          {busy}
          {tracing}
          {traceMs}
          {model}
          level={smoothLevel}
          {symmetrize}
          {smoothing}
          error={traceError}
          {onsheet}
          {onreference}
          {ontrace}
          onpick={(i) => (picked = i)}
          onmodel={(m) => (model = m)}
          onsmooth={onsmooth}
          onsymmetry={onsymmetry}
          {onoutline}
          oncontinue={generateFromTrace}
        />
      {:else}
        <BinStep
          tool={selected}
          {tools}
          {busy}
          initialBin={autoBin}
          onupdated={(t) => {
            upsert(t);
          }}
          {onrename}
        />
        {#if selected}
          <details class="advanced">
            <summary>Advanced: depth profile</summary>
            {#key selected.id}
              <ToolDetail tool={selected} onupdated={upsert} />
            {/key}
          </details>
        {/if}
      {/if}
    </div>
  </main>
{/if}

<style>
  header {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0.75rem;
    padding: 0.75rem 1rem 0.25rem;
  }
  h1 {
    font-size: 1.05rem;
    margin: 0;
  }
  .brand {
    display: inline-flex;
    align-items: center;
    gap: 0.4rem;
    background: none;
    border: none;
    padding: 0;
    cursor: pointer;
    color: var(--text);
  }
  .mark {
    color: var(--accent);
  }
  .muted {
    color: var(--muted);
  }
  .error {
    color: var(--danger);
    margin: 0.75rem 1rem 0;
  }
  .steps {
    display: flex;
    gap: 0.35rem;
    font-size: 0.85rem;
  }
  .steps button {
    padding: 0.25rem 0.6rem;
  }
  .steps .current {
    border-color: var(--accent);
    color: var(--accent);
  }
  .advanced summary {
    cursor: pointer;
    color: var(--muted);
    margin-bottom: 0.5rem;
  }
  main {
    display: grid;
    grid-template-columns: minmax(240px, 320px) 1fr;
    gap: 1rem;
    padding: 1rem;
    align-items: start;
  }
  main:not(.with-library) {
    grid-template-columns: 1fr;
  }
  .library {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }
  .library ul {
    list-style: none;
    padding: 0;
    margin: 0;
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
  }
  .library li button {
    width: 100%;
    display: flex;
    justify-content: space-between;
    text-align: left;
    gap: 0.5rem;
  }
  .library li button.active {
    border-color: var(--accent);
  }
  .stack {
    display: flex;
    flex-direction: column;
    gap: 1rem;
    min-width: 0;
  }
  @media (max-width: 700px) {
    main {
      grid-template-columns: 1fr;
    }
  }
</style>
