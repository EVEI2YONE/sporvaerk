<script lang="ts">
  import Icon from './Icon.svelte';
  import { setTraceReference, setTraceSheet, tracePhoto, uploadTrace, type Point } from '../lib/api';
  import { hasScale, shotState, sideDepth, type Sheet, type ToolShots } from '../lib/sideProfile';
  import { cornersFromPairs, cornersToPairs, insetQuad, largestOutline, orderCorners } from '../lib/trace';

  /** The extra photos of a tool being traced. They are held until the tool is saved. Each is
   *  uploaded; once it has been looked at in the left pane, where its scale points are placed,
   *  Generate traces every one not traced yet, one at a time. A traced side photo's outline sets the depth along the length; the other angles are
   *  only kept with the tool. */
  let {
    shots,
    outline,
    model,
    onshots,
    onshow,
  }: {
    shots: ToolShots;
    /** The traced outline, empty until there is one. */
    outline: Point[];
    model: string;
    onshots: (change: (s: ToolShots) => ToolShots) => void;
    /** Put a view's photo in the left pane. */
    onshow: (view: string) => void;
  } = $props();

  const SIDES = [
    { view: 'left', name: 'Left side', hint: 'Lying on its side. Sets the depth.' },
    { view: 'right', name: 'Right side', hint: 'Also sets the depth.' },
  ];
  const MORE = [
    { view: 'back', name: 'Back', hint: 'Kept for reference.' },
    { view: 'top', name: 'Top', hint: 'Kept for reference.' },
    { view: 'bottom', name: 'Bottom', hint: 'Kept for reference.' },
  ];

  const waiting = $derived(
    Object.keys(shots.files).filter((v) => shots.sheets?.[v] && !shots.traces?.[v] && !shots.reading?.[v]),
  );
  /** What Generate traces: looked at, scalable and with no outline yet. */
  const ready = $derived(waiting.filter((v) => shots.sheets![v].seen && hasScale(shots.sheets![v])));
  const why = $derived.by(() => {
    const unseen = waiting.filter((v) => !shots.sheets![v].seen).length;
    const unmeasured = waiting.length - ready.length - unseen;
    const left = [unseen && `${unseen} not opened yet`, unmeasured && `${unmeasured} with no caliper length`]
      .filter(Boolean)
      .join(', ');
    if (left) return `${ready.length ? 'Skipping' : 'Nothing to generate yet:'} ${left}.`;
    if (ready.length || shots.reading) return '';
    return 'Every photo has its outline. Regenerate redoes one.';
  });

  const urls = $derived(
    Object.fromEntries(Object.entries(shots.files).map(([v, f]) => [v, URL.createObjectURL(f)])),
  );
  $effect(() => {
    const made = Object.values(urls);
    return () => made.forEach((url) => URL.revokeObjectURL(url));
  });

  const depth = $derived.by(() => {
    const unread = (shots.files.left || shots.files.right) && !shots.reading;
    if (!shots.side) return unread ? 'Trace a side photo to set the depth.' : '';
    if (outline.length < 3) return 'Side photo read. It sets the depth when the bin is made.';
    const p = sideDepth(shots, outline);
    const thick = p.stations.map((s) => s.thickness_mm);
    const text = `The side photo gives ${Math.min(...thick)} to ${Math.max(...thick)} mm of depth.`;
    if (Math.abs(p.sideLength - p.toolLength) <= p.toolLength * 0.1) return text;
    return `${text} It measures ${Math.round(p.sideLength)} mm long and the outline ${Math.round(p.toolLength)} mm, so check it.`;
  });

  /** A map without one view, unset once empty. */
  function omit<T>(map: Record<string, T> | undefined, view: string) {
    const rest = { ...map };
    delete rest[view];
    return Object.keys(rest).length ? rest : undefined;
  }

  /** Drop what was read from a view's photo, before it is replaced or removed. */
  const forget = (s: ToolShots, view: string): ToolShots => ({
    ...s,
    sheets: omit(s.sheets, view),
    traces: omit(s.traces, view),
    reading: omit(s.reading, view),
    errors: omit(s.errors, view),
    turns: omit(s.turns, view),
    tops: omit(s.tops, view),
    ...(view === s.sideView ? { side: undefined, sideView: undefined } : {}),
  });

  /** The photo whose trash can was pressed once: a second press within a few seconds deletes. */
  let armed = $state('');
  let disarm: ReturnType<typeof setTimeout> | undefined;
  $effect(() => () => clearTimeout(disarm));

  function bin(view: string) {
    clearTimeout(disarm);
    if (armed === view) {
      armed = '';
      remove(view);
      return;
    }
    armed = view;
    disarm = setTimeout(() => (armed = ''), 3000);
  }

  function add(view: string, input: HTMLInputElement) {
    const file = input.files?.[0];
    input.value = '';
    if (!file) return;
    armed = '';
    onshots((s) => ({ ...forget(s, view), files: { ...s.files, [view]: file } }));
    void upload(view, file);
  }

  function remove(view: string) {
    onshots((s) => ({ ...forget(s, view), files: omit(s.files, view) ?? {} }));
  }

  /** Change a view's state, unless its photo was removed or replaced: then stop working on it. */
  function settle(view: string, file: File, change: (s: ToolShots) => Partial<ToolShots>) {
    if (shots.files[view] !== file) return false;
    onshots((s) => ({ ...s, ...change(s) }));
    return true;
  }

  const step = (view: string, file: File, text: string) =>
    settle(view, file, (s) => ({ reading: { ...s.reading, [view]: text }, errors: omit(s.errors, view) }));

  const fail = (view: string, file: File, e: unknown) =>
    settle(view, file, (s) => ({
      reading: omit(s.reading, view),
      errors: { ...s.errors, [view]: e instanceof Error ? e.message : String(e) },
    }));

  /** Upload a photo and seed its scale points; nothing is scaled or traced yet. */
  async function upload(view: string, file: File) {
    step(view, file, 'Uploading…');
    try {
      const up = await uploadTrace(file);
      const { id, width, height, corners } = up.trace;
      const half = Math.min(width, height) * 0.25;
      const sheet: Sheet = {
        id,
        width,
        height,
        // no paper found: start on the caliper, as the front does
        mode: up.paper ? 'sheet' : 'reference',
        paper: up.paper ?? 'a4',
        corners: corners ? cornersFromPairs(corners) : insetQuad(width, height),
        start: { x: width / 2 - half, y: height / 2 },
        end: { x: width / 2 + half, y: height / 2 },
        mm: '',
      };
      settle(view, file, (s) => ({ reading: omit(s.reading, view), sheets: { ...s.sheets, [view]: sheet } }));
    } catch (e) {
      fail(view, file, e);
    }
  }

  /** Traces run one at a time, in the order asked, while other photos are worked on. */
  let queue = Promise.resolve();
  function trace(views: string[]) {
    for (const view of views) {
      const file = shots.files[view];
      if (step(view, file, 'Queued')) queue = queue.then(() => traceShot(view, file));
    }
  }

  /** Scale a photo by its paper or caliper points and trace it, as the front photo is. */
  async function traceShot(view: string, file: File) {
    if (!step(view, file, 'Scaling…')) return;
    const sheet = shots.sheets![view];
    try {
      const { id, start, end } = sheet;
      if (sheet.mode === 'reference') await setTraceReference(id, [start.x, start.y], [end.x, end.y], Number(sheet.mm));
      else await setTraceSheet(id, cornersToPairs(orderCorners(sheet.corners)), sheet.paper);
      // the model gives no percentage, so the step is all there is to show
      if (!step(view, file, 'Tracing…')) return;
      const traced = await tracePhoto(sheet.id, model);
      const i = largestOutline(traced.outlines);
      if (i === null) throw new Error(`No tool found in the ${view} photo.`);
      const side = view === 'left' || view === 'right' ? traced.outlines[i].points : null;
      settle(view, file, (s) => ({
        reading: omit(s.reading, view),
        traces: { ...s.traces, [view]: { id: sheet.id, traced } },
        // the side traced last sets the depth
        ...(side ? { side, sideView: view } : {}),
      }));
    } catch (e) {
      fail(view, file, e);
    }
  }
