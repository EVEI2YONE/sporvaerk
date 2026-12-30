<script lang="ts">
  import { setThicknessProfile, type Tool } from '../lib/api';
  import { formatDepths } from '../lib/stations';

  let { tool, onsaved }: { tool: Tool; onsaved: (tool: Tool) => void } = $props();

  // The axis the stations run along: the stored one, else the outline's longer side.
  const axis = $derived.by(() => {
    if (tool.stations.length > 0 && tool.profile_axis_deg != null) return tool.profile_axis_deg;
    const xs = tool.outline.map((p) => p.x);
    const ys = tool.outline.map((p) => p.y);
    return Math.max(...ys) - Math.min(...ys) >= Math.max(...xs) - Math.min(...xs) ? 90 : 0;
  });
  // Stations are stored in mm along the axis and typed as percent of the outline's length.
  const extent = $derived.by(() => {
    const a = (axis * Math.PI) / 180;
    const us = tool.outline.map((p) => p.x * Math.cos(a) + p.y * Math.sin(a));
    return { lo: Math.min(...us), span: Math.max(...us) - Math.min(...us) || 1 };
  });

  let rows = $state<{ at: number; mm: number }[]>([]);
  let step = $state(0.1);
  let note = $state('');

  // Another tool (or a saved profile coming back) refills the form.
  $effect(() => {
    rows = tool.stations.map((s) => ({
      at: Math.round(((s.u - extent.lo) / extent.span) * 100),
      mm: s.thickness_mm,
    }));
    step = tool.profile_step_mm ?? 0.1;
  });

  async function save() {
    if (rows.some((r) => !(r.mm > 0) || !(r.at >= 0 && r.at <= 100))) {
      note = 'each station takes a position from 0 to 100 and a thickness above 0';
      return;
    }
    const stations = rows.map((r) => ({
      u: extent.lo + (r.at / 100) * extent.span,
      thickness_mm: r.mm,
    }));
    try {
      const res = await setThicknessProfile(tool.id, stations, step || 0.1, axis);
      note = res.depths.length > 0 ? `cuts ${formatDepths(res.depths)}` : 'profile removed';
      onsaved(res.tool);
    } catch (e) {
      note = e instanceof Error ? e.message : String(e);
    }
  }
</script>

<details class="adv">
  <summary>Edit stations</summary>
  <p class="muted">
    A station is the tool's thickness at one place: 0 % is the {axis === 90 ? 'top' : 'left'} end.
  </p>
  {#each rows as r, i (i)}
    <div class="row">
      <label>At (%) <input type="number" min="0" max="100" bind:value={r.at} data-testid="station-at" /></label>
      <label>Thickness (mm) <input type="number" min="0.1" step="0.1" bind:value={r.mm} data-testid="station-mm" /></label>
      <button type="button" class="ghost" onclick={() => rows.splice(i, 1)}>Remove</button>
    </div>
  {/each}
  <div class="row">
    <button type="button" onclick={() => rows.push({ at: rows.length ? 100 : 0, mm: tool.thickness_mm ?? 10 })} data-testid="station-add">
      + Add station
    </button>
    <label>Depth step (mm) <input type="number" min="0.1" step="0.1" bind:value={step} data-testid="station-step" /></label>
    <button type="button" onclick={save} data-testid="station-save">Save profile</button>
  </div>
  {#if note}<p class="muted" role="status" data-testid="station-note">{note}</p>{/if}
</details>

<style>
  .adv {
    font-size: var(--text-xs);
  }
  summary {
    cursor: pointer;
    color: var(--muted);
  }
  .muted {
    color: var(--muted);
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--space-2);
    margin-bottom: var(--space-2);
  }
  label {
    margin: 0;
    font-size: var(--text-xs);
  }
  input {
    display: block;
    width: 6rem;
  }
</style>
