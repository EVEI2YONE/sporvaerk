<script lang="ts">
  import type { Snippet } from 'svelte';
  import { chordLabel } from '../lib/editorTools';
  import Kbd from './Kbd.svelte';

  /** A labelled control inside a pill: a short label, an optional key badge and the control
   *  (a select, a number field) as its children. */
  let {
    label,
    for: id = undefined,
    chord = [],
    testid = undefined,
    children,
  }: {
    label: string;
    for?: string;
    chord?: string[];
    testid?: string;
    children?: Snippet;
  } = $props();

  const hint = $derived(chord.length > 0 ? `${label} (${chordLabel(chord)})` : label);
</script>

<label class="pill-field" for={id} title={hint} data-testid={testid}>
  <span>{label}</span>
  {#if chord.length > 0}<Kbd {chord} />{/if}
  {@render children?.()}
</label>

<style>
  .pill-field {
    display: inline-flex;
    align-items: center;
    gap: 0.3rem;
    padding: 0.25rem 0.45rem;
    border: 1px solid transparent;
    border-radius: 999px;
    color: var(--muted);
    font-size: var(--text-xs);
    margin: 0;
  }
  .pill-field :global(select) {
    font: inherit;
    font-size: var(--text-xs);
    padding: 0.15rem 0.3rem;
    width: auto;
    border-radius: 6px;
  }
</style>
