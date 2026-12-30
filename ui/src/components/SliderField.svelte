<script lang="ts">
  import { sliderValue } from '../lib/drawer';
  import HelpTip from './HelpTip.svelte';

  let {
    id,
    label,
    value,
    range,
    unit = '',
    help = '',
    testid,
    oninput,
  }: {
    id: string;
    label: string;
    value: string;
    range: { min: number; max: number; step: number };
    unit?: string;
    help?: string;
    testid: string;
    oninput: (value: string) => void;
  } = $props();

  /** What the range input shows: the typed value clamped into the slider's span. */
  const thumb = $derived(sliderValue(value, range));
</script>

<div class="field">
  <div class="head">
    <label for={id}>{label}</label>
    {#if help}<HelpTip label={label} text={help} />{/if}
  </div>
  <div class="control">
    <input
      type="range"
      min={range.min}
      max={range.max}
      step={range.step}
      value={thumb}
      aria-label={`${label} slider`}
      data-testid={`${testid}-slider`}
      oninput={(e) => oninput(e.currentTarget.value)}
    />
    <input
      {id}
      class="num"
      {value}
      inputmode="decimal"
      data-testid={testid}
      oninput={(e) => oninput(e.currentTarget.value)}
    />
    {#if unit}<span class="unit">{unit}</span>{/if}
  </div>
</div>

<style>
  .field {
    position: relative;
    flex: 1 1 9.5rem;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }
  .head {
    display: flex;
    align-items: center;
    gap: 0.05rem;
  }
  label {
    margin: 0;
    font-size: var(--text-xs);
    letter-spacing: 0.01em;
    color: var(--muted);
  }
  .control {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-height: var(--control-h);
  }
  input[type='range'] {
    flex: 1 1 4rem;
    min-width: 3.5rem;
    -webkit-appearance: none;
    appearance: none;
    background: transparent;
    border: none;
    padding: 0;
    margin: 0;
    height: 1.1rem;
    cursor: pointer;
  }
  input[type='range']::-webkit-slider-runnable-track {
    height: 4px;
    border-radius: 999px;
    background: var(--line-2);
  }
  input[type='range']::-webkit-slider-thumb {
    -webkit-appearance: none;
    appearance: none;
    width: 16px;
    height: 16px;
    margin-top: -6px;
    border-radius: 50%;
    background: var(--accent);
    border: 2px solid var(--panel);
  }
  input[type='range']::-moz-range-track {
    height: 4px;
    border-radius: 999px;
    background: var(--line-2);
  }
  input[type='range']::-moz-range-thumb {
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: var(--accent);
    border: 2px solid var(--panel);
  }
  .num {
    flex: 0 0 auto;
    width: 4.6rem;
    text-align: right;
    font-variant-numeric: tabular-nums;
    font-size: var(--text-sm);
    padding: 0.3rem 0.45rem;
  }
  .unit {
    flex: 0 0 auto;
    min-width: 1.3rem;
    color: var(--muted);
    font-size: var(--text-xs);
  }
</style>
