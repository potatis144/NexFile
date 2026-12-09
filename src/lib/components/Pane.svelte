<script lang="ts">
  import { onMount } from "svelte";
  import { unwatchPath, watchPath } from "../ipc/api";
  import { settings } from "../state/settings.svelte";
  import type { Pane } from "../state/workspace.svelte";
  import type { ListApi, PaneApi } from "../types";
  import FileList from "./FileList.svelte";
  import PathBar from "./PathBar.svelte";
  import SettingsView from "./SettingsView.svelte";
  import TabStrip from "./TabStrip.svelte";

  interface Props {
    pane: Pane;
    index: number;
    active: boolean;
    onfocus: () => void;
    register: (api: PaneApi) => void;
  }

  let { pane, index, active, onfocus, register }: Props = $props();

  let editing = $state(false);
  let draft = $state("");
  let filterOpen = $state(false);
  let filterInput = $state<HTMLInputElement | undefined>();
  let listApi: ListApi | undefined = $state();

  const tab = $derived(pane.tab);
  const showFilter = $derived(filterOpen || (tab?.filter.length ?? 0) > 0);

  $effect(() => {
    const current = pane.tab;
    if (!current || current.kind !== "files") return;
    if (!settings.data.watchChanges) return;
    const id = current.watchId;
    watchPath(id, current.path).catch(() => {});
    return () => {
      void unwatchPath(id).catch(() => {});
    };
  });

  $effect(() => {
    const current = pane.tab;
    if (!current || current.kind !== "files") return;
    const path = current.path;
    const sortKey = current.sortKey;
    const sortDesc = current.sortDesc;
    const filter = current.filter;
    const nonce = current.reloadNonce;
    const showHidden = settings.data.showHidden;
    void nonce;
    const handle = setTimeout(
      () => {
        void current.listing.open(path, sortKey, sortDesc, showHidden, filter);
      },
      filter ? 150 : 0,
    );
    return () => clearTimeout(handle);
  });

  onMount(() => {
    register({ editPath: startEdit, focusFilter, focusList });
  });

  $effect(() => {
    if (!filterOpen) return;
    requestAnimationFrame(() => filterInput?.focus());
  });

  function startEdit() {
    const current = pane.tab;
    if (!current || current.kind !== "files") return;
    draft = current.path;
    editing = true;
  }

  function commit() {
    const value = draft.trim().replace(/^"|"$/g, "");
    editing = false;
    if (value) pane.tab?.navigate(value);
  }

  function cancel() {
    editing = false;
  }

  function focusFilter() {
    if (pane.tab?.kind !== "files") return;
    filterOpen = true;
  }

  function focusList() {
    listApi?.focus();
  }

  function toggleFilter() {
    const current = pane.tab;
    if (filterOpen && current) current.filter = "";
    filterOpen = !filterOpen;
    if (!filterOpen) focusList();
  }

  function onFilterKey(event: KeyboardEvent) {
    if (event.key === "Escape") {
      event.preventDefault();
      if (pane.tab) pane.tab.filter = "";
      filterOpen = false;
      focusList();
    } else if (event.key === "Enter") {
      event.preventDefault();
      focusList();
    }
  }
</script>

