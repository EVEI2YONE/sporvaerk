<script lang="ts">
  import Icon from './Icon.svelte';

  /** The "?" beside an option: its explanation, shown on hover or keyboard focus. The
   *  tooltip stays in the DOM at opacity 0 so screen readers and tests can read it. */
  let { label, text }: { label: string; text: string } = $props();
</script>

<span class="help">
  <button type="button" class="trigger" aria-label={`About ${label}`}>
    <Icon name="help" size={13} />
  </button>
  <span role="tooltip" class="tip">{text}</span>
</span>

<style>
  .help {
    display: inline-flex;
    align-items: center;
    vertical-align: middle;
    margin-left: 0.3rem;
  }
  .trigger {
    background: none;
    border: none;
    padding: 0;
    color: var(--muted);
    cursor: help;
    line-height: 1;
    display: inline-flex;
  }
  .trigger:hover {
    color: var(--accent);
  }
  .tip {
    pointer-events: none;
    position: absolute;
    left: 0;
    bottom: calc(100% + 0.3rem);
    z-index: 40;
    width: min(100%, 15rem);
    border-radius: 7px;
    border: 1px solid var(--line-2);
    background: var(--elevated);
    padding: 0.4rem 0.55rem;
    color: var(--text);
    font-size: var(--text-xs);
    font-weight: 400;
    line-height: 1.35;
    letter-spacing: normal;
    text-transform: none;
    text-align: left;
    white-space: normal;
    opacity: 0;
    box-shadow: 0 6px 18px rgba(0, 0, 0, 0.45);
    transition: opacity 0.12s ease;
  }
  .help:hover .tip,
  .help:focus-within .tip {
    opacity: 1;
  }
</style>
