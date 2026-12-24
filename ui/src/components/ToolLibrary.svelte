<script lang="ts">
  import { createTool, type Tool } from '../lib/api';

  let { tools, selectedId, onselect, oncreated }: {
    tools: Tool[];
    selectedId: number | null;
    onselect: (id: number) => void;
    oncreated: (tool: Tool) => void;
  } = $props();

  let name = $state('');
  let thickness = $state('');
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
      const tool = await createTool(trimmed, thicknessMm);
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
</style>
