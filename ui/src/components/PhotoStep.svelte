<script lang="ts">
  let {
    busy,
    error,
    onfile,
  }: {
    busy: boolean;
    error: string | null;
    onfile: (file: File) => void;
  } = $props();

  let over = $state(false);

  function pick(event: Event) {
    const input = event.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    if (file) onfile(file);
  }
  function drop(event: DragEvent) {
    event.preventDefault();
    over = false;
    const file = event.dataTransfer?.files?.[0];
    if (file) onfile(file);
  }
</script>

<section class="step">
  <h2>Step 1 · Photo</h2>
  <p class="muted">
    One photo of the tool lying flat. On a sheet of paper it scales itself; on any other surface pick
    two points you measured with a caliper.
  </p>
  <label
    class="drop {over ? 'over' : ''}"
    ondragover={(e) => {
      e.preventDefault();
      over = true;
    }}
    ondragleave={() => (over = false)}
    ondrop={drop}
  >
    <input type="file" accept="image/*" onchange={pick} data-testid="photo-input" />
    <span class="big">{busy ? 'Reading the photo…' : 'Drop a photo here, or click to choose one'}</span>
    <span class="muted">JPEG or PNG, taken roughly from above</span>
  </label>
  {#if error}
    <p class="error" role="alert">{error}</p>
  {/if}
</section>

<style>
  .step {
    border: 1px solid var(--line);
    border-radius: 8px;
    padding: 1rem;
    background: var(--panel);
    max-width: 720px;
  }
  h2 {
    margin: 0 0 0.25rem;
    font-size: 1.05rem;
  }
  .muted {
    color: var(--muted);
    margin: 0 0 0.75rem;
  }
  .drop {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 0.35rem;
    padding: 2.5rem 1rem;
    border: 1px dashed var(--line);
    border-radius: 8px;
    cursor: pointer;
    color: var(--text);
    font-size: 1rem;
    margin: 0;
  }
  .drop.over,
  .drop:hover {
    border-color: var(--accent);
  }
  .drop input {
    display: none;
  }
  .big {
    font-weight: 500;
  }
  .error {
    color: var(--danger);
    margin: 0.75rem 0 0;
  }
</style>
