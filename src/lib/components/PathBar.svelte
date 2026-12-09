<script lang="ts">
  import { splitPath } from "../util/format";

  interface Props {
    path: string;
    editing: boolean;
    draft: string;
    onnavigate: (path: string) => void;
    onstartedit: () => void;
    oninput: (value: string) => void;
    oncommit: () => void;
    oncancel: () => void;
  }

  let {
    path,
    editing,
    draft,
    onnavigate,
    onstartedit,
    oninput,
    oncommit,
    oncancel,
  }: Props = $props();

  let input: HTMLInputElement | undefined = $state();
  const crumbs = $derived(splitPath(path));

  $effect(() => {
    if (!editing || !input) return;
    input.focus();
    input.select();
  });

  function onKeydown(event: KeyboardEvent) {
    if (event.key === "Enter") {
      event.preventDefault();
      oncommit();
    } else if (event.key === "Escape") {
      event.preventDefault();
      oncancel();
    }
  }
</script>

{#if editing}
  <input
    class="path-field"
    bind:this={input}
    value={draft}
    spellcheck="false"
    autocomplete="off"
    aria-label="Folder path"
    oninput={(event) => oninput(event.currentTarget.value)}
    onkeydown={onKeydown}
    onblur={oncancel}
  />
{:else}
  <nav
    class="crumbs"
    aria-label="Folder path"
    ondblclick={onstartedit}
    title="Double-click or Ctrl+L to edit the path"
  >
    {#each crumbs as crumb, index (crumb.path)}
      {#if index > 0}
        <span class="chev" aria-hidden="true">
          <svg viewBox="0 0 12 12"><path d="M4.5 2.5L8 6l-3.5 3.5" /></svg>
        </span>
      {/if}
      <button class="crumb" onclick={() => onnavigate(crumb.path)}>
        {crumb.label}
      </button>
    {/each}
  </nav>
{/if}

<style>
  .crumbs {
    display: flex;
    align-items: center;
    gap: 1px;
    flex: 1;
    min-width: 0;
    height: 28px;
    overflow-x: auto;
    scrollbar-width: none;
    padding: 0 2px;
  }

  .crumbs::-webkit-scrollbar {
    display: none;
  }

  .chev {
    display: grid;
    place-items: center;
    width: 14px;
    flex: none;
    color: var(--text-faint);
  }

  .chev svg {
    width: 9px;
    height: 9px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.4;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .crumb {
    flex: none;
    max-width: 190px;
    padding: 3px 6px;
    border-radius: 5px;
    font-size: 12px;
    color: var(--text-dim);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    transition: background var(--dur) var(--ease), color var(--dur) var(--ease);
  }

  .crumb:hover {
    background: var(--bg-hover);
    color: var(--text);
  }

  .path-field {
    flex: 1;
    min-width: 0;
    height: 28px;
    padding: 0 8px;
    border-radius: 6px;
    border: 1px solid var(--accent-line);
    background: var(--bg-input);
    color: var(--text);
    font-size: 12px;
    font-family: var(--font-ui);
  }
</style>
