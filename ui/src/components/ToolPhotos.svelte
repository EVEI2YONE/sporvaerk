<script lang="ts">
  import {
    deleteToolPhoto,
    listToolPhotos,
    putToolPhoto,
    setThicknessProfile,
    setTraceSheet,
    toolPhotoUrl,
    tracePhoto,
    uploadTrace,
    type Point,
    type Tool,
  } from '../lib/api';
  import { profileFromSide } from '../lib/sideProfile';
  import { largestOutline } from '../lib/trace';
  import ToolThumb from './ToolThumb.svelte';

  /** A tool's photos by side. The outline (front) shapes the pocket and a side photo sets its
   *  depth along the length; the other angles are only kept with the tool. */
  let { tool, onsaved }: { tool: Tool; onsaved: (tool: Tool) => void } = $props();

  const MAIN = [
    { view: 'front', name: 'Front', hint: 'From above. Your outline is the shape.' },
    { view: 'left', name: 'Side', hint: 'Lying on its side. Sets the depth.' },
  ];
  const MORE = [
    { view: 'right', name: 'Right side', hint: 'Also sets the depth.' },
    { view: 'back', name: 'Back', hint: 'Kept for reference.' },
    { view: 'top', name: 'Top end', hint: 'Kept for reference.' },
    { view: 'bottom', name: 'Bottom end', hint: 'Kept for reference.' },
  ];

  let saved = $state<string[]>([]);
  /** A new upload under the same address must be fetched again. */
  let version = $state(0);
  let working = $state<string | null>(null);
  let note = $state('');
  /** The last side outline traced here, so its ends can be swapped. */
  let side = $state<Point[] | null>(null);
  let flipped = $state(false);

  $effect(() => {
    listToolPhotos(tool.id).then(
      (views) => (saved = views),
      (e) => (note = message(e)),
    );
  });

  function message(e: unknown): string {
    return e instanceof Error ? e.message : String(e);
  }

  async function run(view: string, task: () => Promise<void>) {
    if (working) return;
    working = view;
    note = '';
    try {
      await task();
    } catch (e) {
      note = message(e);
    } finally {
      working = null;
    }
  }

  function add(view: string, input: HTMLInputElement) {
    const file = input.files?.[0];
    input.value = '';
    if (!file) return;
    void run(view, async () => {
      await putToolPhoto(tool.id, view, file);
      saved = [...saved.filter((v) => v !== view), view];
      version += 1;
      if (view === 'left' || view === 'right') await readDepth(file);
    });
  }

  function remove(view: string) {
    void run(view, async () => {
      await deleteToolPhoto(tool.id, view);
      saved = saved.filter((v) => v !== view);
    });
  }

  /** Trace the side photo on its sheet, as a front photo is traced, and take the depth. */
  async function readDepth(file: File) {
    const up = await uploadTrace(file);
    const corners = up.trace.corners;
    if (!corners) {
      throw new Error('Photo kept, depth unchanged: no sheet found. Show all four corners.');
    }
    await setTraceSheet(up.trace.id, corners, up.paper ?? 'a4');
    const { outlines } = await tracePhoto(up.trace.id);
    const i = largestOutline(outlines);
    if (i === null) throw new Error('Photo kept, depth unchanged: no tool found on the sheet.');
    side = outlines[i].points;
    flipped = false;
    await applyDepth(side, false);
  }

  async function applyDepth(points: Point[], flip: boolean) {
    const p = profileFromSide(points, tool.outline, flip);
    const step = tool.profile_step_mm ?? 0.1;
    const res = await setThicknessProfile(tool.id, p.stations, step, p.axisDeg);
    onsaved(res.tool);
    const thick = p.stations.map((s) => s.thickness_mm);
    note = `Depth set from the side photo, ${Math.min(...thick)} to ${Math.max(...thick)} mm thick.`;
    if (Math.abs(p.sideLength - p.toolLength) > p.toolLength * 0.1) {
      note += ` It measures ${Math.round(p.sideLength)} mm long and the outline ${Math.round(p.toolLength)} mm, so check it.`;
    }
  }

  function flip() {
    const points = side;
    if (!points) return;
    void run('left', async () => {
      await applyDepth(points, !flipped);
      flipped = !flipped;
    });
  }
</script>

{#snippet card(slot: { view: string; name: string; hint: string })}
  <figure data-testid={`photo-${slot.view}`}>
    <label class={{ frame: true, empty: !saved.includes(slot.view) }}>
      {#if saved.includes(slot.view)}
        <img src={`${toolPhotoUrl(tool.id, slot.view)}?v=${version}`} alt={`${slot.name} of ${tool.name}`} />
      {:else if slot.view === 'front'}
        <ToolThumb points={tool.outline} strokePx={1.1} />
      {:else}
        <span class="plus" aria-hidden="true">+</span>
      {/if}
      <input
        type="file"
        accept="image/*"
        aria-label={`Upload the ${slot.name} photo`}
        disabled={working !== null}
        onchange={(e) => add(slot.view, e.currentTarget)}
      />
    </label>
    <figcaption>
      <strong>{working === slot.view ? 'Working…' : slot.name}</strong>
      {#if saved.includes(slot.view)}
        <button type="button" disabled={working !== null} onclick={() => remove(slot.view)}>Remove</button>
      {/if}
      <span>{slot.hint}</span>
    </figcaption>
  </figure>
{/snippet}

<div class="cards">
  {#each MAIN as slot (slot.view)}
    {@render card(slot)}
  {/each}
</div>
{#if note}
  <p class="note" role="status" data-testid="photo-note">{note}</p>
{/if}
{#if side}
  <button type="button" disabled={working !== null} onclick={flip}>Flip ends</button>
{/if}
<details>
  <summary>More angles (advanced)</summary>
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
    height: 5.5rem;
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
    object-fit: cover;
  }
  .plus {
    color: var(--muted);
    font-size: 1.5rem;
  }
  /* The frame is the button: the input stays focusable but unseen. */
  input {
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
  .note,
  summary {
    color: var(--muted);
    font-size: var(--text-xs);
  }
</style>
