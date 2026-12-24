<script lang="ts">
  import { onMount } from 'svelte';
  import { listTools, type Tool } from './lib/api';
  import ToolLibrary from './components/ToolLibrary.svelte';
  import ToolDetail from './components/ToolDetail.svelte';
  import BinPanel from './components/BinPanel.svelte';

  let tools = $state<Tool[]>([]);
  let selectedId = $state<number | null>(null);
  let error = $state<string | null>(null);

  let selected = $derived(tools.find((t) => t.id === selectedId) ?? null);

  async function refresh() {
    try {
      tools = await listTools();
      error = null;
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    }
  }

  onMount(refresh);

  function upsert(tool: Tool) {
    const i = tools.findIndex((t) => t.id === tool.id);
    if (i >= 0) tools[i] = tool;
    else tools = [...tools, tool];
  }
</script>

<header>
  <h1>sporvaerk</h1>
  <span class="muted">tool library</span>
</header>

{#if error}
  <p class="error" role="alert">{error}</p>
{/if}

<main>
  <ToolLibrary {tools} {selectedId} onselect={(id) => (selectedId = id)} oncreated={(t) => { upsert(t); selectedId = t.id; }} />
  {#if selected}
    <div class="stack">
      <ToolDetail tool={selected} onupdated={upsert} />
      {#key selected.id}
        <BinPanel tool={selected} onupdated={upsert} />
      {/key}
    </div>
  {:else}
    <section class="detail muted">Select a tool, or add one.</section>
  {/if}
</main>

<style>
  header {
    display: flex;
    align-items: baseline;
    gap: 0.75rem;
    padding: 0.75rem 1rem;
    border-bottom: 1px solid var(--line);
  }
  h1 {
    font-size: 1.05rem;
    margin: 0;
  }
  .muted {
    color: var(--muted);
  }
  .error {
    color: var(--danger);
    margin: 0.75rem 1rem;
  }
  main {
    display: grid;
    grid-template-columns: minmax(240px, 320px) 1fr;
    gap: 1rem;
    padding: 1rem;
    align-items: start;
  }
  .stack {
    display: flex;
    flex-direction: column;
    gap: 1rem;
    min-width: 0;
  }
  .detail {
    padding: 1rem;
    border: 1px dashed var(--line);
    border-radius: 8px;
  }
  @media (max-width: 700px) {
    main {
      grid-template-columns: 1fr;
    }
  }
</style>
