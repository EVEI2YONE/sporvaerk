<script lang="ts">
  import { setTraceSheet, tracePhoto, uploadTrace, type Point } from '../lib/api';
  import { profileFromSide, type ToolShots } from '../lib/sideProfile';
  import { largestOutline } from '../lib/trace';

  /** The extra photos of a tool being traced. They are held until the tool is saved and each is
   *  traced to be checked in the left pane; a side photo's outline sets the depth along the
   *  length, and the other angles are only kept with the tool. */
  let {
    shots,
    outline,
    model,
    onshots,
  }: {
    shots: ToolShots;
    /** The traced outline, empty until there is one. */
    outline: Point[];
    model: string;
    onshots: (change: (s: ToolShots) => ToolShots) => void;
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

  let note = $state('');

  const urls = $derived(
    Object.fromEntries(Object.entries(shots.files).map(([v, f]) => [v, URL.createObjectURL(f)])),
  );
  $effect(() => {
    const made = Object.values(urls);
    return () => made.forEach((url) => URL.revokeObjectURL(url));
  });

  const depth = $derived.by(() => {
    if (!shots.side) return '';
    if (outline.length < 3) return 'Side photo read. It sets the depth when the bin is made.';
    const p = profileFromSide(shots.side, outline, shots.flip);
    const thick = p.stations.map((s) => s.thickness_mm);
    const text = `The side photo gives ${Math.min(...thick)} to ${Math.max(...thick)} mm of depth.`;
    if (Math.abs(p.sideLength - p.toolLength) <= p.toolLength * 0.1) return text;
    return `${text} It measures ${Math.round(p.sideLength)} mm long and the outline ${Math.round(p.toolLength)} mm, so check it.`;
  });

  function add(view: string, input: HTMLInputElement) {
    const file = input.files?.[0];
    input.value = '';
    if (!file) return;
    note = '';
    const sets = view === 'left' || view === 'right';
    onshots((s) => ({
      ...s,
      files: { ...s.files, [view]: file },
      traces: without(s.traces, view),
      ...(sets ? { side: undefined, sideView: view } : {}),
      reading: true,
    }));
    void readSide(view, file);
  }

  function remove(view: string) {
    note = '';
    onshots((s) => {
      const files = { ...s.files };
      delete files[view];
      const traces = without(s.traces, view);
      return view === s.sideView ? { files, traces } : { ...s, files, traces };
    });
  }

  const without = (traces: ToolShots['traces'], view: string) => {
    const rest = { ...traces };
    delete rest[view];
    return rest;
  };

  /** Trace a photo on its sheet, as the front photo is traced. */
  async function readSide(view: string, file: File) {
    let side: Point[] | undefined;
    let trace: NonNullable<ToolShots['traces']>[string] | undefined;
    try {
      const up = await uploadTrace(file);
      const corners = up.trace.corners;
      if (!corners) throw new Error(`No sheet found in the ${view} photo. Show all four corners.`);
      await setTraceSheet(up.trace.id, corners, up.paper ?? 'a4');
      const traced = await tracePhoto(up.trace.id, model);
      const i = largestOutline(traced.outlines);
      if (i === null) throw new Error(`No tool found in the ${view} photo.`);
      side = traced.outlines[i].points;
      trace = { id: up.trace.id, traced };
    } catch (e) {
      note = e instanceof Error ? e.message : String(e);
    }
    // a photo removed or replaced since no longer counts
    const sets = view === 'left' || view === 'right';
    onshots((s) =>
      s.files[view] === file
        ? {
            ...s,
            reading: false,
            traces: trace ? { ...s.traces, [view]: trace } : s.traces,
            ...(sets ? { side, flip: false } : {}),
          }
        : s,
    );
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
      <input
        type="file"
        accept="image/*"
        aria-label={`Upload the ${slot.name} photo`}
        disabled={shots.reading}
        onchange={(e) => add(slot.view, e.currentTarget)}
      />
    </label>
    <figcaption>
      <strong>{slot.name}</strong>
      {#if urls[slot.view]}
        <button type="button" disabled={shots.reading} onclick={() => remove(slot.view)}>Remove</button>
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
{#if shots.reading || note || depth}
  <p class="note" role="status" data-testid="photo-note">
    {shots.reading ? 'Tracing the photo…' : note || depth}
  </p>
{/if}
{#if shots.side}
  <label class="note">
    <input
      type="checkbox"
      checked={shots.flip}
      onchange={(e) => {
        const flip = e.currentTarget.checked;
        onshots((s) => ({ ...s, flip }));
      }}
    />
    Swap ends (the side photo points the other way)
  </label>
{/if}
<details>
  <summary class="advanced">More angles (advanced)</summary>
  <div class="cards">
    {#each MORE as slot (slot.view)}
      {@render card(slot)}
    {/each}
  </div>
</details>

<style>
  .cards {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0.5rem;
    margin: 0.4rem 0;
  }
  figure {
    margin: 0;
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
  img {
    width: 100%;
    height: 100%;
    object-fit: contain;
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
