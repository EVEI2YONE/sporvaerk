<script lang="ts">
  import { BIN_SHORTCUTS } from '../lib/binShortcuts';
  import { SNAP_STEPS } from '../lib/layoutState';
  import Kbd from './Kbd.svelte';
  import Pill from './Pill.svelte';
  import PillButton from './PillButton.svelte';
  import PillField from './PillField.svelte';

  /** The pill at the top of the 2D plane: the plane's own tools — Select (the plane's one
   *  mode), Channel, Snap, Recenter and the keyboard list. */
  let {
    snapStep = $bindable(),
    helpOpen = false,
    busy = false,
    canAdd = true,
    canRecenter = true,
    onchannel,
    onrecenter,
    ontogglehelp,
  }: {
    snapStep: number;
    helpOpen?: boolean;
    busy?: boolean;
    canAdd?: boolean;
    canRecenter?: boolean;
    onchannel: () => void;
    onrecenter: () => void;
    ontogglehelp: () => void;
  } = $props();
</script>

<Pill label="Layout plane" testid="plane-pill">
  <PillButton
    label="Select"
    icon="cursor"
    chord={['V']}
    pressed={true}
    testid="pill-select"
    title="Select and move placed tools and channels (V)"
    onclick={() => {}}
  />
  <PillButton
    label="Channel"
    icon="channel"
    chord={['C']}
    testid="pill-channel"
    disabled={busy || !canAdd}
    title="Add a finger channel scoop at the bin's centre (C)"
    onclick={onchannel}
  />
  <PillField label="Snap" for="pill-snap" chord={['G']} testid="pill-snap-field">
    <select
      id="pill-snap"
      bind:value={snapStep}
      data-testid="snap-step"
      title="Snap a dropped tool to this step"
    >
      {#each SNAP_STEPS as s (s)}
        <option value={s}>{s === 0 ? 'Off' : `${s} mm`}</option>
      {/each}
    </select>
  </PillField>
  <PillButton
    label="Recenter"
    icon="maximize"
    testid="pill-recenter"
    disabled={busy || !canRecenter}
    title="Recenter: fit the grid to the placed tools"
    onclick={onrecenter}
  />
  <span class="sep" aria-hidden="true"></span>
  <PillButton
    label="Keyboard shortcuts"
    icon="keyboard"
    chord={['?']}
    iconOnly
    pressed={helpOpen}
    expanded={helpOpen}
    testid="pill-keys"
    onclick={ontogglehelp}
  />
</Pill>

{#if helpOpen}
  <div
    class="keys-panel"
    role="dialog"
    aria-label="Layout plane keyboard shortcuts"
    data-testid="pill-keys-panel"
  >
    {#each BIN_SHORTCUTS as row (row.id)}
      <div class="keys-row" data-testid={`pill-key-${row.id}`}>
        <span class="keys-label">{row.label}</span>
        <span class="keys-desc">{row.description}</span>
        <Kbd chord={row.chords[0]} />
      </div>
    {/each}
  </div>
{/if}

<style>
  .sep {
    width: 1px;
    height: 1.1rem;
    margin: 0 0.15rem;
    background: var(--line-2);
  }
  .keys-panel {
    position: absolute;
    top: 3rem;
    left: 50%;
    transform: translateX(-50%);
    z-index: 5;
    width: min(24rem, 92%);
    display: flex;
    flex-direction: column;
    gap: 0.4rem;
    padding: 0.6rem 0.7rem;
    border: 1px solid var(--line-2);
    border-radius: var(--radius);
    background: var(--elevated);
    box-shadow: 0 8px 22px rgba(0, 0, 0, 0.45);
    font-size: var(--text-xs);
  }
  .keys-row {
    display: grid;
    grid-template-columns: 8rem 1fr auto;
    align-items: center;
    gap: 0.5rem;
  }
  .keys-label {
    color: var(--text);
  }
  .keys-desc {
    color: var(--muted);
  }
</style>
