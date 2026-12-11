<script lang="ts">
  import { openTerminal, revealPath, type Drive } from "../ipc/api";
  import { newFile } from "../actions";
  import { integration } from "../state/integration.svelte";
  import { settings } from "../state/settings.svelte";
  import { workspace } from "../state/workspace.svelte";
  import { copyText } from "../util/clipboard";
  import { isAbsolutePath } from "../util/format";
  import { fuzzyFilter } from "../util/fuzzy";

  interface Props {
    drives: Drive[];
    onclose: () => void;
    onnavigate: (path: string) => void;
  }

  let { drives, onclose, onnavigate }: Props = $props();

  interface Command {
    id: string;
    label: string;
    hint: string;
    kind: "action" | "path";
    run: () => void;
  }

  let query = $state("");
  let selected = $state(0);
  let input = $state<HTMLInputElement | undefined>();

  const currentPath = $derived(workspace.activeTab?.path ?? "");

  const commands = $derived.by((): Command[] => {
    const list: Command[] = [];
    const path = currentPath;
    const tab = workspace.activeTab;

    const action = (id: string, label: string, hint: string, run: () => void) => {
      list.push({ id, label, hint, kind: "action", run });
    };

    action("new-tab", "New tab", "Ctrl+T", () => workspace.newTab());
    action("split", "Split pane", "Ctrl+\\", () => workspace.addPane(path));
    action("settings", "Open settings", "Ctrl+,", () => workspace.openSettings());
    action("integration", "Windows integration…", "Explorer", () => integration.openDialog());
    action("refresh", "Refresh folder", "F5", () => tab?.refresh());
    action("new-file", "New file", "Ctrl+N", () => {
      if (tab?.kind === "files") newFile(tab);
    });
    action("theme", "Toggle light and dark", settings.data.theme, () => settings.toggleTheme());
    action("hidden", "Toggle hidden items", settings.data.showHidden ? "on" : "off", () =>
      settings.toggleHidden(),
    );
    action("sort-name", "Sort by name", tab?.sortKey === "name" ? "active" : "", () => {
      if (tab) tab.sortKey = "name";
    });
    action("sort-modified", "Sort by modified", tab?.sortKey === "modified" ? "active" : "", () => {
      if (tab) tab.sortKey = "modified";
    });
    action("sort-size", "Sort by size", tab?.sortKey === "size" ? "active" : "", () => {
      if (tab) tab.sortKey = "size";
    });
    action("terminal", "Open terminal here", path, () => {
      if (path) void openTerminal(path).catch(() => {});
    });
    action("reveal", "Reveal in Explorer", path, () => {
      if (path) void revealPath(path).catch(() => {});
    });
    action("copy-path", "Copy current path", "Ctrl+C in Explorer", () => {
      if (path) void copyText(path);
    });
    action("favorite", "Add current folder to favorites", path, () => {
      if (path) settings.addFavorite(path);
    });

    for (const group of settings.data.favorites) {
      for (const item of group.items) {
        list.push({
          id: `fav:${item.path}`,
          label: item.label,
          hint: item.path,
          kind: "path",
          run: () => onnavigate(item.path),
        });
      }
    }

    for (const drive of drives) {
      list.push({
        id: `drive:${drive.path}`,
        label: drive.label,
        hint: drive.path,
        kind: "path",
        run: () => onnavigate(drive.path),
      });
    }

    return list;
  });

  const results = $derived.by((): Command[] => {
    const trimmed = query.trim();
    const filtered = fuzzyFilter(commands, trimmed, (item) => `${item.label} ${item.hint}`);
    if (trimmed && isAbsolutePath(trimmed) && !filtered.some((item) => item.hint === trimmed)) {
      filtered.unshift({
        id: "goto",
        label: `Go to ${trimmed}`,
        hint: "Open this path",
        kind: "path",
        run: () => onnavigate(trimmed),
      });
    }
    return filtered.slice(0, 40);
  });

  $effect(() => {
    void query;
    selected = 0;
  });

  $effect(() => {
    input?.focus();
  });

  $effect(() => {
    if (selected >= results.length) selected = Math.max(0, results.length - 1);
  });

  function run(command: Command | undefined) {
    if (!command) return;
    onclose();
    command.run();
  }

  function onKeydown(event: KeyboardEvent) {
    if (event.key === "ArrowDown") {
      event.preventDefault();
      selected = results.length ? (selected + 1) % results.length : 0;
    } else if (event.key === "ArrowUp") {
      event.preventDefault();
      selected = results.length ? (selected - 1 + results.length) % results.length : 0;
    } else if (event.key === "Enter") {
      event.preventDefault();
      run(results[selected]);
    } else if (event.key === "Escape") {
      event.preventDefault();
      onclose();
    }
  }
</script>

<div
  class="backdrop"
  role="presentation"
  onclick={(event) => {
    if (event.target === event.currentTarget) onclose();
  }}
