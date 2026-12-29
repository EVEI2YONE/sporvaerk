<script lang="ts">
  import { untrack } from 'svelte';
  import { setThicknessProfile, type Tool } from '../lib/api';
  import { formatDepths, parseAxis, parseStations } from '../lib/stations';

  let { tool, onupdated }: { tool: Tool; onupdated: (tool: Tool) => void } = $props();

  // Seeded once: the parent re-creates this form for another tool ({#key}), and seeding on
  // every change of `tool` wiped the depths the save had just answered.
  let stationsText = $state(untrack(() => tool.stations.map((s) => `${s.u} ${s.thickness_mm}`).join('\n')));
  let step = $state(untrack(() => String(tool.profile_step_mm ?? 0.1)));
  let axis = $state(untrack(() => String(tool.profile_axis_deg ?? 0)));
  let error = $state<string | null>(null);
  let depths = $state<string | null>(null);
  let busy = $state(false);


  async function save(event: SubmitEvent) {
    event.preventDefault();
    let stations, axisDeg;
    try {
      stations = parseStations(stationsText);
      axisDeg = parseAxis(axis);
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
      return;
    }
    const stepMm = Number(step);
    if (!Number.isFinite(stepMm) || stepMm < 0) {
      error = 'step must be a non-negative number';
      return;
    }
    busy = true;
    try {
      const res = await setThicknessProfile(tool.id, stations, stepMm, axisDeg);
      onupdated(res.tool);
      depths = formatDepths(res.depths);
      error = null;
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      busy = false;
    }
  }
</script>

<section class="detail">
  <h2>{tool.name}</h2>

  <form onsubmit={save}>
    <h3>Depth that follows the tool's thickness</h3>
    <label for="stations">One "position thickness" per line, in mm along the tool</label>
    <textarea
      id="stations"
      rows="5"
      bind:value={stationsText}
      placeholder="0 33&#10;50 13"
      data-testid="stations-input"
    ></textarea>
    <label for="axis">Direction of the positions, in degrees: 0 runs right, 90 runs down.</label>
    <input id="axis" bind:value={axis} inputmode="decimal" data-testid="axis-input" />
    <label for="step">Depth step (mm)</label>
    <input id="step" bind:value={step} inputmode="decimal" data-testid="step-input" />
    <button type="submit" disabled={busy}>{busy ? 'Saving…' : 'Save profile'}</button>
  </form>

  {#if error}
    <p class="error" role="alert">{error}</p>
  {/if}
  {#if depths}
    <p class="depths" data-testid="depths">Pocket depths: {depths}</p>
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
  form {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
    max-width: 420px;
  }
  textarea {
    font-family: ui-monospace, monospace;
    resize: vertical;
  }
  .error {
    color: var(--danger);
  }
  .depths {
    color: var(--accent);
    font-variant-numeric: tabular-nums;
  }
</style>
