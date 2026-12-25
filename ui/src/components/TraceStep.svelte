<script lang="ts">
  import type { Point, TraceSession, Traced, TracedOutline, Uploaded } from '../lib/api';
  import {
    clampPoint,
    cornersFromPairs,
    cornersToPairs,
    insetQuad,
    orderCorners,
    formatSeconds,
    largestOutline,
    outlinePaths,
    polygonPoints,
    ringPath,
    smoothLevelLabel,
    symmetryPercent,
  } from '../lib/trace';
  import { deletePoint, insertPointOnEdge, movePoint, nearestEdge } from '../lib/edit';
  import {
    IDENTITY,
    ZOOM_STEP,
    handleRadius,
    imageLength,
    nudgeDelta,
    panBy,
    stageTransform,
    toImagePoint,
    zoomAbout,
    zoomTo,
    type ZoomState,
  } from '../lib/zoom';

  let {
    uploaded,
    session,
    photoUrl,
    correctedUrl,
    maskUrl,
    traced,
    picked,
    busy,
    error,
    tracing,
    traceMs,
    model,
    level,
    symmetrize,
    smoothing,
    onsheet,
    onreference,
    ontrace,
    onpick,
    onmodel,
    onsmooth,
    onsymmetry,
    onoutline,
  }: {
    uploaded: Uploaded | null;
    session: TraceSession | null;
    photoUrl: string | null;
    correctedUrl: string | null;
    maskUrl: string | null;
    traced: Traced | null;
    picked: number | null;
    busy: boolean;
    tracing: boolean;
    traceMs: number | null;
    model: string;
    /** The outline smoothing level the trace result was derived at. */
    level: number;
    /** Whether the outline is enforced mirror-symmetric. */
    symmetrize: boolean;
    smoothing: boolean;
    error: string | null;
    onsheet: (corners: [number, number][], paper: string) => void;
    onreference: (start: [number, number], end: [number, number], lengthMm: number) => void;
    ontrace: (model: string) => void;
    onpick: (index: number) => void;
    onmodel: (model: string) => void;
    onsmooth: (level: number, symmetrize?: boolean) => void;
    onsymmetry: (on: boolean) => void;
    /** Save a hand-edited ring (the frame TracedOutline.points uses); true on success. */
    onoutline: (points: Point[]) => Promise<boolean>;
  } = $props();

  type Mode = 'sheet' | 'reference';

  const PAPERS = [
    { id: 'a4', label: 'A4 — 210 × 297 mm' },
    { id: 'a3', label: 'A3 — 297 × 420 mm' },
    { id: 'letter', label: 'Letter — 216 × 279 mm' },
    { id: 'tabloid', label: 'Tabloid — 279 × 432 mm' },
  ];

  const MODELS = [
    { id: 'birefnet-v2', label: 'BiRefNet V2 — most accurate' },
    { id: 'birefnet-v2-lite', label: 'BiRefNet V2 lite — fastest' },
  ];

  // Local handle state: the user drags these before applying the scale.
  let mode = $state<Mode>('sheet');
  let paper = $state('a4');
  let corners = $state<Point[]>([]);
  let refStart = $state<Point | null>(null);
  let refEnd = $state<Point | null>(null);
  let refLength = $state('100');

  // One editor, two views: the uploaded photo with its scale handles, or the rectified result
  // with the mask overlaid. Each keeps its own zoom and pan so switching back loses nothing.
  let view = $state<'photo' | 'result'>('photo');
  let zoomPhoto = $state<ZoomState>({ ...IDENTITY });
  let zoomResult = $state<ZoomState>({ ...IDENTITY });
  const showResult = $derived(traced !== null && correctedUrl !== null && view === 'result');
  const zoom = $derived(showResult ? zoomResult : zoomPhoto);

  function setZoom(v: ZoomState) {
    if (showResult) zoomResult = v;
    else zoomPhoto = v;
  }

  let wrapEl = $state<HTMLElement | undefined>();
  let panning = $state(false);
  let wrapWidth = $state(0);
  let listEl = $state<HTMLElement | undefined>();
  let showMask = $state(true);
  // The slider's local value while the pointer is down; `level` is what the trace used.
  let sliderLevel = $state(0.5);
  let sliderBusy = $state(false);

  // Manual outline point editing on the picked candidate: the ring a trace answered, moved,
  // added to and cut back by hand. `editedPoints` is null until the first edit.
  let editing = $state(false);
  let editMode = $state<'move' | 'add' | 'remove'>('move');
  let editedPoints = $state<Point[] | null>(null);
  let editUndo = $state<Point[][]>([]);
  let editError = $state<string | null>(null);
  let editBusy = $state(false);
  let panMoved = $state(false);

  // A trace landing shows the result and resets its zoom (the geometry is new).
  let seenTraced: Traced | null = null;
  let lastTraced: Traced | null = null;
  $effect(() => {
    const t = traced;
    if (!t) {
      seenTraced = null;
      return;
    }
    if (t === seenTraced) return;
    seenTraced = t;
    // A re-smooth answers the same photo (same model and photo_mm): only a fresh trace
    // resets the view, so dragging the slider never bumps the zoom.
    const samePhoto =
      lastTraced !== null &&
      lastTraced.model === t.model &&
      lastTraced.photo_mm[0] === t.photo_mm[0] &&
      lastTraced.photo_mm[1] === t.photo_mm[1];
    lastTraced = t;
    view = 'result';
    if (!samePhoto) zoomResult = { ...IDENTITY };
    if (!sliderBusy && typeof t.level === 'number') sliderLevel = t.level;
    if (!samePhoto && listEl) listEl.scrollIntoView({ block: 'nearest', behavior: 'smooth' });
    // A new answer (trace, re-smooth, symmetry flip, saved edit) is derived geometry: the
    // hand edits belonged to the ring it replaces.
    editedPoints = null;
    editUndo = [];
    editError = null;
  });

  // Picking another candidate starts its ring clean.
  let lastPicked: number | null = null;
  $effect(() => {
    const p = picked;
    if (p === lastPicked) return;
    lastPicked = p;
    editedPoints = null;
    editUndo = [];
    editError = null;
  });

  async function commitSmooth(value: number) {
    if (!traced || sliderBusy) return;
    sliderBusy = true;
    try {
      await onsmooth(value);
    } finally {
      sliderBusy = false;
    }
  }

  function onSliderInput(event: Event) {
    const value = Number((event.currentTarget as HTMLInputElement).value);
    sliderLevel = value;
  }

  function onSliderChange(event: Event) {
    const value = Number((event.currentTarget as HTMLInputElement).value);
    void commitSmooth(value);
  }

  // A new upload seeds the handles from what the backend detected and resets the view.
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
    zoomPhoto = { ...IDENTITY };
    zoomResult = { ...IDENTITY };
    // The auto path traces before this step mounts: keep the result view it arrived in.
    // `seenTraced` is a plain variable, so reading it does not re-run this effect.
    view = seenTraced !== null ? 'result' : 'photo';
  });

  // What the backend said the scale is: shown, never recomputed locally.
  const mmPerPx = $derived(session?.mm_per_px ?? null);
  const scaled = $derived(mmPerPx !== null);
  const outlineCount = $derived(traced?.outlines.length ?? 0);
  const photoMmW = $derived(traced?.photo_mm[0] ?? 0);
  const photoMmH = $derived(traced?.photo_mm[1] ?? 0);

  // The wrap's CSS width: the scale from image units to CSS pixels for handle and stroke sizes.
  $effect(() => {
    const el = wrapEl;
    if (!el) return;
    const measure = () => {
      wrapWidth = el.getBoundingClientRect().width;
    };
    measure();
    const ro = new ResizeObserver(measure);
    ro.observe(el);
    return () => ro.disconnect();
  });

  function wrapRect(): { width: number; height: number } {
    const r = wrapEl?.getBoundingClientRect();
    return { width: r?.width ?? 0, height: r?.height ?? 0 };
  }

  /** Map a pointer event to image pixels through the wrap's box, inverting the zoom. */
  function toImage(event: { clientX: number; clientY: number }): Point | null {
    const up = uploaded;
    const el = wrapEl;
    if (!up || !el) return null;
    const r = el.getBoundingClientRect();
    if (r.width === 0 || r.height === 0) return null;
    const p = toImagePoint(
      zoom,
      event.clientX - r.left,
      event.clientY - r.top,
      r.width,
      r.height,
      up.trace.width,
      up.trace.height,
    );
    return clampPoint(p, up.trace.width, up.trace.height);
  }

  /** Wheel zoom, added non-passively so the page does not scroll under the cursor. */
  $effect(() => {
    const el = wrapEl;
    if (!el) return;
    const onwheel = (event: WheelEvent) => {
      event.preventDefault();
      const r = el.getBoundingClientRect();
      // 1.15 per notch, the legacy editor's factor; exponential so out undoes in.
      const factor = Math.exp(-event.deltaY * 0.0016);
      setZoom(
        zoomAbout(zoom, factor, event.clientX - r.left, event.clientY - r.top, r.width, r.height),
      );
    };
    el.addEventListener('wheel', onwheel, { passive: false });
    return () => el.removeEventListener('wheel', onwheel);
  });

  /** Drag the image to pan, but only when the pointer did not land on a handle. */
  $effect(() => {
    const el = wrapEl;
    if (!el) return;
    const ondown = (event: PointerEvent) => {
      if (event.button !== 0) return;
      // Svelte 5 delegates events to the root, so a handle's stopPropagation() arrives too
      // late to hold this listener back: skip the pan when the press landed on a handle.
      const target = event.target as Element | null;
      if (target && target.closest('.handle')) return;
      const r = el.getBoundingClientRect();
      let lx = event.clientX;
      let ly = event.clientY;
      panning = true;
      panMoved = false;
      const move = (e: PointerEvent) => {
        const dx = e.clientX - lx;
        const dy = e.clientY - ly;
        lx = e.clientX;
        ly = e.clientY;
        if (dx !== 0 || dy !== 0) panMoved = true;
        setZoom(panBy(zoom, dx, dy, r.width, r.height));
      };
      const up = () => {
        panning = false;
        window.removeEventListener('pointermove', move);
        window.removeEventListener('pointerup', up);
      };
      window.addEventListener('pointermove', move);
      window.addEventListener('pointerup', up);
    };
    el.addEventListener('pointerdown', ondown);
    return () => el.removeEventListener('pointerdown', ondown);
  });

  function zoomIn() {
    const r = wrapRect();
    setZoom(zoomTo(zoom, zoom.scale * ZOOM_STEP, r.width, r.height));
  }

  function zoomOut() {
    const r = wrapRect();
    setZoom(zoomTo(zoom, zoom.scale / ZOOM_STEP, r.width, r.height));
  }

  function resetZoom() {
    setZoom({ ...IDENTITY });
  }

  /** Move one handle by a pointer position (drag) or by an image-pixel delta (arrow key). */
  function moveHandle(
    target: { kind: 'corner'; index: number } | { kind: 'ref'; which: 'start' | 'end' },
    p: Point,
  ) {
    const up = uploaded;
    if (!up) return;
    const clamped = clampPoint(p, up.trace.width, up.trace.height);
    if (target.kind === 'corner') {
      const next = corners.slice();
      next[target.index] = clamped;
      corners = next;
    } else if (target.which === 'start') {
      refStart = clamped;
    } else {
      refEnd = clamped;
    }
  }

  // One pointer drag handler shared by corners and caliper handles.
  let drag: { kind: 'corner'; index: number } | { kind: 'ref'; which: 'start' | 'end' } | null =
    null;

  function startDrag(
    event: PointerEvent,
    target: { kind: 'corner'; index: number } | { kind: 'ref'; which: 'start' | 'end' },
  ) {
    event.preventDefault();
    drag = target;
    const move = (e: PointerEvent) => {
      if (!drag) return;
      const p = toImage(e);
      if (!p) return;
      moveHandle(drag, p);
    };
    const up = () => {
      drag = null;
      window.removeEventListener('pointermove', move);
      window.removeEventListener('pointerup', up);
    };
    window.addEventListener('pointermove', move);
    window.addEventListener('pointerup', up);
  }

  /** Arrow keys nudge a focused handle by one image pixel (ten with Shift). */
  function nudge(
    event: KeyboardEvent,
    target: { kind: 'corner'; index: number } | { kind: 'ref'; which: 'start' | 'end' },
  ) {
    const d = nudgeDelta(event.key, event.shiftKey ? 10 : 1);
    if (!d) return;
    event.preventDefault();
    const current =
      target.kind === 'corner'
        ? corners[target.index]
        : target.which === 'start'
          ? refStart
          : refEnd;
    if (!current) return;
    moveHandle(target, { x: current.x + d.dx, y: current.y + d.dy });
  }

  function applySheet() {
    if (corners.length !== 4) return;
    const ordered = orderCorners(corners);
    corners = ordered;
    view = 'photo';
    // Confirming the scale also starts the trace: one confirmation, then the mask arrives.
    onsheet(cornersToPairs(ordered), paper);
  }

  function applyReference() {
    if (!refStart || !refEnd) return;
    const mm = Number(refLength);
    if (!Number.isFinite(mm) || mm <= 0) return;
    view = 'photo';
    onreference([refStart.x, refStart.y], [refEnd.x, refEnd.y], mm);
  }

  /** The caliper handles' distance in image pixels: the denominator the backend divides by. */
  const refSpan = $derived(
    refStart && refEnd ? Math.hypot(refEnd.x - refStart.x, refEnd.y - refStart.y) : null,
  );

  const sheetPolygon = $derived(corners.length === 4 ? polygonPoints(corners) : '');
  const caliperPath = $derived(
    refStart && refEnd
      ? `M ${refStart.x.toFixed(1)} ${refStart.y.toFixed(1)} L ${refEnd.x.toFixed(1)} ${refEnd.y.toFixed(1)}`
      : '',
  );

  // Handles and strokes live inside a scaled stage, so their sizes are given in CSS pixels and
  // converted: they stay grabbable whatever the photo's resolution or the zoom.
  const imgW = $derived(uploaded?.trace.width ?? 0);
  const hr = $derived(handleRadius(imgW, wrapWidth, zoom.scale));
  const stroke = $derived(imageLength(3, imgW, wrapWidth, zoom.scale));
  const handleStroke = $derived(imageLength(2, imgW, wrapWidth, zoom.scale));
  const ringStroke = $derived(imageLength(1.6, photoMmW, wrapWidth, zoom.scale));
  const zoomPercent = $derived(Math.round(zoom.scale * 100));
  // The symmetry axis of the picked outline, when the trace enforced it.
  const chosenSymmetry = $derived(picked !== null ? (traced?.outlines[picked]?.symmetry ?? null) : null);

  function ringOf(o: TracedOutline): string[] {
    return outlinePaths(o);
  }

  // ---- outline point editor ---------------------------------------------------------------
  const pickedOutline = $derived(traced && picked !== null ? (traced.outlines[picked] ?? null) : null);
  const editOrigin = $derived(
    pickedOutline ? { x: pickedOutline.origin_mm[0], y: pickedOutline.origin_mm[1] } : { x: 0, y: 0 },
  );
  // The ring on screen: the hand edits while there are any, else the traced candidate's ring.
  const shownPoints = $derived(editedPoints ?? pickedOutline?.points ?? []);
  const shownPath = $derived(ringPath(shownPoints, editOrigin));
  const editDirty = $derived(editedPoints !== null);
  // Handle sizes in the result view's units (photo millimetres), constant on screen. The
  // visible dot is small (a 166-point ring would otherwise be a wall of discs) and the stroke
  // is in the same units as the circle it outlines.
  const editHr = $derived(imageLength(4.5, photoMmW, wrapWidth, zoom.scale));
  const editStroke = $derived(imageLength(1.2, photoMmW, wrapWidth, zoom.scale));
  const editHitMm = $derived(imageLength(12, photoMmW, wrapWidth, zoom.scale));
  const editHint = $derived(
    editMode === 'move'
      ? 'Drag a point to move it · arrow keys nudge 0.5 mm (Shift 2 mm) · Delete removes it.'
      : editMode === 'add'
        ? 'Click the outline to add a point on the nearest edge.'
        : 'Click a point to remove it (an outline keeps at least three).',
  );

  /** A pointer position in the result view's own units: photo millimetres. */
  function toResultMm(event: { clientX: number; clientY: number }): Point | null {
    const el = wrapEl;
    if (!el) return null;
    const r = el.getBoundingClientRect();
    if (r.width === 0 || r.height === 0) return null;
    return toImagePoint(
      zoom,
      event.clientX - r.left,
      event.clientY - r.top,
      r.width,
      r.height,
      photoMmW,
      photoMmH,
    );
  }

  function applyEdit(next: Point[]) {
    editUndo = [...editUndo.slice(-49), shownPoints];
    editedPoints = next;
    editError = null;
  }

  function samePoints(a: Point[], b: Point[]): boolean {
    return a.length === b.length && a.every((p, i) => p.x === b[i].x && p.y === b[i].y);
  }

  function undoEdit() {
    const prev = editUndo[editUndo.length - 1];
    if (!prev) return;
    editUndo = editUndo.slice(0, -1);
    editedPoints = pickedOutline && samePoints(prev, pickedOutline.points) ? null : prev;
    editError = null;
  }

  function resetEdit() {
    editedPoints = null;
    editUndo = [];
    editError = null;
  }

  function toggleEditing() {
    editing = !editing;
    editMode = 'move';
    editError = null;
  }

  function removeAt(index: number) {
    const next = deletePoint(shownPoints, index);
    if (next) applyEdit(next);
    else editError = 'an outline needs at least three points';
  }

  /** Drag a vertex (move mode) or remove it (remove mode); the pan handler skips `.handle`. */
  function startEditDrag(event: PointerEvent, index: number) {
    event.preventDefault();
    if (editMode === 'remove') {
      removeAt(index);
      return;
    }
    if (editMode !== 'move') return;
    const base = shownPoints;
    const move = (e: PointerEvent) => {
      const at = toResultMm(e);
      if (!at) return;
      editedPoints = movePoint(base, index, { x: at.x - editOrigin.x, y: at.y - editOrigin.y });
    };
    const up = () => {
      if (editedPoints !== null) editUndo = [...editUndo.slice(-49), base];
      window.removeEventListener('pointermove', move);
      window.removeEventListener('pointerup', up);
    };
    window.addEventListener('pointermove', move);
    window.addEventListener('pointerup', up);
  }

  /** Arrow keys nudge a focused point 0.5 mm (Shift 2 mm); Delete/Backspace removes it. */
  function editKey(event: KeyboardEvent, index: number) {
    if (event.key === 'Delete' || event.key === 'Backspace') {
      event.preventDefault();
      removeAt(index);
      return;
    }
    const d = nudgeDelta(event.key, event.shiftKey ? 2 : 0.5);
    if (!d) return;
    event.preventDefault();
    const p = shownPoints[index];
    if (!p) return;
    applyEdit(movePoint(shownPoints, index, { x: p.x + d.dx, y: p.y + d.dy }));
  }

  // Add mode: a click on (or near) the outline inserts a point on its nearest edge.
  $effect(() => {
    const el = wrapEl;
    if (!el) return;
    const onclick = (event: MouseEvent) => {
      if (!editing || editMode !== 'add' || !showResult || panMoved) return;
      const target = event.target as Element | null;
      if (target && target.closest('.handle')) return;
      const at = toResultMm(event);
      if (!at) return;
      const hit = nearestEdge(shownPoints, { x: at.x - editOrigin.x, y: at.y - editOrigin.y });
      if (!hit || hit.distance > editHitMm) return;
      applyEdit(insertPointOnEdge(shownPoints, hit.edge, hit.point));
    };
    el.addEventListener('click', onclick);
    return () => el.removeEventListener('click', onclick);
  });

  async function saveEdit() {
    if (!editedPoints || editBusy) return;
    editBusy = true;
    editError = null;
    try {
      const ok = await onoutline(editedPoints);
      if (!ok) editError = 'the outline could not be saved';
    } finally {
      editBusy = false;
    }
  }
