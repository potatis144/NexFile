<script lang="ts">
  interface Props {
    value: string;
    options: Array<{ value: string; label: string }>;
    onchange: (value: string) => void;
  }

  let { value, options, onchange }: Props = $props();
</script>

<div class="seg" role="radiogroup">
  {#each options as option (option.value)}
    <button
      type="button"
      role="radio"
      aria-checked={option.value === value}
      class:active={option.value === value}
      onclick={() => onchange(option.value)}
    >
      {option.label}
    </button>
  {/each}
</div>

<style>
  .seg {
    display: inline-flex;
    padding: 2px;
    gap: 2px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: var(--bg-input);
  }

  button {
    height: 24px;
    padding: 0 10px;
    border-radius: 6px;
    font-size: 11.5px;
    color: var(--text-dim);
    white-space: nowrap;
    transition: background var(--dur) var(--ease), color var(--dur) var(--ease);
  }

  button:hover {
    color: var(--text);
  }

  button.active {
    background: var(--bg-selected-strong);
    color: var(--text);
    box-shadow: inset 0 0 0 1px var(--accent-line);
  }
</style>
