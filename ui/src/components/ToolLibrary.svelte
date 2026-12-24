<script lang="ts">
  import { createTool, type Point, type Tool } from '../lib/api';
  import samples from '../lib/samples.json';

  /** The real traced outlines shipped as fixtures (legacy traces, mm in the tool's frame). */
  const sampleOutlines = samples as { name: string; bbox_mm: [number, number]; points: Point[] }[];

  let { tools, selectedId, onselect, oncreated }: {
    tools: Tool[];
    selectedId: number | null;
    onselect: (id: number) => void;
    oncreated: (tool: Tool) => void;
  } = $props();

  let name = $state('');
  let thickness = $state('');
  let sample = $state<string>('');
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
      name = '';
      thickness = '';
      error = null;
      oncreated(tool);
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      busy = false;
    }
  }
</script>

<section class="library">
  <ul>
    {#each tools as tool (tool.id)}
      <li>
        <button
          class={tool.id === selectedId ? 'active' : ''}
          onclick={() => onselect(tool.id)}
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

  <form onsubmit={add}>
    <h2>Add a tool</h2>
    <label for="tool-name">Name</label>
    <input id="tool-name" bind:value={name} placeholder="Bahco 2101G-160" />
    <label for="tool-thickness">Thickness (mm, optional)</label>
    <input id="tool-thickness" bind:value={thickness} placeholder="20" inputmode="decimal" />
    <label class="check"><input type="checkbox" bind:checked={useSample} data-testid="use-sample" /> use a sample outline</label>
    {#if useSample}
      <label for="sample">Sample outline</label>
      <select id="sample" bind:value={sample} data-testid="sample-select">
        <option value="">— pick one —</option>
        {#each sampleOutlines as s (s.name)}
          <option value={s.name}>{s.name} ({s.bbox_mm[0]} × {s.bbox_mm[1]} mm)</option>
        {/each}
      </select>
    {/if}
    <button type="submit" disabled={busy}>{busy ? 'Saving…' : 'Add tool'}</button>
    {#if error}
      <p class="error" role="alert">{error}</p>
    {/if}
  </form>
</section>

<style>
  ul {
    list-style: none;
    padding: 0;
    margin: 0 0 1rem;
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
  }
  li button {
    width: 100%;
    display: flex;
    justify-content: space-between;
    text-align: left;
    gap: 0.5rem;
  }
  .active {
    border-color: var(--accent);
  }
  .muted {
    color: var(--muted);
  }
  form {
    border-top: 1px solid var(--line);
    padding-top: 0.75rem;
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }
  h2 {
    font-size: 0.9rem;
    margin: 0;
    color: var(--muted);
    font-weight: 500;
  }
  .error {
    color: var(--danger);
    margin: 0;
  }
  .check {
    display: flex;
    align-items: center;
    gap: 0.35rem;
    color: var(--text);
  }
  .check input {
    width: auto;
  }
  select {
    background: var(--bg);
    color: var(--text);
    border: 1px solid var(--line);
    border-radius: 6px;
    padding: 0.35rem 0.5rem;
    font: inherit;
  }
</style>
