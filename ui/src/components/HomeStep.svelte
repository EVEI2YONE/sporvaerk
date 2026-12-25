<script lang="ts">
  import type { Tool } from '../lib/api';
  import { STAGES, filterTools, stageIndex, toolCardMeta, type Stage } from '../lib/home';
  import ToolThumb from './ToolThumb.svelte';
  import ToolForm from './ToolForm.svelte';

  let {
    tools,
    busy,
    error,
    stage,
    onfile,
    onopen,
    oncreated,
  }: {
    tools: Tool[];
    busy: boolean;
    error: string | null;
    stage: Stage;
    onfile: (file: File) => void;
    onopen: (id: number) => void;
    oncreated: (tool: Tool) => void;
  } = $props();

  let over = $state(false);
  let inputEl = $state<HTMLInputElement | undefined>();
  let query = $state('');
  let sort = $state<'recent' | 'name'>('recent');
  let adding = $state(false);

  const running = $derived(stage !== 'idle' && stage !== 'done');
  const current = $derived(stageIndex(stage));
  const visible = $derived.by(() => {
    const list = filterTools(tools, query);
    return sort === 'name' ? [...list].sort((a, b) => a.name.localeCompare(b.name)) : list;
  });

  function pick(event: Event) {
    const input = event.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    if (file) onfile(file);
    input.value = '';
  }

  function drop(event: DragEvent) {
    event.preventDefault();
    over = false;
    const file = event.dataTransfer?.files?.[0];
    if (file && file.type.startsWith('image/')) onfile(file);
  }
</script>

