<script lang="ts">
  import { ui } from "../state/ui.svelte";

  let element = $state<HTMLDivElement | undefined>();
  let left = $state(0);
  let top = $state(0);

  $effect(() => {
    const menu = ui.menu;
    if (!menu) return;
    const x = menu.x;
    const y = menu.y;
    left = x;
    top = y;
    requestAnimationFrame(() => {
      if (!element) return;
      const rect = element.getBoundingClientRect();
      left = Math.max(6, Math.min(x, window.innerWidth - rect.width - 6));
      top = Math.max(6, Math.min(y, window.innerHeight - rect.height - 6));
    });
  });

  function run(item: NonNullable<typeof ui.menu>["items"][number]) {
    if (item.disabled || item.separator) return;
    ui.closeMenu();
    item.run?.();
  }

  function onWindowDown(event: MouseEvent) {
    if (!ui.menu) return;
    const target = event.target as HTMLElement | null;
    if (!target?.closest?.(".context-menu")) ui.closeMenu();
  }

  function onWindowKey(event: KeyboardEvent) {
    if (ui.menu && event.key === "Escape") ui.closeMenu();
  }
</script>

<svelte:window
  onmousedown={onWindowDown}
  onkeydown={onWindowKey}
  onresize={() => ui.closeMenu()}
  onblur={() => ui.closeMenu()}
/>

{#if ui.menu}
  <div
    class="context-menu"
    bind:this={element}
    style={`left:${left}px; top:${top}px`}
    role="menu"
    aria-label="File actions"
  >
    {#each ui.menu.items as item, index (index)}
      {#if item.separator}
        <div class="sep" role="separator"></div>
      {:else}
        <button
          class="item"
          class:danger={item.danger}
          role="menuitem"
          disabled={item.disabled}
          onclick={() => run(item)}
        >
          <span class="label truncate">{item.label}</span>
          {#if item.shortcut}
            <span class="shortcut">{item.shortcut}</span>
          {/if}
        </button>
      {/if}
    {/each}
  </div>
{/if}

<style>
  .context-menu {
    position: fixed;
    z-index: 90;
    min-width: 208px;
    max-width: 320px;
    padding: 5px;
    border-radius: 10px;
    border: 1px solid var(--border-strong);
    background: var(--bg-elev);
    box-shadow: var(--shadow-2);
    animation: pop 110ms var(--ease);
  }

  .item {
    display: flex;
    align-items: center;
    gap: 12px;
    width: 100%;
    height: 28px;
    padding: 0 9px;
    border-radius: 6px;
    text-align: left;
    color: var(--text);
    font-size: 12px;
  }

  .item:hover:not(:disabled) {
    background: var(--bg-selected-strong);
  }

  .item:disabled {
    opacity: 0.4;
  }

  .item.danger {
    color: var(--danger);
  }

  .label {
    flex: 1;
    min-width: 0;
  }

  .shortcut {
    flex: none;
    font-size: 10px;
    color: var(--text-faint);
  }

  .item.danger .shortcut {
    color: color-mix(in srgb, var(--danger) 60%, transparent);
  }

  .sep {
    height: 1px;
    margin: 5px 6px;
    background: var(--border);
  }

  @keyframes pop {
    from {
      opacity: 0;
      transform: scale(0.98);
    }
  }
</style>
