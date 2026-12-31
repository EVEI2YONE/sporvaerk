<script lang="ts">
  import { correctedPreviewUrl, maskPreviewUrl, type Tool } from '../lib/api';
  import { outlineBox } from '../lib/outline';
  import ToolThumb from './ToolThumb.svelte';

  /** One tool's own page: what was traced and the outline it cuts. No bin is opened here; an
   *  updated version starts from the trace step. */
  let {
    tool,
    busy,
    onretrace,
  }: { tool: Tool; busy: boolean; onretrace: (tool: Tool) => void } = $props();

  const size = $derived(outlineBox(tool.outline));
  /** The trace's pictures failed to load: the session is gone. */
  let gone = $state(false);
  const traced = $derived(tool.trace_id != null && !gone);
</script>

<section class="tool" data-testid="tool-page">
  <h2>{tool.name}</h2>
  <p class="meta">
    {size.width.toFixed(1)} × {size.height.toFixed(1)} mm · {tool.outline.length} points ·
    {tool.thickness_mm === null ? 'no thickness set' : `${tool.thickness_mm} mm thick`}
    {#if tool.stations.length > 0}· thickness profile{/if}
    {#if tool.finger_holes.length > 0}· {tool.finger_holes.length} finger hole(s){/if}
  </p>
  <div class="panes">
    {#if traced}
      <figure>
        <div class="photo">
          <img src={correctedPreviewUrl(tool.trace_id!, 0)} alt="Traced photo of {tool.name}" onerror={() => (gone = true)} />
          <img class="mask" src={maskPreviewUrl(tool.trace_id!, 0)} alt="" />
        </div>
        <figcaption>Tracing</figcaption>
      </figure>
    {/if}
    <figure>
      <div class="outline"><ToolThumb points={tool.outline} /></div>
      <figcaption>Outline</figcaption>
    </figure>
  </div>
  {#if traced}
    <button type="button" class="primary" disabled={busy} onclick={() => onretrace(tool)} data-testid="tool-retrace">
      {busy ? 'Working…' : 'Make an updated version'}
    </button>
    <p class="meta">Traces the same photo again and keeps this version as it is.</p>
  {:else}
    <p class="meta">No photo is kept for this tool. Upload its photo again to trace a new version.</p>
  {/if}
</section>

<style>
  .tool {
    padding: 0.75rem 1rem;
  }
  h2 {
    font-size: 1.1rem;
    margin: 0;
  }
  .meta {
    color: var(--muted);
    font-size: var(--text-sm);
  }
  .panes {
    display: flex;
    flex-wrap: wrap;
    gap: 1rem;
    margin-bottom: 0.75rem;
  }
  figure {
    flex: 1 1 20rem;
    margin: 0;
  }
  .photo {
    position: relative;
  }
  .photo img {
    display: block;
    width: 100%;
  }
  .photo .mask {
    position: absolute;
    inset: 0;
    opacity: 0.45;
  }
  .outline {
    height: 20rem;
  }
  figcaption {
    color: var(--muted);
    font-size: var(--text-xs);
  }
</style>