<div class="home">
  <header class="bar">
    <div class="brand">
      <span class="mark" aria-hidden="true">◈</span>
      <span class="name">sporvaerk</span>
      <span class="tag">tool storage pipeline</span>
    </div>
  </header>

  <main class="inner">
    <section
      class="uploader {over ? 'over' : ''} {busy ? 'busy' : ''}"
      aria-label="Upload a photo"
      ondragover={(e) => {
        e.preventDefault();
        over = true;
      }}
      ondragleave={() => (over = false)}
      ondrop={drop}
      data-testid="photo-drop"
    >
      <input
        bind:this={inputEl}
        type="file"
        accept="image/*"
        onchange={pick}
        data-testid="photo-input"
        hidden
      />
      <div class="art" aria-hidden="true">
        <svg viewBox="0 0 280 170">
          <defs>
            <linearGradient id="scan" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0" stop-color="#3b9ece" stop-opacity="0" />
              <stop offset="0.5" stop-color="#3b9ece" stop-opacity="0.25" />
              <stop offset="1" stop-color="#3b9ece" stop-opacity="0" />
            </linearGradient>
          </defs>
          <rect width="280" height="170" rx="8" fill="#0f1218" />
          <g transform="rotate(-3,140,88)">
            <rect x="44" y="22" width="192" height="136" rx="2" fill="#e8ebea" />
            <rect x="54" y="32" width="172" height="116" rx="1" fill="none" stroke="#c3c9c6" stroke-width="0.6" stroke-dasharray="2 3" />
          </g>
          <g transform="translate(140,82) scale(0.225) translate(-400,-390)">
            <path
              d="M400 60 L418 150 L440 230 L470 300 L520 330 L545 420 L560 560 L545 700 L505 720 L480 560 L455 420 L430 380 L400 390 L370 380 L345 420 L320 560 L295 720 L255 700 L240 560 L255 420 L280 330 L330 300 L360 230 L382 150 Z"
              fill="#3a4453"
            />
            <path
              d="M400 60 L418 150 L440 230 L470 300 L520 330 L545 420 L560 560 L545 700 L505 720 L480 560 L455 420 L430 380 L400 390 L370 380 L345 420 L320 560 L295 720 L255 700 L240 560 L255 420 L280 330 L330 300 L360 230 L382 150 Z"
              fill="none"
              stroke="#3b9ece"
              stroke-width="18"
              stroke-linejoin="round"
            />
          </g>
          <rect class="scan" x="0" y="56" width="280" height="58" fill="url(#scan)" />
        </svg>
      </div>

      <div class="copy">
        <h1>Drop a photo of your tools</h1>
        <p class="lead">
          Put the tools on a sheet of paper and take a photo straight down. The sheet is found,
          scaled and traced automatically — you only step in if something looks off.
        </p>
        <ul class="tips">
          <li>A4, Letter, A3 or Tabloid paper, all four corners in frame</li>
          <li>Tools may cross the paper's edge</li>
          <li>JPG or PNG, top-down</li>
        </ul>
        <div class="actions">
          <button
            type="button"
            class="primary big"
            onclick={() => inputEl?.click()}
            disabled={busy}
            data-testid="upload-button"
          >
            {busy ? 'Working…' : 'Upload photo'}
          </button>
          <button type="button" onclick={() => (adding = !adding)} data-testid="add-by-hand">
            Add a tool by hand
          </button>
        </div>

        {#if busy || stage !== 'idle'}
          <ol class="stages" data-testid="upload-stages">
            {#each STAGES as s, i (s.id)}
              <li
                class={i < current || stage === 'done' ? 'done' : i === current ? 'now' : ''}
                data-testid="stage-{s.id}"
              >
                <span class="dot"></span>
                <span class="label">{s.label}</span>
              </li>
            {/each}
          </ol>
        {/if}
        {#if error}
          <p class="error" role="alert">{error}</p>
        {/if}
      </div>
    </section>

    {#if adding}
      <ToolForm
        oncreated={(t) => {
          adding = false;
          oncreated(t);
        }}
        oncancel={() => (adding = false)}
      />
    {/if}

    <section class="tools">
      <div class="sec-head">
        <h2>Tools</h2>
        <span class="count">{tools.length}</span>
        <span class="grow"></span>
        {#if tools.length > 0}
          <input
            class="search"
            type="search"
            placeholder="Filter by name"
            bind:value={query}
            aria-label="Filter tools by name"
            data-testid="tool-filter"
          />
          <button type="button" onclick={() => (sort = sort === 'recent' ? 'name' : 'recent')} data-testid="tool-sort">
            {sort === 'name' ? 'A–Z' : 'Recent'}
          </button>
        {/if}
      </div>

      {#if tools.length === 0}
        <div class="empty">
          <p>No tools yet. Drop a photo above and the first one lands here in a few seconds.</p>
        </div>
      {:else if visible.length === 0}
        <div class="empty">
          <p>Nothing matches “{query}”.</p>
        </div>
      {:else}
        <ul class="cards">
          {#each visible as tool (tool.id)}
            <li>
              <button class="card" onclick={() => onopen(tool.id)} data-testid="tool-card">
                <span class="thumb"><ToolThumb points={tool.outline} /></span>
                <span class="body">
                  <span class="title">{tool.name}</span>
                  <span class="meta">{toolCardMeta(tool)}</span>
                </span>
              </button>
            </li>
          {/each}
        </ul>
      {/if}
    </section>
  </main>
</div>

<style>
  .home {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-height: 0;
  }
  .bar {
    height: 46px;
    display: flex;
    align-items: center;
    padding: 0 1rem;
    background: var(--panel);
    border-bottom: 1px solid var(--line);
  }
  .brand {
    display: flex;
    align-items: baseline;
    gap: 0.5rem;
  }
  .mark {
    color: var(--accent);
    font-size: 1rem;
  }
  .name {
    font-weight: 700;
    font-size: 0.95rem;
    letter-spacing: 0.01em;
  }
  .tag {
    color: var(--dim);
    font-size: 0.78rem;
  }
  .inner {
    width: 100%;
    max-width: 860px;
    margin: 0 auto;
    padding: 1.4rem 1rem 3rem;
    display: flex;
    flex-direction: column;
    gap: 1.5rem;
  }
  .uploader {
    display: grid;
    grid-template-columns: 250px 1fr;
    gap: 1.4rem;
    align-items: center;
    padding: 1.1rem 1.2rem;
    border: 1px solid var(--line-2);
    border-radius: 14px;
    background: linear-gradient(180deg, var(--panel), var(--inset));
    cursor: pointer;
    transition:
      border-color 0.15s ease,
      background 0.15s ease;
  }
  .uploader:hover,
  .uploader.over {
    border-color: var(--accent);
  }
  .uploader.over {
    background: var(--accent-muted);
  }
  .art svg {
    width: 100%;
    height: auto;
    display: block;
    border-radius: 8px;
  }
  .scan {
    animation: scan 3.2s ease-in-out infinite;
  }
  @keyframes scan {
    0%,
    100% {
      transform: translateY(-18px);
      opacity: 0.25;
    }
    50% {
      transform: translateY(18px);
      opacity: 1;
    }
  }
  h1 {
    font-size: 1.15rem;
    margin: 0 0 0.3rem;
  }
  .lead {
    color: var(--muted);
    margin: 0 0 0.7rem;
    max-width: 56ch;
  }
  .tips {
    list-style: none;
    padding: 0;
    margin: 0 0 0.9rem;
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
    color: var(--muted);
    font-size: 0.82rem;
  }
  .tips li {
    display: flex;
    gap: 0.45rem;
    align-items: baseline;
  }
  .tips li::before {
    content: '';
    width: 5px;
    height: 5px;
    border-radius: 50%;
    background: var(--accent);
    opacity: 0.6;
    flex: none;
  }
  .actions {
    display: flex;
    gap: 0.5rem;
    align-items: center;
    flex-wrap: wrap;
  }
  .primary:not(:disabled) {
    background: var(--accent);
    border-color: var(--accent);
    color: #fff;
    font-weight: 600;
  }
  .primary:hover:not(:disabled) {
    background: var(--accent-hover);
  }
  .actions button {
    border-radius: 999px;
    padding: 0.48rem 1.05rem;
  }
  .big {
    padding: 0.52rem 1.25rem;
  }
  .stages {
    list-style: none;
    padding: 0;
    margin: 0.8rem 0 0;
    display: flex;
    flex-wrap: wrap;
    gap: 0.4rem;
  }
  .stages li {
    display: flex;
    align-items: center;
    gap: 0.35rem;
    font-size: 0.78rem;
    color: var(--dim);
    border: 1px solid var(--line);
    border-radius: 999px;
    padding: 0.15rem 0.55rem;
  }
  .stages .dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--line-2);
  }
  .stages li.now {
    color: var(--accent);
    border-color: var(--accent);
  }
  .stages li.now .dot {
    background: var(--accent);
    animation: pulse 1s ease-in-out infinite;
  }
  .stages li.done {
    color: var(--muted);
  }
  .stages li.done .dot {
    background: var(--accent);
  }
  @keyframes pulse {
    50% {
      opacity: 0.25;
    }
  }
  .error {
    color: var(--danger);
    margin: 0.5rem 0 0;
  }
  .sec-head {
    display: flex;
    align-items: center;
    gap: 0.55rem;
    margin-bottom: 0.65rem;
  }
  .sec-head h2 {
    font-size: 0.78rem;
    text-transform: uppercase;
    letter-spacing: 0.14em;
    color: var(--muted);
    margin: 0;
    font-weight: 700;
  }
  .count {
    font-size: 0.74rem;
    background: var(--elevated);
    color: var(--muted);
    border-radius: 999px;
    padding: 0 0.45rem;
  }
  .grow {
    flex: 1;
  }
  .search {
    width: 170px;
    padding: 0.28rem 0.5rem;
    font-size: 0.8rem;
  }
  .sec-head button {
    padding: 0.28rem 0.6rem;
    font-size: 0.78rem;
  }
  .cards {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(210px, 1fr));
    gap: 0.75rem;
  }
  .card {
    width: 100%;
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
    padding: 0.55rem;
    text-align: left;
    background: var(--glass);
    border: 1px solid var(--glass-b);
    border-radius: 12px;
  }
  .card:hover {
    background: var(--glass-hover);
    border-color: var(--accent);
  }
  .thumb {
    display: grid;
    place-items: center;
    height: 120px;
    padding: 0.4rem;
    background: var(--inset);
    border-radius: 8px;
    overflow: hidden;
  }
  .body {
    display: flex;
    flex-direction: column;
    gap: 0.15rem;
    min-width: 0;
  }
  .title {
    font-weight: 600;
    font-size: 0.84rem;
    color: var(--text);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .meta {
    font-size: 0.74rem;
    color: var(--dim);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .empty {
    border: 1px dashed var(--line-2);
    border-radius: 12px;
    padding: 1.6rem 1rem;
    text-align: center;
    color: var(--muted);
  }
  .empty p {
    margin: 0;
  }
  @media (max-width: 780px) {
    .uploader {
      grid-template-columns: 1fr;
    }
    .art {
      max-width: 320px;
    }
  }
</style>
