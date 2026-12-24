<script lang="ts">
  import { setThicknessProfile, type Tool } from '../lib/api';
  import { formatDepths, parseStations } from '../lib/stations';

  let { tool, onupdated }: { tool: Tool; onupdated: (tool: Tool) => void } = $props();

  let stationsText = $state('');
  let step = $state('0.1');
  let error = $state<string | null>(null);
  let depths = $state<string | null>(null);
  let busy = $state(false);

  // When a different tool is selected, show its stored stations and clear the last result.
  $effect(() => {
    stationsText = tool.stations.map((s) => `${s.u} ${s.thickness_mm}`).join('\n');
    depths = null;
    error = null;
  });

  async function save(event: SubmitEvent) {
    event.preventDefault();
    let stations;
    try {
      stations = parseStations(stationsText);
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
      const res = await setThicknessProfile(tool.id, stations, stepMm);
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
  <p class="muted">
    measured thickness: {tool.thickness_mm === null ? 'not set' : `${tool.thickness_mm} mm`}
  </p>

  <form onsubmit={save}>
    <h3>Thickness profile</h3>
    <label for="stations">Stations — one "u thickness" per line (mm along the axis)</label>
    <textarea
      id="stations"
      rows="5"
      bind:value={stationsText}
      placeholder="0 33&#10;50 13"
      data-testid="stations-input"
    ></textarea>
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
  .muted {
    color: var(--muted);
    margin: 0 0 0.75rem;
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