>
  <div class="palette" role="dialog" aria-modal="true" aria-label="Command palette">
    <div class="input-row">
      <svg viewBox="0 0 16 16" aria-hidden="true">
        <circle cx="7" cy="7" r="4.4" />
        <path d="M10.3 10.3L14 14" />
      </svg>
      <input
        bind:this={input}
        bind:value={query}
        spellcheck="false"
        autocomplete="off"
        placeholder="Search commands, folders, or type a path"
        aria-label="Command palette"
        onkeydown={onKeydown}
      />
      <kbd>Esc</kbd>
    </div>

    <div class="results" role="listbox" aria-label="Results">
      {#each results as command, index (command.id)}
        <button
          class="result"
          class:selected={index === selected}
          role="option"
          aria-selected={index === selected}
          onmouseenter={() => (selected = index)}
          onclick={() => run(command)}
        >
          <span class="kind" class:path={command.kind === "path"}>
            {#if command.kind === "path"}
              <svg viewBox="0 0 20 20" aria-hidden="true">
                <path d="M2.5 6.5A1.5 1.5 0 0 1 4 5h4l1.6 2H16a1.5 1.5 0 0 1 1.5 1.5v6A1.5 1.5 0 0 1 16 16H4a1.5 1.5 0 0 1-1.5-1.5z" />
              </svg>
            {:else}
              <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M9 1.8L4 8.6h3l-1 5.6 5.2-7H8z" /></svg>
            {/if}
          </span>
          <span class="label truncate">{command.label}</span>
          {#if command.hint}
            <span class="hint truncate">{command.hint}</span>
          {/if}
        </button>
      {/each}

      {#if !results.length}
        <div class="empty">No commands or folders match.</div>
      {/if}
    </div>

    <div class="foot">
      <span><kbd>↑</kbd><kbd>↓</kbd> navigate</span>
      <span><kbd>Enter</kbd> run</span>
      <span><kbd>Esc</kbd> close</span>
    </div>
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 40;
    display: flex;
    justify-content: center;
    align-items: flex-start;
    padding-top: 11vh;
    background: color-mix(in srgb, var(--bg-app) 42%, transparent);
    backdrop-filter: blur(7px);
    animation: fade 120ms var(--ease);
  }

  .palette {
    width: min(580px, calc(100vw - 80px));
    border-radius: 13px;
    border: 1px solid var(--border-strong);
    background: var(--bg-elev);
    box-shadow: var(--shadow-2);
    overflow: hidden;
    animation: rise 140ms var(--ease);
  }

  .input-row {
    display: flex;
    align-items: center;
    gap: 10px;
    height: 52px;
    padding: 0 16px;
    border-bottom: 1px solid var(--border);
  }

  .input-row svg {
    width: 17px;
    height: 17px;
    flex: none;
    fill: none;
    stroke: var(--text-faint);
    stroke-width: 1.4;
    stroke-linecap: round;
  }

  .input-row input {
    flex: 1;
    min-width: 0;
    height: 100%;
    border: 0;
    background: transparent;
    color: var(--text);
    font-size: 14px;
    outline: none;
  }

  .input-row input::placeholder {
    color: var(--text-faint);
  }

  kbd {
    font-family: var(--font-ui);
    font-size: 10px;
    color: var(--text-faint);
    border: 1px solid var(--border);
    border-radius: 4px;
    padding: 1px 4px;
    background: var(--bg-input);
  }

  .results {
    max-height: min(52vh, 420px);
    overflow-y: auto;
    padding: 6px;
  }

  .result {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    height: 34px;
    padding: 0 9px;
    border-radius: 7px;
    text-align: left;
    color: var(--text-dim);
  }

  .result.selected {
    background: var(--bg-selected-strong);
    color: var(--text);
  }

  .kind {
    display: grid;
    place-items: center;
    width: 20px;
    height: 20px;
    flex: none;
    border-radius: 5px;
    background: var(--bg-active);
    color: var(--text-dim);
  }

  .kind.path {
    color: var(--accent);
    background: var(--accent-soft);
  }

  .kind svg {
    width: 13px;
    height: 13px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.35;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .label {
    flex: none;
    max-width: 46%;
    font-size: 12.5px;
    color: var(--text);
  }

  .hint {
    flex: 1;
    min-width: 0;
    text-align: right;
    font-size: 11px;
    color: var(--text-faint);
  }

  .empty {
    padding: 22px 12px;
    text-align: center;
    font-size: 12px;
    color: var(--text-faint);
  }

  .foot {
    display: flex;
    gap: 16px;
    align-items: center;
    height: 30px;
    padding: 0 14px;
    border-top: 1px solid var(--border);
    font-size: 10.5px;
    color: var(--text-faint);
    background: color-mix(in srgb, var(--bg-panel) 55%, transparent);
  }

  .foot span {
    display: flex;
    align-items: center;
    gap: 4px;
  }

  @keyframes fade {
    from {
      opacity: 0;
    }
  }

  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(-6px) scale(0.99);
    }
  }
</style>