</script>

{#snippet card(slot: { view: string; name: string; hint: string })}
  <figure data-testid={`photo-${slot.view}`}>
    <label class={{ frame: true, empty: !urls[slot.view] }}>
      {#if urls[slot.view]}
        <img src={urls[slot.view]} alt={`${slot.name} of the tool`} />
      {:else}
        <span class="plus" aria-hidden="true">+</span>
      {/if}
      {#if shotState(shots, slot.view) === '!'}
        <span class="attention corner" role="status" title="Not opened yet: open it to check its points" aria-label="Needs a look">!</span>
      {:else if shotState(shots, slot.view)}
        <span class="state" role="status">
          {shotState(shots, slot.view)}
          {#if shots.reading?.[slot.view]}
            <progress aria-label={`Working on the ${slot.name} photo`}></progress>
          {/if}
        </span>
      {/if}
      <input
        type="file"
        accept="image/*"
        aria-label={`Upload the ${slot.name} photo`}
        onchange={(e) => add(slot.view, e.currentTarget)}
      />
    </label>
    {#if urls[slot.view]}
      <button
        type="button"
        class={['trash', armed === slot.view && 'armed']}
        aria-label={`${armed === slot.view ? 'Confirm deleting' : 'Delete'} the ${slot.name} photo`}
        title={armed === slot.view ? 'Press again to delete' : 'Delete'}
        onclick={() => bin(slot.view)}
      >
        <Icon name="trash" />
      </button>
    {/if}
    <figcaption>
      <strong>{slot.name}</strong>
      {#if shots.sheets?.[slot.view] && !shots.traces?.[slot.view] && !shots.reading?.[slot.view]}
        <button type="button" onclick={() => onshow(slot.view)}>Place points</button>
      {/if}
      {#if shots.traces?.[slot.view] && !shots.reading?.[slot.view]}
        <button type="button" onclick={() => trace([slot.view])}>Regenerate</button>
      {/if}
      {#if shots.errors?.[slot.view]}
        <span class="error" role="alert">{shots.errors[slot.view]}</span>
      {/if}
      <span>{slot.hint}</span>
    </figcaption>
  </figure>
{/snippet}

<p class="note">Front is the photo you're tracing. More photos are optional; pick one beside the photo to check its points.</p>
<div class="cards">
  {#each SIDES as slot (slot.view)}
    {@render card(slot)}
  {/each}
</div>
{#if depth}
  <p class="note" role="status" data-testid="photo-note">{depth}</p>
{/if}
<details>
  <summary class="advanced">More angles (advanced)</summary>
  <div class="cards">
    {#each MORE as slot (slot.view)}
      {@render card(slot)}
    {/each}
  </div>
</details>

{#if Object.keys(shots.files).length > 0}
  <button type="button" disabled={ready.length === 0} onclick={() => trace(ready)} data-testid="generate-sides">
    Generate outlines{ready.length ? ` (${ready.length})` : ''}
  </button>
  {#if why}
    <p class="note" data-testid="generate-why">{why}</p>
  {/if}
{/if}

<style>
  .error {
    width: 100%;
    color: var(--error, #e5534b);
  }
  .cards {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0.5rem;
    margin: 0.4rem 0;
  }
  figure {
    position: relative;
    margin: 0;
  }
  .trash {
    position: absolute;
    top: 0.3rem;
    right: 0.3rem;
    display: grid;
    place-items: center;
    padding: 0.25rem;
    color: var(--danger);
    border-color: var(--danger);
    background: var(--elevated);
  }
  .trash.armed :global(svg) {
    fill: currentColor;
  }
  .frame {
    position: relative;
    display: grid;
    place-items: center;
    height: 9rem;
    overflow: hidden;
    border: 1px solid var(--line-2);
    border-radius: var(--radius);
    background: var(--elevated);
    cursor: pointer;
  }
  .frame.empty {
    border-style: dashed;
  }
  .frame:focus-within,
  .frame:hover {
    border-color: var(--accent);
  }
  /* Taken out of the grid, so a tall photo cannot grow its row and be cut off. */
  img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: contain;
  }
  .corner {
    position: absolute;
    top: 0.3rem;
    left: 0.3rem;
  }
  .state {
    position: absolute;
    inset: auto 0 0;
    display: grid;
    gap: 0.2rem;
    padding: 0.3rem 0.5rem;
    background: var(--elevated);
    font-size: var(--text-xs);
  }
  .plus {
    color: var(--muted);
    font-size: 1.5rem;
  }
  /* The frame is the button: the input stays focusable but unseen. */
  .frame input {
    position: absolute;
    opacity: 0;
    width: 1px;
    height: 1px;
  }
  figcaption {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 0.2rem;
    margin-top: 0.25rem;
    font-size: var(--text-xs);
  }
  figcaption span {
    width: 100%;
    color: var(--muted);
  }
  summary {
    font-size: var(--text-xs);
  }
  .note {
    color: var(--muted);
    font-size: var(--text-xs);
  }
</style>
