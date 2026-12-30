<script lang="ts">
  import { onDestroy, untrack } from 'svelte';
  import {
    createBin,
    deleteBin,
    layoutBin,
    listBins,
    setFingerHoles,
    straightenTool,
    turnTool,
    updateBin,
    type BinOptions,
    type BinResult,
    type Cut,
    type Placement,
    type SavedBin,
    type Tool,
  } from '../lib/api';
  import {
    activeForPlacements,
    addToolToBoard,
    buildToolRows,
    flushBinWrites,
    isToolInBin,
    queueBinWrite,
    removeToolFromBoard,
    seedNewBinPlacements,
    type BinStart,
  } from '../lib/binTools';
  import { matchBinShortcut } from '../lib/binShortcuts';
  import { formatBinInfo, outlineBox } from '../lib/outline';
  import { alignedNote } from '../lib/summary';
  import { notchFromOutline } from '../lib/holes';
  import {
    HOLE_SHAPES,
    cutCornerRadius,
    cutHeight,
    cutWidth,
    cutWithShape,
    shapeLabel,
    sizedByRadius,
  } from '../lib/holeShape';
  import {
    GRID_PITCH_MM,
    clampChannelCentre,
    clampPlacement,
    parseGrid,
    parseInset,
    parseInterior,
    parsePlacements,
    type Grid,
  } from '../lib/layout';
  import {
    binBody,
    channelAtBinCentre,
    channelWithDepth,
    channelWithShape,
    channelWithSize,
    channelsSummary,
    gridFor,
    modeFor,
    sameBoard,
    seedPlacement,
    upsertPlacement,
    type BoardSnapshot,
  } from '../lib/layoutState';
  import {
    canRedoBoard,
    canUndoBoard,
    currentBoard,
    recordBoard,
    recordDiscard,
    redoBoard,
    sameBoardState,
    startBoardHistory,
    undoBoard,
    type BoardHistory,
    type BoardState,
  } from '../lib/binHistory';
  import {
    CHAMFER_RANGE,
    CLEARANCE_RANGE,
    HEIGHT_UNITS_RANGE,
    MARGIN_RANGE,
    PADDING_RANGE,
    PARAM_HINTS,
    TURN_RANGE,
    baseSummary,
    boardSummary,
    cutoutSummary,
    depthSlider,
    dimensionsSummary,
    parseMaxDepth,
    profileSummary,
    toolSummary,
  } from '../lib/drawer';
  import BinPlanePill from './BinPlanePill.svelte';
  import BinViewer from './BinViewer.svelte';
  import HelpTip from './HelpTip.svelte';
  import LayoutPlane from './LayoutPlane.svelte';
  import ProfileEditor from './ProfileEditor.svelte';
  import SliderField from './SliderField.svelte';

  let {
    tool,
    tools = [],
    busy,
    initialBin = null,
    start,
    onentry,
    onupdated,
    onselect,
  }: {
    tool: Tool | null;
    /** Every stored tool: the drawer lists the ones with outlines for this bin. */
    tools?: Tool[];
    busy: boolean;
    /** Optional pre-built bin (fallback when start is omitted). */
    initialBin?: BinResult | null;
    /** How this bin session opens or resumes across view stops. */
    start?: BinStart | null;
    onentry?: (next: BinStart) => void;
    onupdated: (tool: Tool) => void;
    /** Make another tool the active one for per-tool settings (without reloading the board). */
    onselect?: (id: number) => void;
  } = $props();

  /** The outline's turn: degrees clockwise, posted to the tool, and the API's last word. */
  let turnDeg = $state('0');
  let turnBusy = $state(false);
  let turnNote = $state<string | null>(null);
  let turnError = $state<string | null>(null);
  let error = $state<string | null>(null);
  let binResult = $state<BinResult | null>(null);
  let generating = $state(false);

  /** The settings drawer: collapsible to a narrow rail so the panes take the full width. */
  let drawerOpen = $state(true);

  /** The board: every placed tool, and the grid the API answered for it. */
  let grid = $state<Grid | null>(null);
  let placements = $state<Placement[]>([]);
  /** Bin-level finger channels: a scoop that spans several pockets, so it sits on the board. */
  let channels = $state<Cut[]>([]);
  /** Undo/redo over the board: one snapshot per committed change (grid, placements, channels, options). */
  let boardHistory = $state<BoardHistory | null>(null);
  let historyBusy = $state(false);
  /** A request sequence number: a stale answer must not overwrite a newer board. */
  let seq = 0;
  /** Replays the last failed layout, lookup, or delete. */
  let retryOp = $state<(() => void) | null>(null);
  /** Snap a dropped tool to this step (0 = off). */
  let snapStep = $state(0);
  /** The step the G key restores when snap is off. */
  let lastSnap = $state(1);
  /** Whether the plane's ? key list is open. */
  let pillHelp = $state(false);
  /** An arrow-key burst coalesces into one request (trailing debounce). */
  let nudgeTimer = $state.raw<ReturnType<typeof setTimeout> | null>(null);
  /** A drag or typing in a setting coalesces into one rebuild (trailing debounce). */
  let marginTimer = $state.raw<ReturnType<typeof setTimeout> | null>(null);

  interface BoardCtx {
    savedBinId: number | null;
    lastSaved: BoardSnapshot | null;
    dirty: boolean;
    live: boolean;
  }

  let binName = $state('');
  let saveState = $state<'idle' | 'saving' | 'saved' | 'failed'>('idle');
  let loaded = $state(false);
  let saveTimer: ReturnType<typeof setTimeout> | null = null;
  let inflightBuild: Promise<boolean> | null = null;
  let ctx: BoardCtx = { savedBinId: null, lastSaved: null, dirty: false, live: true };
  let destroyed = false;

  function nextCtx(dirty = false, savedBinId: number | null = null): BoardCtx {
    ctx.live = false;
    ctx = { savedBinId, lastSaved: null, dirty, live: true };
    return ctx;
  }

  function syncEntry(
    target = ctx,
    activeId: number | null = tool?.id ?? placements[0]?.tool_id ?? null,
  ) {
    if (!target.live || activeId === null) return;
    if (target.savedBinId !== null) {
      onentry?.({ kind: 'saved', binId: target.savedBinId, toolId: activeId });
    } else if (target.dirty) {
      onentry?.({ kind: 'new', toolIds: placements.map((p) => p.tool_id), activeId });
    }
  }

  // Bin options: the defaults are the backend's (lip + magnets on, depth 20, clearance 1).
  let heightUnits = $state('4');
  let cutoutDepth = $state('20');
  let clearance = $state('1');
  let chamfer = $state('0');
  let padding = $state('0');
  let margin = $state('5');
  let magnets = $state(true);
  let lip = $state(true);

  /** The finger-hole fields under Advanced; x and y are from the outline's centre. */
  const HOLE_PLACE = [
    ['x', 'Across (mm)'],
    ['y', 'Along (mm)'],
    ['rotation', 'Angle (°)'],
    ['corner_radius', 'Corner (mm)'],
  ] as const;

  // The tool's finger holes (the Tool group's list): a change posts the whole list.
  let holesBusy = $state(false);
  let holesError = $state<string | null>(null);
  const holes = $derived(tool?.finger_holes ?? []);

  const toolMap = $derived(new Map(tools.map((t) => [t.id, t.outline])));
  const holeMap = $derived(new Map(tools.map((t) => [t.id, t.finger_holes ?? []])));
  const toolRows = $derived(buildToolRows(tools, placements, tool?.id ?? null));
  /** The interior the plane draws and the clamps use: the API's last answered inset, or the
   *  margin the slider now names when that is larger (the wall/lip rule is the API's floor). */
  const insetMm = $derived(Math.max(parseInset(binResult?.inset) ?? 0, Number(margin) || 0));
  /** The interior the API clipped to (the keep-out drawn and the clip rect), when it reported one. */
  const interior = $derived(parseInterior(binResult?.interior ?? null));

  /** Post the board. `fit` omits the grid (the API sizes it and centres the group); `keep`
   *  names the grid so the placements are honoured exactly as sent. A user change is queued
   *  for the store; a board that was just loaded is not. */
  async function request(mode: 'fit' | 'keep', save = true) {
    if (placements.length === 0) return;
    retryOp = null;
    if (save) ctx.dirty = true;
    const opts = options();
    if (!validateOptions(opts)) return;
    const mine = ++seq;
    const myCtx = ctx;
    generating = true;
    error = null;
    let run: Promise<boolean> | null = null;
    run = (async (): Promise<boolean> => {
      try {
        const res = await layoutBin(gridFor(mode, grid), placements, opts);
        if (mine !== seq || !myCtx.live) {
          URL.revokeObjectURL(res.url);
          return false;
        }
        const g = parseGrid(res.grid);
        if (g) grid = g;
        // adopt where the API actually cut: after a fit the group has been re-centred
        const answered = parsePlacements(res.placements);
        if (answered && answered.length === placements.length) placements = answered;
        if (destroyed) {
          URL.revokeObjectURL(res.url);
          return true;
        }
        if (binResult) URL.revokeObjectURL(binResult.url);
        binResult = res;
        if (save || !boardHistory) recordBoardState();
        if (save) queueSave();
        return true;
      } catch (e) {
        if (mine === seq && myCtx.live && !destroyed) {
          error = e instanceof Error ? e.message : String(e);
          retryOp = () => {
            if (placements.length > 0) void request(mode, save);
          };
        }
        return false;
      } finally {
        if (run && inflightBuild === run) inflightBuild = null;
        if (mine === seq && !destroyed) generating = false;
      }
    })();
    if (save) inflightBuild = run;
    await run;
  }

  /** The board as an undoable snapshot, or null when there is nothing on it. */
  function boardState(): BoardState | null {
    if (!grid || placements.length === 0) return null;
    const opts = options();
    return {
      grid,
      placements,
      channels,
      name: binName,
      holes: placements.map((p) => [p.tool_id, holeMap.get(p.tool_id) ?? []]),
      height_units: opts.height_units ?? 0,
      cutout_depth: opts.cutout_depth ?? 0,
      cutout_chamfer: opts.cutout_chamfer ?? 0,
      magnets: opts.magnets ?? true,
      stacking_lip: opts.stacking_lip ?? true,
      clearance: opts.clearance ?? 1,
      padding: opts.padding ?? 0,
      margin_mm: opts.margin_mm ?? 5,
    };
  }

  /** Record the settled board as one history entry (skip an unchanged board). */
  function recordBoardState() {
    const st = boardState();
    if (!st) return;
    if (!boardHistory) {
      boardHistory = startBoardHistory(st);
      return;
    }
    const cur = currentBoard(boardHistory);
    if (cur !== null && sameBoardState(cur, st)) return;
    boardHistory = recordBoard(boardHistory, st);
  }

  /** Put a history state back on the board and rebuild the bin for it (no new entry).
   *  A null state is a discarded board: the board is emptied and nothing is rebuilt. */
  async function applyBoard(st: BoardState | null) {
    if (st === null) {
      await discardBoard();
      return;
    }
    clearRebuildTimers();
    const myCtx = ctx;
    grid = st.grid;
    placements = st.placements;
    channels = st.channels;
    binName = st.name ?? '';
    const nextActive = activeForPlacements(st.placements, tool?.id ?? null);
    if (nextActive !== null && nextActive !== (tool?.id ?? null)) {
      switchActiveTool(nextActive);
    }
    for (const [id, held] of st.holes ?? []) {
      if (JSON.stringify(held) !== JSON.stringify(holeMap.get(id) ?? [])) {
        onupdated(await setFingerHoles(id, held));
        if (!myCtx.live || destroyed) return;
      }
    }
    heightUnits = String(st.height_units);
    cutoutDepth = String(st.cutout_depth);
    clearance = String(st.clearance);
    chamfer = String(st.cutout_chamfer);
    magnets = st.magnets;
    lip = st.stacking_lip;
    padding = String(st.padding);
    margin = String(st.margin_mm);
    queueSave();
    await request('keep', false);
  }

  let canUndoHistory = $derived(boardHistory !== null && canUndoBoard(boardHistory));
  let canRedoHistory = $derived(boardHistory !== null && canRedoBoard(boardHistory));

  /** Undo one board change. */
  async function undoBoardNow() {
    if (!boardHistory || historyBusy) return;
    const h = undoBoard(boardHistory);
    if (!h) return;
    historyBusy = true;
    try {
      boardHistory = h;
      await applyBoard(currentBoard(h));
    } finally {
      historyBusy = false;
    }
  }

  /** Redo one board change. */
  async function redoBoardNow() {
    if (!boardHistory || historyBusy) return;
    const h = redoBoard(boardHistory);
    if (!h) return;
    historyBusy = true;
    try {
      boardHistory = h;
      await applyBoard(currentBoard(h));
    } finally {
      historyBusy = false;
    }
  }

  /** Start a fresh history at the board as it is now (after a load or a discard). */
  function resetHistory() {
    const st = boardState();
    boardHistory = st ? startBoardHistory(st) : null;
  }

  /** The board as it would be stored, or null when there is nothing to store. The stored grid
   *  is the numbered one the answer reported, never the "fit" intent: a fit re-centres the
   *  group, so storing it would move a dragged tool on reload. */
  function snapshot(): BoardSnapshot | null {
    if (!grid || placements.length === 0) return null;
    const opts = options();
    if (optionsError(opts) !== null) return null;
    return {
      grid,
      placements,
      height_units: opts.height_units ?? 0,
      cutout_depth: opts.cutout_depth ?? 0,
      cutout_chamfer: opts.cutout_chamfer ?? 0,
      magnets: opts.magnets ?? true,
      stacking_lip: opts.stacking_lip ?? true,
      clearance: opts.clearance ?? 1,
      padding: opts.padding ?? 0,
      margin_mm: opts.margin_mm ?? 5,
      channels,
      name: binName,
    };
  }

  function resetOptionsToDefaults() {
    heightUnits = '4';
    cutoutDepth = '20';
    clearance = '1';
    chamfer = '0';
    padding = '0';
    margin = '5';
    magnets = true;
    lip = true;
    channels = [];
    binName = '';
  }

  function clearRebuildTimers(): boolean {
    let pending = false;
    if (nudgeTimer) {
      clearTimeout(nudgeTimer);
      nudgeTimer = null;
      pending = true;
    }
    if (marginTimer) {
      clearTimeout(marginTimer);
      marginTimer = null;
      pending = true;
    }
    return pending;
  }

  async function deleteStoredBin(id: number, queued = true) {
    try {
      await (queued ? queueBinWrite(() => deleteBin(id)) : deleteBin(id));
    } catch (e) {
      if (!destroyed) {
        error = e instanceof Error ? e.message : String(e);
        retryOp = () => {
          error = null;
          retryOp = null;
          void deleteStoredBin(id);
        };
      }
    }
  }

  /** Write the board: POST the first time, PUT after. A saved bin is identified only by id. */
  function saveNow(wait: Promise<boolean> | null = null): Promise<void> {
    if (saveTimer) {
      clearTimeout(saveTimer);
      saveTimer = null;
    }
    const myCtx = ctx;
    const activeId = tool?.id ?? placements[0]?.tool_id ?? null;
    return queueBinWrite(async () => {
      if (wait && !(await wait)) return;
      const snap = snapshot();
      if (!myCtx.live || !snap) return;
      if (myCtx.lastSaved && sameBoard(snap, myCtx.lastSaved)) {
        if (!destroyed && myCtx.live && saveState === 'failed') saveState = 'saved';
        return;
      }
      if (!destroyed && myCtx.live) saveState = 'saving';
      try {
        const creating = myCtx.savedBinId === null;
        const body = binBody(snap);
        const row = creating
          ? await createBin(body)
          : await updateBin(myCtx.savedBinId as number, body);
        if (!myCtx.live) {
          if (creating) await deleteStoredBin(row.id, false);
          return;
        }
        myCtx.savedBinId = row.id;
        myCtx.lastSaved = snap;
        syncEntry(myCtx, activeId);
        if (!destroyed && myCtx.live) {
          saveState = 'saved';
        }
      } catch {
        if (!destroyed && myCtx.live) {
          saveState = 'failed';
        }
      }
    });
  }

  /** Store the board about 400 ms after the last change lands. */
  function queueSave() {
    ctx.dirty = true;
    if (saveTimer) clearTimeout(saveTimer);
    saveTimer = setTimeout(() => void saveNow(), 400);
  }

  /** Write any pending or in-flight edit and wait for every queued bin write to settle. */
  function flushSave(): Promise<void> {
    const pendingBuild = inflightBuild;
    const hadRebuild = clearRebuildTimers();
    if (pendingBuild || saveTimer || hadRebuild) return saveNow(pendingBuild);
    return flushBinWrites();
  }

  /** Show a stored bin: its grid, placements and options, and the mesh rebuilt from them. */
  function adopt(row: SavedBin) {
    const myCtx = nextCtx(false, row.id);
    binName = row.name;
    grid = { x: row.grid_x, y: row.grid_y };
    placements = row.placements;
    const nextActive = activeForPlacements(row.placements, tool?.id ?? null);
    if (nextActive !== null && nextActive !== (tool?.id ?? null)) {
      switchActiveTool(nextActive);
    }
    heightUnits = String(row.height_units);
    cutoutDepth = String(row.cutout_depth);
    clearance = String(row.clearance);
    chamfer = String(row.cutout_chamfer);
    magnets = row.magnets;
    lip = row.stacking_lip;
    padding = String(row.padding ?? 0);
    margin = String(row.margin_mm ?? 5);
    channels = row.channels ?? [];
    saveState = 'idle';
    myCtx.lastSaved = snapshot();
    syncEntry(myCtx, nextActive ?? tool?.id ?? null);
    resetHistory();
    void request('keep', false);
  }

  let loadSeq = 0;
  let initialized = false;

  /** Open or resume the bin session once on mount; active-tool switches never come back here. */
  async function openEntry(entry: BinStart) {
    const myLoad = ++loadSeq;
    const prevDone = flushSave();
    seq += 1;
    inflightBuild = null;
    generating = false;
    loaded = false;
    error = null;
    retryOp = null;
    await prevDone;
    if (myLoad !== loadSeq || destroyed) return;
    // The previous mount's first save may have published its bin ID while we waited.
    entry = start ?? entry;

    nextCtx(entry.kind === 'traced' || entry.kind === 'new');
    resetOptionsToDefaults();
    saveState = 'idle';
    if (binResult && (entry.kind !== 'traced' || binResult !== entry.bin)) {
      URL.revokeObjectURL(binResult.url);
      binResult = null;
    }
    grid = null;
    placements = [];
    boardHistory = null;
    turnDeg = '0';
    turnNote = null;
    turnError = null;
    holesError = null;

    if (entry.kind === 'traced') {
      const myCtx = ctx;
      binResult = entry.bin;
      grid = parseGrid(entry.bin.grid);
      const t = tools.find((x) => x.id === entry.toolId) ?? tool;
      placements =
        t && t.outline.length >= 3
          ? [seedPlacement(t.id, grid, t.outline, parseInset(entry.bin.inset) ?? 0)]
          : [];
      loaded = true;
      syncEntry();
      if (grid && placements.length > 0) {
        resetHistory();
        await saveNow();
      } else if (placements.length > 0 && myCtx.live) {
        await request('fit', true);
      }
      return;
    }

    if (entry.kind === 'new') {
      placements = seedNewBinPlacements(entry.toolIds, toolMap, Number(margin) || 0);
      loaded = true;
      syncEntry();
      if (placements.length > 0) {
        await request('fit', true);
      }
      return;
    }

    try {
      const rows = await listBins(entry.kind === 'tool' ? entry.toolId : undefined);
      if (myLoad !== loadSeq || destroyed) return;
      if (entry.kind === 'saved') {
        const found = rows.find((r) => r.id === entry.binId);
        if (!found) {
          error = 'Saved bin not found';
          retryOp = () => void openEntry(entry);
          return;
        }
        loaded = true;
        adopt(found);
        return;
      }
      loaded = true;
      if (rows.length > 0) {
        adopt(rows[0]);
        return;
      }
      const t = tools.find((x) => x.id === entry.toolId) ?? tool;
      if (!t || t.outline.length < 3) return;
      placements = [seedPlacement(t.id, null, t.outline, Number(margin) || 0)];
      void request('keep', false);
    } catch (e) {
      if (myLoad !== loadSeq || destroyed) return;
      error = e instanceof Error ? e.message : String(e);
      retryOp = () => void openEntry(entry);
    }
  }

  // Leaving the view writes any pending or in-flight edit so the library and stops stay current.
  onDestroy(() => {
    destroyed = true;
    if (binResult) {
      URL.revokeObjectURL(binResult.url);
      binResult = null;
    }
    syncEntry();
    void flushSave();
  });

  $effect(() => {
    if (initialized || start === null) return;
    const entry =
      start ??
      (tool
        ? initialBin
          ? { kind: 'traced', toolId: tool.id, bin: initialBin }
          : { kind: 'tool', toolId: tool.id }
        : null);
    if (!entry) return;
    initialized = true;
    untrack(() => void openEntry(entry));
  });

  // Ctrl+Z / Ctrl+Shift+Z / Ctrl+Y outside a text field step the board history.
  $effect(() => {
    const onkey = (event: KeyboardEvent) => {
      if (!(event.ctrlKey || event.metaKey) || event.altKey) return;
      const el = event.target as HTMLElement | null;
      const tag = el?.tagName?.toLowerCase();
      if (tag === 'input' || tag === 'textarea' || tag === 'select' || el?.isContentEditable) return;
      const k = event.key.toLowerCase();
      if (k === 'z' && event.shiftKey) {
        event.preventDefault();
        void redoBoardNow();
      } else if (k === 'z') {
        event.preventDefault();
        void undoBoardNow();
      } else if (k === 'y') {
        event.preventDefault();
        void redoBoardNow();
      }
    };
    window.addEventListener('keydown', onkey);
    return () => window.removeEventListener('keydown', onkey);
  });

  // The plane's keys: V (select), C (channel), G (snap) and ? (the key list). A text field
  // keeps its letters; Ctrl+Z and friends are the board history's.
  $effect(() => {
    const onkey = (event: KeyboardEvent) => {
      const el = event.target as HTMLElement | null;
      const tag = el?.tagName?.toLowerCase();
      if (tag === 'input' || tag === 'textarea' || tag === 'select' || el?.isContentEditable) return;
      const hit = matchBinShortcut(event);
      if (!hit) return;
      event.preventDefault();
      if (hit === 'channel') {
        if (loaded && !generating && grid) void addChannel();
      } else if (hit === 'snap') {
        toggleSnap();
      } else if (hit === 'shortcuts') {
        pillHelp = !pillHelp;
      }
      // 'select' is the plane's only mode: V keeps it.
    };
    window.addEventListener('keydown', onkey);
    return () => window.removeEventListener('keydown', onkey);
  });

  const box = $derived(tool && tool.outline.length > 0 ? outlineBox(tool.outline) : null);

  function options(): BinOptions {
    return {
      height_units: Number(heightUnits),
      cutout_depth: Number(cutoutDepth),
      clearance: Number(clearance),
      cutout_chamfer: Number(chamfer),
      padding: Number(padding),
      margin_mm: Number(margin),
      magnets,
      stacking_lip: lip,
      channels,
    };
  }

  function optionsError(opts: BinOptions): string | null {
    if (!Number.isFinite(opts.height_units) || (opts.height_units ?? 0) < HEIGHT_UNITS_RANGE.min) {
      return `height units must be ${HEIGHT_UNITS_RANGE.min} or more`;
    }
    if (!Number.isFinite(opts.cutout_depth) || (opts.cutout_depth ?? 0) <= 0) {
      return 'cutout depth must be a positive number';
    }
    if (!Number.isFinite(opts.cutout_chamfer) || (opts.cutout_chamfer ?? 0) < 0) {
      return 'chamfer must be a number, 0 or more';
    }
    if (!Number.isFinite(opts.clearance) || (opts.clearance ?? 0) < 0) {
      return 'clearance must be zero or more';
    }
    if (!Number.isFinite(opts.margin_mm) || (opts.margin_mm ?? 0) < 0) {
      return 'margin must be zero or more';
    }
    return null;
  }

  function validateOptions(opts: BinOptions): boolean {
    const msg = optionsError(opts);
    if (msg) error = msg;
    return msg === null;
  }

  /** Turn the stored outline by the field's degrees and rebuild the bin around it. */
  async function turnOutline() {
    if (!loaded || !tool) return;
    const targetId = tool.id;
    const myCtx = ctx;
    const deg = Number(turnDeg);
    if (!Number.isFinite(deg)) {
      turnError = 'the turn must be a number of degrees';
      return;
    }
    turnBusy = true;
    try {
      const updated = await turnTool(targetId, deg);
      onupdated(updated);
      if (destroyed || !myCtx.live) return;
      if (tool?.id === targetId) {
        turnDeg = '0';
        turnNote = null;
        turnError = null;
      }
      if (isToolInBin(placements, targetId)) await request('keep');
    } catch (e) {
      if (!destroyed && myCtx.live && tool?.id === targetId) {
        turnError = e instanceof Error ? e.message : String(e);
      }
    } finally {
      turnBusy = false;
    }
  }

  /** Straighten the stored outline: the API turns its long axis plumb and says by how much. */
  async function straightenOutline() {
    if (!loaded || !tool) return;
    const targetId = tool.id;
    const myCtx = ctx;
    turnBusy = true;
    try {
      const res = await straightenTool(targetId);
      onupdated(res.tool);
      if (destroyed || !myCtx.live) return;
      if (tool?.id === targetId) {
        turnNote = alignedNote(res.turned_deg);
        turnError = null;
      }
      if (isToolInBin(placements, targetId)) await request('keep');
    } catch (e) {
      if (!destroyed && myCtx.live && tool?.id === targetId) {
        turnError = e instanceof Error ? e.message : String(e);
      }
    } finally {
      turnBusy = false;
    }
  }

  /** Post the tool's finger holes, then rebuild the board so the bin shows the notch. */
  async function saveHoles(next: Cut[], toolId = tool?.id) {
    if (!loaded || toolId === undefined) return;
    const targetId = toolId;
    const myCtx = ctx;
    holesBusy = true;
    holesError = null;
    try {
      const updated = await setFingerHoles(targetId, next);
      onupdated(updated);
      if (destroyed || !myCtx.live) return;
      if (isToolInBin(placements, targetId)) await request('keep');
    } catch (e) {
      if (!destroyed && myCtx.live && tool?.id === targetId) {
        holesError = e instanceof Error ? e.message : String(e);
      }
    } finally {
      holesBusy = false;
    }
  }

  /** Add the pinch notch at the tool's long edge (a hole at the centre cuts nothing). */
  async function addNotch() {
    if (!tool) return;
    const cut = notchFromOutline(tool.outline);
    if (!cut) {
      holesError = 'the tool needs an outline before a notch can be placed';
      return;
    }
    await saveHoles([...holes, cut]);
  }

  /** Change one hole's radius, keeping its placement and shape. */
  async function setHoleRadius(i: number, value: string) {
    const r = Number(value);
    if (!Number.isFinite(r) || r <= 0) {
      holesError = 'radius must be a positive number';
      return;
    }
    const next = holes.map((h, k) => (k === i ? { ...h, radius: r } : h));
    await saveHoles(next);
  }

  /** A hole's position, angle or corner radius. */
  async function setHoleNumber(i: number, key: 'x' | 'y' | 'rotation' | 'corner_radius', value: string) {
    const v = Number(value);
    if (value.trim() === '' || !Number.isFinite(v)) {
      holesError = 'that field takes a number';
      return;
    }
    await saveHoles(holes.map((h, k) => (k === i ? { ...h, [key]: v } : h)));
  }

  /** Remove one hole. */
  async function removeHole(i: number) {
    await saveHoles(holes.filter((_, k) => k !== i));
  }

  /** Change one side (width or height) of a size-by-extent hole. */
  async function setHoleSide(i: number, side: 'width' | 'height', value: string) {
    const v = Number(value);
    if (!Number.isFinite(v) || v <= 0) {
      holesError = 'that side must be a positive number';
      return;
    }
    const next = holes.map((h, k) => (k === i ? { ...h, [side]: v } : h));
    await saveHoles(next);
  }

  /** Change one hole's shape, keeping the footprint and depth the shape family allows. */
  async function setHoleShape(i: number, shape: string) {
    const next = holes.map((h, k) => (k === i ? cutWithShape(h, shape as Cut['shape']) : h));
    await saveHoles(next);
  }

  /** Change (or clear, with an empty string) one hole's depth override. */
  async function setHoleDepth(i: number, value: string) {
    const text = value.trim();
    let depth: number | null = null;
    if (text !== '') {
      const d = Number(text);
      if (!Number.isFinite(d) || d <= 0) {
        holesError = 'depth must be a positive number';
        return;
      }
      depth = d;
    }
    const next = holes.map((h, k) => (k === i ? { ...h, depth_override: depth } : h));
    await saveHoles(next);
  }

  /** A drag keeps the grid; a turn can need a wider one, so it fits (see modeFor). */
  async function place(next: Placement, gridHint?: Grid | null) {
    clearRebuildTimers();
    const prev = placements.find((p) => p.tool_id === next.tool_id);
    placements = upsertPlacement(placements, next);
    // a reset carries the grid the element was in, so the restore is exact (no refit)
    if (gridHint) grid = gridHint;
    await request(gridHint ? 'keep' : prev ? modeFor(prev, next) : 'keep');
  }

  /** An arrow nudge moves the board at once; the request lands once the burst settles. */
  function nudge(next: Placement) {
    ctx.dirty = true;
    placements = upsertPlacement(placements, next);
    if (nudgeTimer) clearTimeout(nudgeTimer);
    nudgeTimer = setTimeout(() => {
      nudgeTimer = null;
      void request('keep');
    }, 300);
  }

  /** Switch which tool the per-tool drawer settings show, without reloading the board. */
  function switchActiveTool(id: number) {
    if (tool?.id === id) return;
    turnDeg = '0';
    turnNote = null;
    turnError = null;
    holesError = null;
    onselect?.(id);
    syncEntry(ctx, id);
  }

  /** Add a tool (checkbox tick or row click) or activate an already-placed row. */
  async function addPlaced(toolId: number, activate: boolean) {
    if (!loaded || (!isToolInBin(placements, toolId) && generating)) return;
    const change = addToolToBoard(
      placements,
      toolId,
      tool?.id ?? null,
      toolMap,
      grid,
      insetMm,
      activate,
    );
    if (change.kind === 'noop') return;
    switchActiveTool(change.activeId);
    if (change.kind === 'fit') {
      clearRebuildTimers();
      ctx.dirty = true;
      placements = change.placements;
      syncEntry(ctx, change.activeId);
      await request('fit');
    }
  }

  /** Remove a tool (shared by checkbox untick and the 2D plane); removing the last discards. */
  async function removePlaced(toolId: number) {
    if (!loaded || generating) return;
    const change = removeToolFromBoard(placements, toolId, tool?.id ?? null);
    if (change.kind === 'noop') return;
    clearRebuildTimers();
    switchActiveTool(change.activeId);
    if (change.kind === 'discard') {
      if (boardHistory !== null) {
        boardHistory = recordDiscard(boardHistory);
      }
      await discardBoard(change.activeId);
      return;
    }
    ctx.dirty = true;
    placements = change.placements;
    syncEntry(ctx, change.activeId);
    await request('fit');
  }

  /** Empty the board and delete its stored row by id (also what a redo of a discard does). */
  async function discardBoard(activeId = tool?.id ?? null) {
    clearRebuildTimers();
    if (saveTimer) {
      clearTimeout(saveTimer);
      saveTimer = null;
    }
    seq += 1;
    inflightBuild = null;
    generating = false;
    const id = ctx.savedBinId;
    nextCtx(true);
    binName = '';
    saveState = 'idle';
    if (binResult) URL.revokeObjectURL(binResult.url);
    binResult = null;
    placements = [];
    channels = [];
    grid = null;
    error = null;
    retryOp = null;
    syncEntry(ctx, activeId);
    if (id !== null) {
      await deleteStoredBin(id);
    }
  }

  async function fit() {
    clearRebuildTimers();
    await request('fit');
  }

  /** Add a channel scoop at the bin's centre and rebuild the board. */
  async function addChannel() {
    const cut = channelAtBinCentre(grid);
    if (!cut) return;
    channels = [...channels, cut];
    await request('keep');
  }

  /** G: snap off, or back to the step it last held. */
  function toggleSnap() {
    if (snapStep === 0) {
      snapStep = lastSnap;
    } else {
      lastSnap = snapStep;
      snapStep = 0;
    }
  }

  // The step G restores is the last one the pill's select held.
  $effect(() => {
    if (snapStep !== 0) lastSnap = snapStep;
  });

  /** The margin slider: the limit moves at once (every placed tool and channel is pulled
   *  inside it). */
  function setMargin(v: string) {
    margin = v;
    const m = Number(v);
    if (grid && Number.isFinite(m) && m >= 0) {
      const inset = Math.max(parseInset(binResult?.inset) ?? 0, m);
      placements = placements.map((p) =>
        clampPlacement(p, grid as Grid, toolMap.get(p.tool_id) ?? [], inset),
      );
      channels = channels.map((c) => clampChannelCentre(c, grid as Grid, inset));
    }
    rebuild();
  }

  /** A setting rebuilds the bin once it settles, so the download is what is on screen. */
  function rebuild() {
    if (!loaded) return;
    ctx.dirty = true;
    if (marginTimer) clearTimeout(marginTimer);
    marginTimer = setTimeout(() => {
      marginTimer = null;
      void request('keep');
    }, 300);
  }

  /** A grid typed by hand holds until Fit grid, or a tool is added or taken off. */
  async function setGrid(axis: 'x' | 'y', cells: number) {
    if (!grid || !Number.isInteger(cells) || cells < 1) return;
    grid = { ...grid, [axis]: cells };
    setMargin(margin);
  }

  /** Remove one channel and rebuild the board. */
  async function removeChannel(i: number) {
    channels = channels.filter((_, k) => k !== i);
    await request('keep');
  }

  /** A channel moved on the plane: take the new list and rebuild the board. */
  async function moveChannel(next: Cut[]) {
    channels = next;
    await request('keep');
  }

  /** Clear every channel and rebuild the board. */
  async function clearChannels() {
    channels = [];
    await request('keep');
  }

  /** Change one channel's shape, keeping its centre and depth. */
  async function setChannelShape(i: number, shape: string) {
    channels = channels.map((ch, k) =>
      k === i ? channelWithShape(ch, shape as Cut['shape']) : ch,
    );
    await request('keep');
  }

  /** Change one channel's width or height. */
  async function setChannelSize(i: number, side: 'width' | 'height', value: string) {
    const v = Number(value);
    if (!Number.isFinite(v) || v <= 0) return;
    channels = channels.map((ch, k) => (k === i ? channelWithSize(ch, side, v) : ch));
    await request('keep');
  }

  /** Change (or clear, with an empty string) one channel's depth override. */
  async function setChannelDepth(i: number, value: string) {
    const text = value.trim();
    let depth: number | null = null;
    if (text !== '') {
      const d = Number(text);
      if (!Number.isFinite(d) || d <= 0) return;
      depth = d;
    }
    channels = channels.map((ch, k) => (k === i ? channelWithDepth(ch, depth) : ch));
    await request('keep');
  }

  const retryBuild = $derived(!marginTimer && !nudgeTimer && retryOp !== null);
  const retrySave = $derived(!marginTimer && !nudgeTimer && !error && saveState === 'failed');

  const clearanceMm = $derived(Number(clearance));
  /** The cutout depth slider: the API's 5 mm floor to the ceiling its last answer reported. */
  const depthRange = $derived(depthSlider(parseMaxDepth(binResult?.maxDepth ?? null)));
  const gridSize = $derived(
    grid ? `${grid.x * GRID_PITCH_MM} × ${grid.y * GRID_PITCH_MM} mm` : null,
  );
