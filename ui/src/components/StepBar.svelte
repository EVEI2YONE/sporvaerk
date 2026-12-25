<script lang="ts">
  import { canNext, prevStep, stepHint, stepStates, type FlowState, type Step } from '../lib/flow';

  let {
    flow,
    onjump,
    onback,
    onnext,
  }: {
    flow: FlowState;
    onjump: (s: Step) => void;
    onback: () => void;
    onnext: () => void;
  } = $props();

  const chips = $derived(stepStates(flow));
  const hint = $derived(stepHint(flow));
  const back = $derived(prevStep(flow));
  const next = $derived(canNext(flow));
</script>

<nav class="steps" aria-label="workflow" data-testid="stepbar">
  <ol class="chips">
    {#each chips as chip (chip.id)}
      <li>
        <button
          class="chip {chip.state}"
          disabled={!chip.reachable}
          aria-current={chip.state === 'current' ? 'step' : undefined}
          onclick={() => onjump(chip.id)}
          data-testid="step-{chip.id}"
        >
          <span class="num">{chip.state === 'done' ? '✓' : chip.index + 1}</span>
          <span>{chip.label}</span>
        </button>
      </li>
    {/each}
  </ol>
  <p class="hint" data-testid="step-hint">{hint}</p>
  <div class="nav">
    <button onclick={onback} disabled={back === null} data-testid="step-back">Back</button>
    <button class="primary" onclick={onnext} disabled={!next} data-testid="step-next">Next</button>
  </div>
</nav>

<style>
  .steps {
    display: flex;
    align-items: center;
    gap: 1rem;
    flex-wrap: wrap;
    padding: 0.5rem 1rem;
    border-bottom: 1px solid var(--line);
    background: var(--panel);
  }
  .chips {
    display: flex;
    gap: 0.25rem;
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .chip {
    display: flex;
    align-items: center;
    gap: 0.4rem;
    white-space: nowrap;
  }
  .chip .num {
    display: inline-grid;
    place-items: center;
    width: 1.25rem;
    height: 1.25rem;
    border-radius: 999px;
    font-size: 0.75rem;
    border: 1px solid var(--line);
  }
  .chip.current {
    border-color: var(--accent);
    color: var(--accent);
  }
  .chip.done .num {
    border-color: var(--accent);
    color: var(--accent);
  }
  .chip:disabled {
    opacity: 0.45;
    cursor: default;
  }
  .hint {
    flex: 1 1 20rem;
    margin: 0;
    color: var(--muted);
    font-size: 0.85rem;
  }
  .nav {
    display: flex;
    gap: 0.4rem;
  }
  .primary:not(:disabled) {
    border-color: var(--accent);
    color: var(--accent);
  }
  button:disabled {
    opacity: 0.45;
    cursor: default;
  }
</style>
