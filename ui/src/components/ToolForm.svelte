<script lang="ts">
  import { createTool, type Point, type Tool } from '../lib/api';
  import samples from '../lib/samples.json';

  /** The real traced outlines shipped as fixtures (mm in the tool's frame). */
  const sampleOutlines = samples as { name: string; bbox_mm: [number, number]; points: Point[] }[];

  let { oncreated, oncancel }: { oncreated: (tool: Tool) => void; oncancel: () => void } = $props();

  let name = $state('');
  let thickness = $state('');
  let sample = $state('');
  let useSample = $state(false);
  let error = $state<string | null>(null);
  let busy = $state(false);

  async function add(event: SubmitEvent) {
    event.preventDefault();
    const trimmed = name.trim();
    if (trimmed === '') {
      error = 'a name is required';
      return;
    }
    const thicknessMm = thickness.trim() === '' ? null : Number(thickness);
    if (thicknessMm !== null && !Number.isFinite(thicknessMm)) {
      error = 'thickness must be a number';
      return;
    }
    busy = true;
    try {
      const chosen = sampleOutlines.find((s) => s.name === sample);
      const outline = useSample && chosen ? chosen.points : [];
      const tool = await createTool(trimmed, thicknessMm, outline);
      error = null;
      oncreated(tool);
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      busy = false;
    }
  }
</script>

<form class="add-tool" onsubmit={add} data-testid="add-tool-form">
  <h3>Add a tool by hand</h3>
  <div class="pair">
    <div>
      <label for="tool-name">Name</label>
      <input id="tool-name" bind:value={name} placeholder="Bahco 2101G-160" data-testid="tool-name" />
    </div>
    <div>
      <label for="tool-thickness">Thickness (mm, optional)</label>
      <input
        id="tool-thickness"
        bind:value={thickness}
        placeholder="20"
        inputmode="decimal"
        data-testid="tool-thickness"
      />
    </div>
  </div>
  <label class="check">
    <input type="checkbox" bind:checked={useSample} data-testid="use-sample" /> use a sample outline
  </label>
  {#if useSample}
    <label for="sample">Sample outline</label>
    <select id="sample" bind:value={sample} data-testid="sample-select">
      <option value="">— pick one —</option>
      {#each sampleOutlines as s (s.name)}
        <option value={s.name}>{s.name} ({s.bbox_mm[0]} × {s.bbox_mm[1]} mm)</option>
      {/each}
    </select>
  {/if}
  {#if error}
    <p class="error" role="alert">{error}</p>
  {/if}
  <div class="actions">
    <button type="submit" class="primary" disabled={busy} data-testid="add-tool-submit">
      {busy ? 'Saving…' : 'Add tool'}
    </button>
    <button type="button" onclick={oncancel}>Cancel</button>
  </div>
</form>

<style>
  .add-tool {
    display: flex;
    flex-direction: column;
    gap: 0.55rem;
    max-width: 520px;
    padding: 0.75rem 0.85rem;
    border: 1px solid var(--glass-b);
    border-radius: var(--radius);
    background: var(--glass);
  }
  h3 {
    margin: 0;
    font-size: 0.82rem;
    font-weight: 600;
    color: var(--muted);
  }
  .pair {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0.6rem;
  }
  .check {
    display: flex;
    align-items: center;
    gap: 0.4rem;
    color: var(--text);
    margin: 0;
  }
  .check input {
    width: auto;
    accent-color: var(--accent);
  }
  .actions {
    display: flex;
    gap: 0.5rem;
  }
  .primary:not(:disabled) {
    background: var(--accent);
    border-color: var(--accent);
    color: #fff;
    font-weight: 600;
  }
  .error {
    color: var(--danger);
    margin: 0;
  }
</style>