</script>

<section class="binview">
  {#if !tool}
    <p class="muted">Trace an outline first, or pick a stored tool from the library.</p>
  {:else}
    <div class={drawerOpen ? 'layout' : 'layout collapsed'}>
      <aside class="drawer" data-testid="drawer" aria-label="Bin settings">
        <div class="drawer-head">
          {#if drawerOpen}
            <span class="drawer-title">Bin settings</span>
          {/if}
          <button
            type="button"
            class="drawer-toggle"
            onclick={() => (drawerOpen = !drawerOpen)}
            aria-expanded={drawerOpen}
            title={drawerOpen ? 'Collapse the settings' : 'Expand the settings'}
            data-testid="drawer-toggle"
          >
            {drawerOpen ? '◀' : '▶'}
          </button>
        </div>

        {#if drawerOpen}
          <div class="drawer-body">
            <fieldset class="drawer-fields" disabled={!loaded}>
              <section class="tools-group" data-testid="tool-list">
                <h4>Tools</h4>
                <ul>
                  {#each toolRows as row (row.tool.id)}
                    <li
                      class="tool-item {row.placed ? 'placed' : ''} {row.active ? 'active' : ''}"
                      data-testid="tool-item-{row.tool.id}"
                    >
                      <input
                        type="checkbox"
                        class="tool-check"
                        checked={row.placed}
                        disabled={!loaded || generating}
                        aria-label="Include {row.tool.name} in this bin"
                        data-testid="tool-check-{row.tool.id}"
                        onchange={() =>
                          void (row.placed ? removePlaced(row.tool.id) : addPlaced(row.tool.id, false))}
                      />
                      <button
                        type="button"
                        class="tool-select {row.active ? 'active' : ''}"
                        disabled={!loaded || (!row.placed && generating)}
                        aria-current={row.active ? 'true' : undefined}
                        onclick={() => void addPlaced(row.tool.id, true)}
                        data-testid="tool-row"
                      >
                        <span class="tool-name">{row.tool.name}</span>
                        <span class="tool-meta">{row.tool.thickness_mm === null ? '—' : `${row.tool.thickness_mm} mm`}</span>
                      </button>
                    </li>
                  {:else}
                    <li class="muted small">No tools with an outline yet.</li>
                  {/each}
                </ul>
              </section>

              <details class="sec" open data-testid="sec-dimensions">
                <summary>
                  <span class="sec-name">Dimensions</span>
                  <span class="sec-val" data-testid="summary-dimensions">
                    {dimensionsSummary(Number(heightUnits), grid, true, Number(margin))}
                  </span>
                </summary>
                <div class="sec-body">
                  <div class="fields">
                    <SliderField
                      id="height-units"
                      label="Height units"
                      help={PARAM_HINTS.height_units}
                      unit="u"
                      value={heightUnits}
                      range={HEIGHT_UNITS_RANGE}
                      testid="height-units"
                      oninput={(v) => ((heightUnits = v), rebuild())}
                    />
                  </div>
                  <p class="readout" data-testid="grid-readout">
                    {#if grid}
                      {grid.x}×{grid.y} grid · {gridSize}
                    {:else}
                      grid fits automatically
                    {/if}
                  </p>
                  <details class="adv">
                    <summary>Advanced</summary>
                    <div class="fields">
                      <SliderField
                        id="margin"
                        label="Outer margin"
                        help={PARAM_HINTS.margin}
                        unit="mm"
                        value={margin}
                        range={MARGIN_RANGE}
                        testid="margin"
                        oninput={(v) => setMargin(v)}
                      />
                      {#if grid}
                        {#each ['x', 'y'] as const as axis (axis)}
                          <div class="field">
                            <label for="grid-{axis}">Grid {axis === 'x' ? 'width' : 'length'} (cells)</label>
                            <input
                              id="grid-{axis}"
                              type="number"
                              min="1"
                              step="1"
                              value={grid[axis]}
                              data-testid="grid-{axis}"
                              onchange={(e) => setGrid(axis, Number(e.currentTarget.value))}
                            />
                          </div>
                        {/each}
                      {/if}
                    </div>
                  </details>
                </div>
              </details>

              <details class="sec" open data-testid="sec-cutout">
                <summary>
                  <span class="sec-name">Cutout</span>
                  <span class="sec-val" data-testid="summary-cutout">
                    {cutoutSummary(Number(cutoutDepth), clearanceMm, Number(chamfer), Number(padding))}
                  </span>
                </summary>
                <div class="sec-body">
                  {#if tool.thickness_mm !== null}
                    <p class="muted small">{tool.name}'s {tool.thickness_mm} mm thickness sets its pocket depth.</p>
                  {/if}
                  <div class="fields">
                    <SliderField
                      id="cutout-depth"
                      label="Cutout depth"
                      help={PARAM_HINTS.cutout_depth}
                      unit="mm"
                      value={cutoutDepth}
                      range={depthRange}
                      testid="cutout-depth"
                      oninput={(v) => ((cutoutDepth = v), rebuild())}
                    />
                    <SliderField
                      id="clearance"
                      label="Clearance"
                      help={PARAM_HINTS.clearance}
                      unit="mm"
                      value={clearance}
                      range={CLEARANCE_RANGE}
                      testid="clearance"
                      oninput={(v) => ((clearance = v), rebuild())}
                    />
                  </div>
                  <details class="adv">
                    <summary>Advanced</summary>
                    <div class="fields">
                      <SliderField
                        id="chamfer"
                        label="Top chamfer"
                        help={PARAM_HINTS.chamfer}
                        unit="mm"
                        value={chamfer}
                        range={CHAMFER_RANGE}
                        testid="chamfer"
                        oninput={(v) => ((chamfer = v), rebuild())}
                      />
                      <SliderField
                        id="padding"
                        label="Padding"
                        help={PARAM_HINTS.padding}
                        unit="mm"
                        value={padding}
                        range={PADDING_RANGE}
                        testid="padding"
                        oninput={(v) => ((padding = v), rebuild())}
                      />
                    </div>
                  </details>
                </div>
              </details>

              <details class="sec" open data-testid="sec-base">
                <summary>
                  <span class="sec-name">Base</span>
                  <span class="sec-val" data-testid="summary-base">
                    {baseSummary(lip, magnets)}
                  </span>
                </summary>
                <div class="sec-body">
                  <div class="fields">
                    <div class="switch-field">
                      <label class="switch">
                        <input
                          type="checkbox"
                          role="switch"
                          aria-checked={lip}
                          bind:checked={lip}
                          onchange={rebuild}
                          data-testid="stacking-lip"
                        />
                        <span class="switch-track" aria-hidden="true"></span>
                        <span class="switch-text">Stacking lip</span>
                      </label>
                      <HelpTip label="Stacking lip" text={PARAM_HINTS.lip} />
                    </div>
                    <div class="switch-field">
                      <label class="switch">
                        <input
                          type="checkbox"
                          role="switch"
                          aria-checked={magnets}
                          bind:checked={magnets}
                          onchange={rebuild}
                          data-testid="magnets"
                        />
                        <span class="switch-track" aria-hidden="true"></span>
                        <span class="switch-text">Magnets</span>
                      </label>
                      <HelpTip label="Magnets" text={PARAM_HINTS.magnets} />
                    </div>
                  </div>
                </div>
              </details>

              <details class="sec" open data-testid="sec-board">
                <summary>
                  <span class="sec-name">Board</span>
                  <span class="sec-val" data-testid="summary-board">
                    {boardSummary(placements.length, snapStep, saveState)}
                  </span>
                </summary>
                <div class="sec-body" data-testid="board-bar">
                  <div class="btn-row">
                  <span class="placed-count muted">
                    {placements.length} {placements.length === 1 ? 'tool' : 'tools'} on the board
                    {#if saveState === 'saving'}
                      · saving…
                    {:else if saveState === 'saved'}
                      · saved
                    {:else if saveState === 'failed'}
                      · not saved
                    {/if}
                  </span>
                  {#if placements.length > 0}
                    <button type="button" onclick={fit} disabled={generating} data-testid="fit-grid" title="Fit the grid to the placed tools">
                      Fit grid
                    </button>
                  {/if}
                  <button
                    type="button"
                    class="ghost"
                    onclick={undoBoardNow}
                    disabled={!canUndoHistory || generating || historyBusy}
                    data-testid="bin-undo"
                    title="Undo the last board change (Ctrl+Z)"
                  >Undo</button>
                  <button
                    type="button"
                    class="ghost"
                    onclick={redoBoardNow}
                    disabled={!canRedoHistory || generating || historyBusy}
                    data-testid="bin-redo"
                    title="Redo the last undone change (Ctrl+Shift+Z)"
                  >Redo</button>
                  </div>

                  {#if placements.length > 0}
                    <div class="field">
                      <label for="bin-name">Bin name</label>
                      <input
                        id="bin-name"
                        value={binName}
                        placeholder="named after its tools"
                        data-testid="bin-name"
                        onchange={(e) => {
                          binName = e.currentTarget.value.trim();
                          recordBoardState();
                          queueSave();
                        }}
                      />
                    </div>
                  {/if}

                  <h5 title="A finger scoop that spans several pockets">Finger channels</h5>
                  <p class="muted small" data-testid="channels-summary">
                    {channelsSummary(channels)} — a scoop across several pockets
                  </p>
                  {#each channels as ch, i (i)}
                    <div class="hole-row" data-testid="channel-row">
                      <div class="field shape">
                        <label for="channel-shape-{i}">Shape</label>
                        <select
                          id="channel-shape-{i}"
                          class="hole-shape"
                          aria-label="Channel shape"
                          data-testid="channel-shape-select"
                          disabled={generating}
                          value={ch.shape}
                          onchange={(e) => setChannelShape(i, e.currentTarget.value)}
                        >
                          {#each HOLE_SHAPES as s (s)}
                            <option value={s}>{shapeLabel(s)}</option>
                          {/each}
                        </select>
                      </div>
                      {#if sizedByRadius(ch.shape)}
                        <span class="hole-shape readout" data-testid="channel-shape">{ch.shape} r{ch.radius}</span>
                      {:else}
                        <div class="field">
                          <label for="channel-width-{i}">Width (mm)</label>
                          <input
                            id="channel-width-{i}"
                            value={ch.width ?? ch.radius * 2}
                            inputmode="decimal"
                            data-testid="channel-width"
                            onchange={(e) => setChannelSize(i, 'width', e.currentTarget.value)}
                          />
                        </div>
                        <div class="field">
                          <label for="channel-height-{i}">Height (mm)</label>
                          <input
                            id="channel-height-{i}"
                            value={ch.height ?? ch.radius * 2}
                            inputmode="decimal"
                            data-testid="channel-height"
                            onchange={(e) => setChannelSize(i, 'height', e.currentTarget.value)}
                          />
                        </div>
                      {/if}
                      <div class="field">
                        <label for="channel-depth-{i}">Depth (mm)</label>
                        <input
                          id="channel-depth-{i}"
                          value={ch.depth_override ?? ''}
                          placeholder="bin"
                          inputmode="decimal"
                          data-testid="channel-depth"
                          onchange={(e) => setChannelDepth(i, e.currentTarget.value)}
                        />
                      </div>
                      <button
                        type="button"
                        class="ghost"
                        disabled={generating}
                        data-testid="channel-remove"
                        title="Remove this channel"
                        onclick={() => removeChannel(i)}
                      >Remove</button>
                    </div>
                  {/each}
                  <div class="hole-actions">
                    {#if channels.length > 0}
                      <button
                        type="button"
                        class="ghost"
                        disabled={generating}
                        data-testid="clear-channels"
                        onclick={() => clearChannels()}
                      >Clear channels</button>
                    {/if}
                  </div>
                </div>
              </details>

              <details class="sec" open data-testid="sec-tool">
                <summary>
                  <span class="sec-name">Tool</span>
                  <span class="sec-val" data-testid="summary-tool">
                    {toolSummary(tool)}
                  </span>
                </summary>
                <div class="sec-body">
                  <h5 title="Notches cut into the pocket for your fingers">Finger holes</h5>
                  {#if holes.length === 0}
                    <p class="muted small" data-testid="holes-empty">No finger holes yet</p>
                  {/if}
                  {#each holes as h, i (i)}
                    <div class="hole-row" data-testid="hole-row">
                      <div class="field shape">
                        <label for="hole-shape-{i}">Shape</label>
                        <select
                          id="hole-shape-{i}"
                          class="hole-shape"
                          aria-label="Hole shape"
                          data-testid="hole-shape-select"
                          disabled={holesBusy}
                          value={h.shape}
                          onchange={(e) => setHoleShape(i, e.currentTarget.value)}
                        >
                          {#each HOLE_SHAPES as s (s)}
                            <option value={s}>{shapeLabel(s)}</option>
                          {/each}
                        </select>
                      </div>
                      {#if sizedByRadius(h.shape)}
                        <div class="field">
                          <label for="hole-radius-{i}">Radius (mm)</label>
                          <input
                            id="hole-radius-{i}"
                            value={h.radius}
                            inputmode="decimal"
                            data-testid="hole-radius"
                            onchange={(e) => setHoleRadius(i, e.currentTarget.value)}
                          />
                        </div>
                      {:else}
                        <div class="field">
                          <label for="hole-width-{i}">Width (mm)</label>
                          <input
                            id="hole-width-{i}"
                            value={cutWidth(h)}
                            inputmode="decimal"
                            data-testid="hole-width"
                            onchange={(e) => setHoleSide(i, 'width', e.currentTarget.value)}
                          />
                        </div>
                        <div class="field">
                          <label for="hole-height-{i}">Height (mm)</label>
                          <input
                            id="hole-height-{i}"
                            value={cutHeight(h)}
                            inputmode="decimal"
                            data-testid="hole-height"
                            onchange={(e) => setHoleSide(i, 'height', e.currentTarget.value)}
                          />
                        </div>
                      {/if}
                      <div class="field">
                        <label for="hole-depth-{i}">Depth (mm)</label>
                        <input
                          id="hole-depth-{i}"
                          value={h.depth_override ?? ''}
                          placeholder="pocket"
                          inputmode="decimal"
                          data-testid="hole-depth"
                          onchange={(e) => setHoleDepth(i, e.currentTarget.value)}
                        />
                      </div>
                      <details class="adv">
                        <summary>Advanced</summary>
                        <div class="fields">
                          {#each HOLE_PLACE as [key, label] (key)}
                            {#if key !== 'corner_radius' || h.shape === 'rounded_square'}
                              <div class="field">
                                <label for="hole-{key}-{i}">{label}</label>
                                <input
                                  id="hole-{key}-{i}"
                                  value={key === 'corner_radius' ? cutCornerRadius(h) : h[key]}
                                  inputmode="decimal"
                                  data-testid="hole-{key}"
                                  disabled={holesBusy}
                                  onchange={(e) => setHoleNumber(i, key, e.currentTarget.value)}
                                />
                              </div>
                            {/if}
                          {/each}
                        </div>
                      </details>
                      <button
                        type="button"
                        class="ghost"
                        disabled={holesBusy}
                        data-testid="hole-remove"
                        title="Remove this finger hole"
                        onclick={() => removeHole(i)}
                      >Remove</button>
                    </div>
                  {/each}
                  <div class="hole-actions">
                    <button
                      type="button"
                      disabled={holesBusy || !tool}
                      data-testid="add-notch"
                      title="Add a 44 x 26 mm notch at the deepest dip on the tool's long edge, else its middle"
                      onclick={() => addNotch()}
                    >+ Add notch</button>
                    {#if holes.length > 0}
                      <button
                        type="button"
                        class="ghost"
                        disabled={holesBusy}
                        data-testid="clear-holes"
                        onclick={() => saveHoles([])}
                      >Clear holes</button>
                    {/if}
                  </div>
                  {#if holesError}
                    <p class="error" role="alert" data-testid="holes-error">{holesError}</p>
                  {/if}

                  <h5 title="Turn or straighten the tool's outline">Outline</h5>
                  <div class="fields">
                    <SliderField
                      id="turn"
                      label="Turn"
                      help={PARAM_HINTS.turn}
                      unit="°"
                      value={turnDeg}
                      range={TURN_RANGE}
                      testid="turn"
                      oninput={(v) => (turnDeg = v)}
                    />
                  </div>
                  <button
                    type="button"
                    onclick={turnOutline}
                    disabled={turnBusy || generating}
                    data-testid="apply-turn"
                    title="Turn the tool's outline by the degrees above"
                  >
                    {turnBusy ? 'Turning…' : 'Turn'}
                  </button>
                  <button
                    type="button"
                    onclick={straightenOutline}
                    disabled={turnBusy || generating}
                    data-testid="straighten"
                    title="Turn the outline so its long axis is straight"
                  >
                    Straighten
                  </button>
                  {#if turnNote}
                    <p class="muted small" data-testid="turn-note">{turnNote}</p>
                  {/if}
                  {#if turnError}
                    <p class="error" role="alert" data-testid="turn-error">{turnError}</p>
                  {/if}

                  <h5 title="The tool's thickness along its axis, in millimetres">Thickness profile</h5>
                  <p class="muted small" data-testid="profile-note">
                    {profileSummary(tool.stations, tool.profile_step_mm ?? null)}
                  </p>
                  {#if tool.outline.length > 0}
                    {#key tool.id}
                      <ProfileEditor
                        {tool}
                        onsaved={(t) => {
                          onupdated(t);
                          rebuild();
                        }}
                      />
                    {/key}
                  {/if}
                </div>
              </details>
            </fieldset>

            {#if error}
              <p class="error" role="alert">{error}</p>
            {/if}
            {#if retryBuild || retrySave}
              <button
                type="button"
                class="ghost"
                onclick={() => (retryBuild ? retryOp?.() : void saveNow())}
                disabled={generating}
                data-testid={retryBuild ? 'retry-bin' : 'retry-save'}
              >{retryBuild ? 'Retry' : 'Retry save'}</button>
            {/if}
          </div>
        {/if}
      </aside>

      <div class="workspace">
        <div class="ws-head">
          <p class="muted tool-line">
            {tool.name}
            · measured thickness: {tool.thickness_mm === null ? 'not set' : `${tool.thickness_mm} mm`}
            {#if box}
              · outline {box.width.toFixed(1)} × {box.height.toFixed(1)} mm · {tool.outline.length} points
            {:else}
              · no outline yet
            {/if}
          </p>
          {#if binResult}
            <p class="info" data-testid="bin-info">
              {formatBinInfo(binResult.volume, binResult.triangles, binResult.grid)}
              {#if !binResult.watertight}· not watertight{/if}
            </p>
            <a href={binResult.url} download="bin.stl" data-testid="download-stl">Download STL</a>
          {/if}
          {#if generating}
            <span class="muted small" data-testid="bin-generating">Generating…</span>
          {/if}
        </div>

        <div class="split">
          <div class="pane pane-2d" data-testid="layout-pane">
            <div class="fill">
              {#if grid && placements.length > 0}
                <LayoutPlane
                  {grid}
                  {placements}
                  tools={toolMap}
                  {insetMm}
                  {interior}
                  {snapStep}
                  busy={generating}
                  {channels}
                  onplace={place}
                  onnudge={nudge}
                  onremove={removePlaced}
                  onchannel={moveChannel}
                  onremovechannel={(i) => void removeChannel(i)}
                  holes={holeMap}
                  onholes={(id, next) => void saveHoles(next, id)}
                />
              {:else}
                <p class="muted placeholder">
                  {#if tool.outline.length === 0}
                    Save an outline first.
                  {:else if placements.length === 0}
                    Tick a tool in the Tools section to lay out its pocket.
                  {:else if error}
                    Check the error in the drawer to build the bin.
                  {/if}
                </p>
              {/if}
            </div>
            <BinPlanePill
              bind:snapStep
              helpOpen={pillHelp}
              busy={!loaded || generating}
              canAdd={!!grid}
              canRecenter={placements.length > 0}
              onchannel={() => void addChannel()}
              onrecenter={() => void fit()}
              ontogglehelp={() => (pillHelp = !pillHelp)}
            />
          </div>
          <div class="pane pane-3d">
            <div class="fill">
              <BinViewer url={binResult?.url ?? null} />
            </div>
          </div>
        </div>
      </div>
    </div>
  {/if}
</section>

<style>
  .binview {
    min-width: 0;
  }
  h4 {
    margin: 0 0 0.4rem;
    font-size: var(--text-xs);
    text-transform: uppercase;
    letter-spacing: 0.04em;
    color: var(--muted);
    font-weight: 600;
  }
  h5 {
    margin: 0.2rem 0 0.1rem;
    font-size: var(--text-sm);
    color: var(--muted);
    font-weight: 600;
  }
  .muted {
    color: var(--muted);
  }
  .small {
    font-size: var(--text-xs);
  }
  .layout {
    display: grid;
    grid-template-columns: clamp(260px, 24vw, 380px) minmax(0, 1fr);
    gap: var(--space-4);
    align-items: stretch;
    min-height: calc(100vh - 120px);
  }
  .layout.collapsed {
    grid-template-columns: 40px minmax(0, 1fr);
  }
  .drawer {
    border: 1px solid var(--line);
    border-radius: 8px;
    background: var(--panel);
    display: flex;
    flex-direction: column;
    overflow: hidden;
    position: sticky;
    top: 0.5rem;
    max-height: calc(100vh - 100px);
    min-height: calc(100vh - 100px);
    align-self: start;
  }
  .drawer-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-4);
    border-bottom: 1px solid var(--line);
  }
  .drawer-title {
    font-size: var(--text-sm);
    text-transform: uppercase;
    letter-spacing: 0.04em;
    color: var(--muted);
    font-weight: 600;
  }
  .drawer-toggle {
    background: none;
    border: none;
    color: var(--muted);
    padding: 0.1rem 0.3rem;
    font-size: var(--text-sm);
  }
  .drawer-toggle:hover {
    color: var(--text);
  }
  .drawer-body {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-4) var(--space-5);
    overflow-y: auto;
    flex: 1;
    min-height: 0;
  }
  .drawer-fields {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    border: 0;
    margin: 0;
    padding: 0;
    min-width: 0;
  }
  .tools-group ul {
    list-style: none;
    padding: 0;
    margin: 0;
    display: flex;
    flex-direction: column;
    gap: 0.2rem;
  }
  .tool-item {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: 0.1rem 0.35rem;
    border: 1px solid transparent;
    border-radius: var(--radius-sm);
    background: transparent;
  }
  .tool-item.placed {
    background: var(--elevated);
    border-color: var(--line-2);
  }
  .tool-item.active {
    background: var(--accent-muted);
    border-color: var(--accent);
  }
  .tool-check {
    flex: 0 0 auto;
    width: 1rem;
    height: 1rem;
    margin: 0;
    padding: 0;
    accent-color: var(--accent);
    cursor: pointer;
  }
  .tool-check:disabled {
    cursor: default;
  }
  .tool-select {
    flex: 1 1 auto;
    min-width: 0;
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: var(--space-2);
    text-align: left;
    font-size: var(--text-sm);
    padding: 0.25rem 0.35rem;
    background: none;
    border: none;
    color: var(--muted);
  }
  .tool-item.placed .tool-select {
    color: var(--text);
  }
  .tool-item.active .tool-select {
    color: var(--text);
    font-weight: 600;
  }
  .tool-name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .tool-meta {
    flex: 0 0 auto;
    color: var(--muted);
    font-size: var(--text-xs);
    font-variant-numeric: tabular-nums;
  }
  .sec {
    border-top: 1px solid var(--line);
    padding: var(--space-3) 0 var(--space-2);
  }
  .sec summary {
    display: flex;
    align-items: baseline;
    gap: var(--space-2);
    cursor: pointer;
    list-style: none;
  }
  .sec summary::-webkit-details-marker {
    display: none;
  }
  .sec summary::before {
    content: '▸';
    color: var(--muted);
    font-size: var(--text-xs);
  }
  .sec[open] summary::before {
    content: '▾';
  }
  .sec-name {
    font-size: var(--text-md);
    font-weight: 600;
    white-space: nowrap;
  }
  .sec-val {
    margin-left: auto;
    color: var(--muted);
    font-family: inherit;
    font-variant-numeric: tabular-nums;
    font-size: var(--text-xs);
    text-align: right;
  }
  .sec-body {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding-top: var(--space-3);
  }
  .adv summary {
    cursor: pointer;
    color: var(--muted);
    font-size: var(--text-xs);
  }
  .adv .fields {
    padding-top: var(--space-2);
  }
  .sec-body input {
    width: 100%;
  }
  .sec-body label {
    font-size: var(--text-xs);
  }
  /* The fields of a group share one wrapping row: they fill the drawer's width before
     stacking, each keeping a usable minimum (two per row at 380 px, one at 260 px). */
  .fields {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: var(--space-3) var(--space-4);
  }
  .btn-row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }
  .readout {
    margin: 0;
    color: var(--muted);
    font-size: var(--text-xs);
    font-variant-numeric: tabular-nums;
  }
  .switch-field {
    position: relative;
    display: flex;
    align-items: center;
    flex: 1 1 8rem;
    min-width: 0;
  }
  .switch {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    flex: 1 1 auto;
    min-height: var(--control-h);
    color: var(--text);
    font-size: var(--text-sm);
    margin: 0;
    cursor: pointer;
  }
  .switch input {
    position: absolute;
    opacity: 0;
    width: 0;
    height: 0;
  }
  .switch-track {
    position: relative;
    flex: 0 0 auto;
    width: 2.4rem;
    height: 1.3rem;
    border-radius: 999px;
    background: var(--line-2);
    transition: background 0.15s ease;
  }
  .switch-track::after {
    content: '';
    position: absolute;
    top: 2px;
    left: 2px;
    width: calc(1.3rem - 4px);
    height: calc(1.3rem - 4px);
    border-radius: 50%;
    background: var(--muted);
    transition:
      transform 0.15s ease,
      background 0.15s ease;
  }
  .switch input:checked + .switch-track {
    background: var(--accent-muted);
  }
  .switch input:checked + .switch-track::after {
    transform: translateX(1.1rem);
    background: var(--accent);
  }
  .switch input:focus-visible + .switch-track {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }
  .switch-text {
    white-space: nowrap;
  }
  /* A hole or channel row: one compact wrapping card of labelled fields. */
  .hole-row {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: var(--space-2) var(--space-3);
    padding: var(--space-2) var(--space-3);
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
    background: var(--glass);
  }
  .hole-row .field {
    flex: 1 1 4.5rem;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }
  .hole-row .field.shape {
    flex: 1 1 6.5rem;
  }
  .hole-row label {
    margin: 0;
    font-size: var(--text-xs);
  }
  .hole-row input,
  .hole-row select {
    width: 100%;
    font-size: var(--text-sm);
    padding: 0.3rem 0.45rem;
  }
  .hole-row > button {
    flex: 0 0 auto;
    align-self: flex-end;
    font-size: var(--text-xs);
    padding: 0.3rem 0.55rem;
  }
  .hole-actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
  .hole-actions button {
    font-size: var(--text-xs);
    padding: 0.3rem 0.6rem;
  }
  .placed-count {
    font-size: var(--text-xs);
    margin: 0.1rem 0;
  }
  .sec-body > button {
    align-self: flex-start;
    font-size: var(--text-xs);
    padding: 0.3rem 0.6rem;
  }
  .error {
    color: var(--danger);
    margin: 0.2rem 0 0;
    font-size: var(--text-xs);
  }
  .workspace {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
    min-height: 0;
  }
  .ws-head {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0.75rem;
  }
  .tool-line {
    margin: 0;
    font-size: var(--text-sm);
  }
  .info {
    color: var(--accent);
    font-variant-numeric: tabular-nums;
    margin: 0;
    font-size: var(--text-sm);
  }
  .ws-head a {
    color: var(--accent);
    font-size: var(--text-sm);
  }
  .split {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0.75rem;
    align-items: stretch;
    flex: 1;
    min-height: 0;
  }
  /* The panes take the height the drawer leaves: the plane and the 3D view fill their pane
     instead of sizing it (an SVG with a viewBox would otherwise grow to its own aspect). */
  .pane {
    position: relative;
    min-width: 0;
    min-height: 460px;
  }
  .fill {
    position: absolute;
    inset: 0;
    display: grid;
  }
  .placeholder {
    margin: auto;
  }
  @media (max-width: 900px) {
    .layout,
    .layout.collapsed {
      grid-template-columns: 1fr;
    }
    .split {
      grid-template-columns: 1fr;
    }
  }
</style>
