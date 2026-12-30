<script lang="ts">
  import { chordLabel } from '../lib/editorTools';

  /** One key chord drawn as a badge, e.g. `V` or `Ctrl+Z`. */
  let { chord, class: cls = '' }: { chord: string[]; class?: string } = $props();
</script>

<kbd class="kbd {cls}">{chordLabel(chord)}</kbd>

<style>
  .kbd {
    display: inline-block;
    padding: 0.1rem 0.3rem;
    border: 1px solid var(--glass-b);
    border-radius: 4px;
    background: var(--glass);
    color: var(--muted);
    font-family: inherit;
    font-size: 11px;
    line-height: 1.2;
    white-space: nowrap;
  }
</style>
