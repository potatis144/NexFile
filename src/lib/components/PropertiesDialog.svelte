<script lang="ts">
  import { openProperties } from "../ipc/api";
  import { properties } from "../state/properties.svelte";
  import { ui } from "../state/ui.svelte";
  import { copyText } from "../util/clipboard";
  import { formatBytes, formatDate } from "../util/format";

  function close() {
    properties.close();
  }

  function copy(value: string, label: string) {
    void copyText(value).then((ok) => {
      if (ok) ui.notify(`${label} copied`);
    });
  }
</script>

<svelte:window
  onkeydown={(event) => {
    if (event.key === "Escape" && properties.path) close();
  }}
/>

{#if properties.path}
  <div
    class="backdrop"
    role="presentation"
    onmousedown={(event) => {
      if (event.target === event.currentTarget) close();
    }}
  >
    <div class="dialog" role="dialog" aria-modal="true" aria-label="File properties">
      <header>
        <h2 class="truncate" title={properties.path}>{properties.data?.name ?? properties.path}</h2>
        <button class="icon-btn" aria-label="Close" title="Close" onclick={close}>
          <svg viewBox="0 0 10 10" aria-hidden="true"><path d="M2.5 2.5l5 5M7.5 2.5l-5 5" /></svg>
        </button>
      </header>

      {#if properties.loading}
        <p class="state">Reading properties…</p>
      {:else if properties.error}
        <p class="state error">{properties.error}</p>
      {:else if properties.data}
        {@const data = properties.data}
        <div class="grid">
          <span class="key">Type</span><span class="value">{data.kind}</span>
          <span class="key">Path</span>
          <span class="value mono truncate" title={data.path}>{data.path}</span>
          {#if !data.isDir}
            <span class="key">Size</span><span class="value">{formatBytes(data.size)}</span>
          {/if}
          <span class="key">Created</span><span class="value">{formatDate(data.created)}</span>
          <span class="key">Modified</span><span class="value">{formatDate(data.modified)}</span>
          <span class="key">Accessed</span><span class="value">{formatDate(data.accessed)}</span>
          <span class="key">Attributes</span>
          <span class="value">{data.attributes.length ? data.attributes.join(", ") : "None"}</span>
          {#if data.target}
            <span class="key">Target</span>
            <span class="value mono truncate" title={data.target}>{data.target}</span>
          {/if}
          {#if data.sha256}
            <span class="key">SHA-256</span>
            <span class="value mono hash">
              {data.sha256}
              <button class="icon-btn tiny" title="Copy hash" aria-label="Copy hash" onclick={() => copy(data.sha256!, "Hash")}>
                <svg viewBox="0 0 16 16" aria-hidden="true">
                  <rect x="5" y="5" width="8" height="9" rx="1.5" />
                  <path d="M3 11V3.5A1.5 1.5 0 0 1 4.5 2H11" />
                </svg>
              </button>
            </span>
          {/if}
        </div>
      {/if}

      <footer>
        <button class="btn" onclick={() => properties.path && openProperties(properties.path)}>
          Windows properties
        </button>
        <button class="btn" onclick={() => properties.path && copy(properties.path, "Path")}>
          Copy path
        </button>
        <span class="spacer"></span>
        <button class="btn primary" onclick={close}>Close</button>
      </footer>
    </div>
  </div>
{/if}

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 76;
    display: grid;
    place-items: center;
    padding: 24px;
    background: color-mix(in srgb, #000 36%, transparent);
    backdrop-filter: blur(6px);
  }

  .dialog {
    width: min(640px, calc(100vw - 48px));
    max-height: calc(100vh - 48px);
    overflow-y: auto;
    padding: 18px;
    border-radius: 13px;
    border: 1px solid var(--border-strong);
    background: var(--bg-elev);
    box-shadow: var(--shadow-2);
  }

  header {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-bottom: 14px;
  }

  h2 {
    flex: 1;
    min-width: 0;
    margin: 0;
    font-family: var(--font-display);
    font-size: 14px;
    font-weight: 600;
    color: var(--text);
  }

  .icon-btn svg {
    width: 10px;
    height: 10px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.3;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .grid {
    display: grid;
    grid-template-columns: 104px minmax(0, 1fr);
    gap: 8px 14px;
    padding: 12px;
    border-radius: 9px;
    border: 1px solid var(--border);
    background: var(--bg-input);
    font-size: 12px;
  }

  .key {
    color: var(--text-faint);
  }

  .value {
    color: var(--text);
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .mono {
    font-family: var(--font-mono);
    font-size: 11px;
  }

  .hash {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 10.5px;
  }

  .icon-btn.tiny {
    width: 20px;
    height: 20px;
    flex: none;
  }

  .icon-btn.tiny svg {
    width: 12px;
    height: 12px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.2;
  }

  .state {
    padding: 18px 4px;
    font-size: 12px;
    color: var(--text-faint);
  }

  .state.error {
    color: var(--danger);
  }

  footer {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 14px;
    padding-top: 14px;
    border-top: 1px solid var(--border);
  }

  .spacer {
    flex: 1;
  }
</style>