</script>

<section class="step">
  <h2>Step 2 · Scale &amp; trace</h2>
  {#if !uploaded || !photoUrl}
    <p class="muted">Upload a photo first.</p>
  {:else}
    <div class="grid">
      <div class="pane">
        <div class="toolbar">
          <div class="modes">
            {#if traced && correctedUrl}
              <button class={view === 'result' ? 'active' : ''} onclick={() => (view = 'result')} data-testid="tab-result">
                Traced result
              </button>
              <button class={view === 'photo' ? 'active' : ''} onclick={() => (view = 'photo')} data-testid="tab-photo">
                Adjust the scale
              </button>
            {:else}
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
            {/if}
          </div>
          <div class="zoom">
            <button onclick={zoomOut} disabled={zoom.scale <= 0.5} title="Zoom out" data-testid="zoom-out">−</button>
            <span class="zoom-level" data-testid="zoom-level">{zoomPercent}%</span>
            <button onclick={zoomIn} disabled={zoom.scale >= 20} title="Zoom in" data-testid="zoom-in">+</button>
            <button onclick={resetZoom} disabled={zoom.scale === 1} title="Fit" data-testid="zoom-reset">Fit</button>
          </div>
        </div>

        {#if traced && correctedUrl && view === 'result' && pickedOutline}
          <div class="edit-bar">
            <button
              class={editing ? 'active' : ''}
              onclick={toggleEditing}
              data-testid="outline-edit-toggle"
            >
              {editing ? 'Done' : 'Edit outline points'}
            </button>
            {#if editing}
              <button
                class={editMode === 'move' ? 'active' : ''}
                onclick={() => (editMode = 'move')}
                data-testid="edit-mode-move"
              >
                Move
              </button>
              <button
                class={editMode === 'add' ? 'active' : ''}
                onclick={() => (editMode = 'add')}
                data-testid="edit-mode-add"
              >
                Add point
              </button>
              <button
                class={editMode === 'remove' ? 'active' : ''}
                onclick={() => (editMode = 'remove')}
                data-testid="edit-mode-remove"
              >
                Remove point
              </button>
              <button onclick={undoEdit} disabled={editUndo.length === 0} data-testid="edit-undo">
                Undo
              </button>
              <button onclick={resetEdit} disabled={!editDirty && editUndo.length === 0} data-testid="edit-reset">
                Reset
              </button>
              <button class="primary" onclick={saveEdit} disabled={editBusy || !editDirty} data-testid="edit-save">
                {editBusy ? 'Saving…' : 'Save outline'}
              </button>
            {:else if editDirty}
              <span class="muted small">unsaved point edits</span>
              <button onclick={resetEdit} data-testid="edit-reset">Reset</button>
              <button class="primary" onclick={saveEdit} disabled={editBusy} data-testid="edit-save">
                {editBusy ? 'Saving…' : 'Save outline'}
              </button>
            {/if}
          </div>
          {#if editing}
            <p class="muted small edit-hint">
              {shownPoints.length} points · {editHint}
              {#if editDirty}· a smoothing change or a retrace discards unsaved edits{/if}
              {#if pickedOutline.holes.length > 0}· {pickedOutline.holes.length} hole(s) are not edited here{/if}
            </p>
          {/if}
          {#if editError}
            <p class="error" role="alert" data-testid="edit-error">{editError}</p>
          {/if}
        {/if}

        {#if traced && correctedUrl && view === 'result'}
          <div
            class="wrap {panning ? 'panning' : ''}"
            bind:this={wrapEl}
            data-testid="corrected-wrap"
            style="aspect-ratio: {photoMmW} / {photoMmH}"
          >
            <div class="stage" style="transform: {stageTransform(zoom)}">
              <img src={correctedUrl} alt="" draggable="false" data-testid="corrected-img" />
              {#if showMask && maskUrl}
                <img class="mask" src={maskUrl} alt="" draggable="false" data-testid="mask-overlay" />
              {/if}
              <svg
                viewBox="0 0 {photoMmW} {photoMmH}"
                preserveAspectRatio="none"
                class="overlay"
              >
                {#each traced.outlines as o, i (i)}
                  {#each ringOf(o) as d, k (k)}
                    <path
                      d={picked === i && k === 0 && editedPoints ? shownPath : d}
                      class={picked === i ? 'chosen' : ''}
                      stroke={picked === i ? '#7ab8ff' : '#ffb74d'}
                      stroke-width={ringStroke * (picked === i ? 1.2 : 0.8)}
                      fill={picked === i ? 'rgba(122,184,255,0.10)' : 'none'}
                      data-testid="result-ring-{i}-{k}"
                    />
                  {/each}
                  {#if editing && picked === i && shownPoints.length > 0}
                    {#each shownPoints as p, k (k)}
                      <circle
                        cx={editOrigin.x + p.x}
                        cy={editOrigin.y + p.y}
                        r={editHr}
                        class="handle edit-point {editMode === 'remove'
                          ? 'remove'
                          : editMode === 'add'
                            ? 'add'
                            : ''}"
                        role="slider"
                        tabindex="0"
                        aria-label="outline point {k + 1}"
                        aria-valuenow={Math.round(editOrigin.x + p.x)}
                        aria-valuemin={0}
                        aria-valuemax={Math.round(Math.max(photoMmW, photoMmH))}
                        aria-valuetext="{(editOrigin.x + p.x).toFixed(1)}, {(editOrigin.y + p.y).toFixed(1)} mm"
                        stroke-width={editStroke}
                        onpointerdown={(e) => startEditDrag(e, k)}
                        onkeydown={(e) => editKey(e, k)}
                        data-testid="outline-point-{k}"
                      />
                    {/each}
                  {/if}
                {/each}
              </svg>
            </div>
          </div>
        {:else}
          <div
            class="wrap {panning ? 'panning' : ''}"
            bind:this={wrapEl}
            data-testid="photo-wrap"
            style="aspect-ratio: {uploaded.trace.width} / {uploaded.trace.height}"
          >
            <div class="stage" style="transform: {stageTransform(zoom)}">
              <img src={photoUrl} alt="" draggable="false" />
              <svg
                viewBox="0 0 {uploaded.trace.width} {uploaded.trace.height}"
                preserveAspectRatio="none"
                class="overlay"
              >
                {#if mode === 'sheet' && sheetPolygon}
                  <polygon
                    points={sheetPolygon}
                    fill="rgba(122,184,255,0.12)"
                    stroke="#7ab8ff"
                    stroke-width={stroke}
                  />
                  {#each corners as c, i (i)}
                    <circle
                      cx={c.x}
                      cy={c.y}
                      r={hr}
                      class="handle"
                      role="slider"
                      tabindex="0"
                      aria-label="sheet corner {i + 1}"
                      aria-valuenow={Math.round(c.x)}
                      aria-valuemin={0}
                      aria-valuemax={uploaded.trace.width}
                      aria-valuetext="{Math.round(c.x)}, {Math.round(c.y)} px"
                      stroke-width={handleStroke}
                      onpointerdown={(e) => startDrag(e, { kind: 'corner', index: i })}
                      onkeydown={(e) => nudge(e, { kind: 'corner', index: i })}
                      data-testid="corner-{i}"
                    />
                  {/each}
                {/if}
                {#if mode === 'reference' && refStart && refEnd}
                  <path d={caliperPath} stroke="#ffb74d" stroke-width={stroke * 1.3} fill="none" />
                  <circle
                    cx={refStart.x}
                    cy={refStart.y}
                    r={hr}
                    class="handle ref"
                    role="slider"
                    tabindex="0"
                    aria-label="caliper start"
                    aria-valuenow={Math.round(refStart.x)}
                    aria-valuemin={0}
                    aria-valuemax={uploaded.trace.width}
                    aria-valuetext="{Math.round(refStart.x)}, {Math.round(refStart.y)} px"
                    stroke-width={handleStroke}
                    onpointerdown={(e) => startDrag(e, { kind: 'ref', which: 'start' })}
                    onkeydown={(e) => nudge(e, { kind: 'ref', which: 'start' })}
                    data-testid="ref-start"
                  />
                  <circle
                    cx={refEnd.x}
                    cy={refEnd.y}
                    r={hr}
                    class="handle ref"
                    role="slider"
                    tabindex="0"
                    aria-label="caliper end"
                    aria-valuenow={Math.round(refEnd.x)}
                    aria-valuemin={0}
                    aria-valuemax={uploaded.trace.width}
                    aria-valuetext="{Math.round(refEnd.x)}, {Math.round(refEnd.y)} px"
                    stroke-width={handleStroke}
                    onpointerdown={(e) => startDrag(e, { kind: 'ref', which: 'end' })}
                    onkeydown={(e) => nudge(e, { kind: 'ref', which: 'end' })}
                    data-testid="ref-end"
                  />
                {/if}
              </svg>
            </div>
          </div>
        {/if}
        <p class="muted small note">
          {#if showResult}
            The sheet rectified, the mask laid over the photo · scroll to zoom, drag to pan.
          {:else}
            Scroll to zoom about the cursor · drag the photo to pan · drag a handle to move it, or
            focus it and nudge with the arrow keys (Shift = 10 px).
          {/if}
        </p>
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
          <button class="primary" onclick={applySheet} disabled={busy || tracing || corners.length !== 4} data-testid="apply-sheet">
            {tracing ? 'Scaling & tracing…' : 'Apply paper scale'}
          </button>
        {:else}
          <label for="ref-length">Measured length (mm)</label>
          <input id="ref-length" bind:value={refLength} inputmode="decimal" data-testid="ref-length" />
          <p class="muted small">Drag the two handles onto the ends of the part you measured with a caliper.</p>
          <p class="span" data-testid="ref-span">
            {#if refSpan !== null}
              {refSpan.toFixed(1)} px between the handles
            {:else}
              no span yet
            {/if}
          </p>
          <button class="primary" onclick={applyReference} disabled={busy || tracing || !refStart || !refEnd} data-testid="apply-reference">
            {tracing ? 'Scaling & tracing…' : 'Apply caliper scale'}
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
        <select id="model" value={model} onchange={(e) => onmodel(e.currentTarget.value)} data-testid="model-select">
          {#each MODELS as m (m.id)}
            <option value={m.id}>{m.label}</option>
          {/each}
        </select>
        <button
          class="primary"
          onclick={() => ontrace(model)}
          disabled={busy || tracing || !scaled}
          data-testid="run-trace"
        >
          {tracing ? 'Tracing…' : traced ? 'Trace again' : 'Trace the tool'}
        </button>
        {#if !scaled}
          <p class="muted small">Set the scale first — the trace starts on its own.</p>
        {:else if !traced && !tracing}
          <p class="muted small">Apply the scale to start the trace automatically.</p>
        {/if}

        {#if traced}
          <p class="trace-status" data-testid="trace-status">
            {traced.model} · {outlineCount} candidate{outlineCount === 1 ? '' : 's'}
            {#if traceMs !== null}· {formatSeconds(traceMs)}{/if}
          </p>
          <div class="smoothing">
            <label for="smooth-level">
              Outline smoothing
              <span class="value" data-testid="smooth-level-value">{smoothLevelLabel(sliderLevel)}</span>
            </label>
            <input
              id="smooth-level"
              type="range"
              min="0"
              max="1"
              step="0.05"
              value={sliderLevel}
              disabled={smoothing}
              oninput={onSliderInput}
              onchange={onSliderChange}
              data-testid="smooth-level"
            />
            <p class="muted small">
              0 keeps every corner the mask gave; 1 rounds the outline most. The cut follows this
              outline, so calibrate it here.
            </p>
          </div>
          <label class="check">
            <input
              type="checkbox"
              checked={symmetrize}
              disabled={smoothing}
              onchange={(e) => onsymmetry(e.currentTarget.checked)}
              data-testid="symmetrize"
            /> enforce symmetry
            {#if symmetrize && chosenSymmetry}
              <span class="muted small symmetry-score" data-testid="symmetry-score">
                symmetry {symmetryPercent(chosenSymmetry.score)}
              </span>
            {/if}
          </label>
          <p class="muted small">
            for a symmetric tool (pliers, scissors, wrenches): fits the mirror axis, averages the
            two halves and mirrors them. One-sided details are smoothed away.
          </p>
          {#if maskUrl}
            <label class="check">
              <input type="checkbox" bind:checked={showMask} data-testid="mask-toggle" /> show the mask overlay
            </label>
          {/if}
          <div class="candidates" bind:this={listEl}>
            <span class="group-label">Pick the tool outline</span>
            <ul>
              {#each traced.outlines as o, i (i)}
                <li>
                  <button
                    class={picked === i ? 'active' : ''}
                    onclick={() => onpick(i)}
                    data-testid="candidate-{i}"
                  >
                    <span>{o.width_mm.toFixed(1)} × {o.height_mm.toFixed(1)} mm</span>
                    <span class="muted">
                      {o.points.length} pts{o.holes.length > 0 ? ` · ${o.holes.length} hole(s)` : ''}
                    </span>
                  </button>
                </li>
              {:else}
                <li class="muted">The model found nothing — try the other model.</li>
              {/each}
            </ul>
          </div>
        {/if}
        {#if error}
          <p class="error" role="alert">{error}</p>
        {/if}
      </div>
    </div>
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
  .muted {
    color: var(--muted);
  }
  .smoothing {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
    margin: 0.5rem 0 0.25rem;
  }
  .smoothing label {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    font-size: 0.85rem;
    color: var(--muted);
  }
  .smoothing .value {
    color: var(--text);
    font-variant-numeric: tabular-nums;
    font-family: ui-monospace, monospace;
  }
  .smoothing input[type='range'] {
    width: 100%;
    accent-color: var(--accent);
  }
  .small {
    font-size: 0.82rem;
    margin: 0;
  }
  .note {
    margin-top: 0.35rem;
  }
  .grid {
    display: grid;
    grid-template-columns: minmax(0, 1.4fr) minmax(220px, 1fr);
    gap: 1rem;
    align-items: start;
  }
  .pane {
    min-width: 0;
  }
  .toolbar {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 0.5rem;
    margin-bottom: 0.5rem;
    flex-wrap: wrap;
  }
  .modes,
  .zoom {
    display: flex;
    align-items: center;
    gap: 0.4rem;
  }
  .modes button.active {
    border-color: var(--accent);
    color: var(--accent);
  }
  .zoom-level {
    min-width: 3.2rem;
    text-align: center;
    color: var(--muted);
    font-variant-numeric: tabular-nums;
    font-size: 0.85rem;
  }
  .wrap {
    position: relative;
    line-height: 0;
    border: 1px solid var(--line);
    border-radius: 6px;
    overflow: hidden;
    user-select: none;
    touch-action: none;
    cursor: grab;
  }
  .wrap.panning {
    cursor: grabbing;
  }
  .stage {
    position: absolute;
    inset: 0;
    transform-origin: 0 0;
  }
  .stage img {
    width: 100%;
    height: 100%;
    display: block;
  }
  .stage img.mask {
    position: absolute;
    inset: 0;
    opacity: 0.55;
    pointer-events: none;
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
    fill: rgba(122, 184, 255, 0.1);
  }
  .trace-status {
    color: var(--accent);
    font-variant-numeric: tabular-nums;
    font-size: 0.82rem;
    margin: 0.1rem 0 0;
  }
  .candidates {
    margin-top: 0.25rem;
  }
  .group-label {
    display: block;
    color: var(--muted);
    font-size: 0.85rem;
  }
  .candidates ul {
    margin-top: 0.25rem;
  }
  .check {
    display: flex;
    align-items: center;
    gap: 0.35rem;
    color: var(--text);
    margin: 0;
    font-size: 0.85rem;
  }
  .check input {
    width: auto;
  }
  .handle {
    fill: rgba(122, 184, 255, 0.55);
    stroke: #fff;
    cursor: grab;
  }
  .handle.ref {
    fill: rgba(255, 183, 77, 0.6);
  }
  .handle:focus {
    outline: none;
    stroke: var(--accent);
  }
  .edit-point {
    fill: rgba(255, 183, 77, 0.8);
  }
  .edit-point.remove {
    fill: rgba(239, 68, 68, 0.85);
  }
  /* Add mode reads the click on the ring, not on a handle: let the pointer reach the wrap. */
  .edit-point.add {
    pointer-events: none;
  }
  .edit-bar {
    display: flex;
    align-items: center;
    gap: 0.4rem;
    flex-wrap: wrap;
    margin-bottom: 0.4rem;
  }
  .edit-bar button.active {
    border-color: var(--accent);
    color: var(--accent);
  }
  .edit-hint {
    margin-bottom: 0.4rem;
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
  .span {
    color: var(--muted);
    font-variant-numeric: tabular-nums;
    font-size: 0.82rem;
    margin: 0;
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
    .grid {
      grid-template-columns: 1fr;
    }
  }
</style>
