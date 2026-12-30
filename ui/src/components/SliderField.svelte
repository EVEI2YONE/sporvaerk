<script lang="ts">
  import { sliderValue } from '../lib/drawer';

  let {
    id,
    label,
    value,
    range,
    unit = '',
    testid,
    oninput,
  }: {
    id: string;
    label: string;
    value: string;
    range: { min: number; max: number; step: number };
    unit?: string;
    testid: string;
    oninput: (value: string) => void;
  } = $props();

  /** What the range input shows: the typed value clamped into the slider's span. */
  const thumb = $derived(sliderValue(value, range));
</script>

<div class="field">
  <label for={id}>{label}</label>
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
    flex: 1 1 9.5rem;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }
  label {
    margin: 0;
    font-size: 0.72rem;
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
    width: 14px;
    height: 14px;
    margin-top: -5px;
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
    width: 14px;
    height: 14px;
    border-radius: 50%;
    background: var(--accent);
    border: 2px solid var(--panel);
  }
  .num {
    flex: 0 0 auto;
    width: 4.25rem;
    text-align: right;
    font-variant-numeric: tabular-nums;
    padding: 0.25rem 0.4rem;
  }
  .unit {
    flex: 0 0 auto;
    min-width: 1.2rem;
    color: var(--dim);
    font-size: 0.72rem;
  }
</style>