<section class="pane" class:active aria-label="File pane" data-pane={index}>
  <TabStrip {pane} {index} onfocus={onfocus} />

  {#if tab}
    {#if tab.kind === "settings"}
      <SettingsView />
    {:else}
    <div class="toolbar" role="toolbar" tabindex="-1" aria-label="Folder navigation" onmousedown={() => onfocus()}>
      <div class="group">
        <button
          class="icon-btn"
          title="Back (Alt+Left)"
          aria-label="Back"
          disabled={!tab.canBack()}
          onclick={() => tab.back()}
        >
          <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M10 3L5 8l5 5" /></svg>
        </button>
        <button
          class="icon-btn"
          title="Forward (Alt+Right)"
          aria-label="Forward"
          disabled={!tab.canForward()}
          onclick={() => tab.forward()}
        >
          <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M6 3l5 5-5 5" /></svg>
        </button>
        <button class="icon-btn" title="Up one level (Backspace)" aria-label="Up" onclick={() => tab.up()}>
          <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 12V4M4.5 7.5L8 4l3.5 3.5" /></svg>
        </button>
      </div>

      <PathBar
        path={tab.path}
        {editing}
        {draft}
        onnavigate={(path) => tab?.navigate(path)}
        onstartedit={startEdit}
        oninput={(value) => (draft = value)}
        oncommit={commit}
        oncancel={cancel}
      />

      <div class="group">
        <button
          class="icon-btn"
          class:on={showFilter}
          title="Filter this folder (Ctrl+F)"
          aria-label="Filter"
          onclick={toggleFilter}
        >
          <svg viewBox="0 0 16 16" aria-hidden="true">
            <circle cx="7" cy="7" r="4.2" />
            <path d="M10.2 10.2L14 14" />
          </svg>
        </button>
        <button
          class="icon-btn"
          class:on={settings.data.showHidden}
          title="Show hidden and system files"
          aria-label="Show hidden files"
          onclick={() => settings.toggleHidden()}
        >
          <svg viewBox="0 0 16 16" aria-hidden="true">
            <path d="M1.5 8s2.4-4 6.5-4 6.5 4 6.5 4-2.4 4-6.5 4S1.5 8 1.5 8z" />
            <circle cx="8" cy="8" r="1.8" />
          </svg>
        </button>
        <button class="icon-btn" title="Refresh (F5)" aria-label="Refresh" onclick={() => tab.refresh()}>
          <svg viewBox="0 0 16 16" aria-hidden="true">
            <path d="M13 8a5 5 0 1 1-1.5-3.6" />
            <path d="M13 2.8V5h-2.3" />
          </svg>
        </button>
      </div>
    </div>

    {#if showFilter}
      <div class="filterbar">
        <svg viewBox="0 0 16 16" aria-hidden="true">
          <circle cx="7" cy="7" r="4.2" />
          <path d="M10.2 10.2L14 14" />
        </svg>
        <input
          bind:this={filterInput}
          value={tab.filter}
          spellcheck="false"
          placeholder="Filter this folder"
          aria-label="Filter this folder"
          oninput={(event) => {
            if (pane.tab) pane.tab.filter = event.currentTarget.value;
          }}
          onfocus={() => onfocus()}
          onkeydown={onFilterKey}
        />
        {#if tab.filter}
          <button
            class="icon-btn tiny"
            title="Clear filter"
            aria-label="Clear filter"
            onclick={() => {
              if (pane.tab) pane.tab.filter = "";
              focusList();
            }}
          >
            <svg viewBox="0 0 10 10" aria-hidden="true"><path d="M2.5 2.5l5 5M7.5 2.5l-5 5" /></svg>
          </button>
        {/if}
      </div>
    {/if}

    <FileList {tab} {active} onfocus={onfocus} onready={(api) => (listApi = api)} />
    {/if}
  {/if}
</section>

<style>
  .pane {
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
    background: var(--bg-app);
  }

  .toolbar {
    display: flex;
    align-items: center;
    gap: 6px;
    height: 36px;
    padding: 0 8px 0 6px;
    border-bottom: 1px solid var(--border);
    background: color-mix(in srgb, var(--bg-panel) 56%, transparent);
  }

  .group {
    display: flex;
    align-items: center;
    gap: 1px;
    flex: none;
  }

  .toolbar svg,
  .filterbar svg {
    width: 15px;
    height: 15px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.35;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .icon-btn.on {
    color: var(--accent);
    background: var(--accent-soft);
  }

  .filterbar {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 32px;
    padding: 0 8px 0 12px;
    border-bottom: 1px solid var(--border);
    background: var(--bg-panel);
    color: var(--text-faint);
  }

  .filterbar input {
    flex: 1;
    min-width: 0;
    height: 24px;
    border: 0;
    background: transparent;
    color: var(--text);
    font-size: 12px;
    outline: none;
  }

  .filterbar input::placeholder {
    color: var(--text-faint);
  }

  .icon-btn.tiny {
    width: 20px;
    height: 20px;
  }

  .icon-btn.tiny svg {
    width: 10px;
    height: 10px;
  }
</style>
