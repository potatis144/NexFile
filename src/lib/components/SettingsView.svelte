<script lang="ts">
  import { configDir, openPath } from "../ipc/api";
  import { dialog } from "../state/dialog.svelte";
  import { settings, MONO_FONT_OPTIONS, UI_FONT_OPTIONS } from "../state/settings.svelte";
  import type {
    ConflictDefault,
    DeleteMode,
    DragAction,
    IconStyle,
    MonoFont,
    StartPanes,
    ThemeMode,
    Tone,
    UiFont,
  } from "../state/settings.svelte";
  import { ui } from "../state/ui.svelte";
  import { workspace } from "../state/workspace.svelte";
  import { copyText } from "../util/clipboard";
  import Segmented from "./Segmented.svelte";

  type SectionId = "appearance" | "behavior" | "keys" | "advanced" | "about";

  const SECTIONS: Array<{ id: SectionId; label: string }> = [
    { id: "appearance", label: "Appearance" },
    { id: "behavior", label: "Behavior" },
    { id: "keys", label: "Keyboard" },
    { id: "advanced", label: "Advanced" },
    { id: "about", label: "About" },
  ];

  const KEYWORDS: Record<SectionId, string> = {
    appearance: "appearance theme dark light tone oled nord warm accent colour color font icon density transparency animation effect motion",
    behavior: "behavior click delete recycle conflict replace skip keep drag move copy session watcher layout sidebar panes hidden",
    keys: "keyboard shortcuts keys hotkeys",
    advanced: "advanced config folder reset copy json settings",
    about: "about version build stack",
  };

  const ACCENTS = ["#4cc2ff", "#7ee787", "#ffb86c", "#ff7eb6", "#b39dff", "#ff6b6b"];

  const SHORTCUTS: Array<{ keys: string; action: string }> = [
    { keys: "Ctrl+K", action: "Command palette" },
    { keys: "Ctrl+,", action: "Settings" },
    { keys: "Ctrl+L", action: "Edit the path" },
    { keys: "Ctrl+F", action: "Filter the current folder" },
    { keys: "Ctrl+T / Ctrl+W", action: "New / close tab" },
    { keys: "Ctrl+\\", action: "Split pane" },
    { keys: "Ctrl+Tab / Tab", action: "Switch pane" },
    { keys: "Alt+← / → / ↑", action: "Back / forward / parent" },
    { keys: "Enter", action: "Open" },
    { keys: "F2", action: "Rename" },
    { keys: "Del / Shift+Del", action: "Delete / delete permanently" },
    { keys: "Ctrl+C / X / V", action: "Copy / cut / paste" },
    { keys: "Ctrl+Shift+N", action: "New folder" },
    { keys: "F5", action: "Refresh" },
  ];

  let section = $state<SectionId>("appearance");
  let query = $state("");

  const q = $derived(query.trim().toLowerCase());

  $effect(() => {
    if (!q) return;
    if (KEYWORDS[section].includes(q)) return;
    const first = SECTIONS.find((entry) => KEYWORDS[entry.id].includes(q));
    if (first) section = first.id;
  });

  function openConfigFolder() {
    void configDir()
      .then((path) => openPath(path))
      .catch((error) => ui.notify(typeof error === "string" ? error : "Could not open the settings folder"));
  }

  function copySettings() {
    const text = JSON.stringify($state.snapshot(settings.data), null, 2);
    void copyText(text).then((ok) => {
      ui.notify(ok ? "Settings copied to the clipboard" : "Could not copy settings");
    });
  }

  function resetPreferences() {
    dialog.confirm({
      title: "Reset preferences?",
      message: "Theme, behavior and layout settings return to their defaults. Favorites are kept.",
      confirmLabel: "Reset",
      danger: true,
      onConfirm: () => {
        settings.resetPreferences();
        ui.notify("Preferences reset");
      },
    });
  }
</script>

<div class="settings">
  <aside class="rail">
    <span class="rail-title">Settings</span>
    {#each SECTIONS as entry (entry.id)}
      {#if !q || KEYWORDS[entry.id].includes(q)}
        <button class:active={section === entry.id} onclick={() => (section = entry.id)}>
          <span class="rail-dot"></span>
          {entry.label}
        </button>
      {/if}
    {/each}
    <span class="spacer"></span>
    <button class="btn back" onclick={() => workspace.closeSettings()}>Back to files</button>
  </aside>

  <div class="content">
    <header class="top">
      <input class="field search" bind:value={query} placeholder="Search settings" spellcheck="false" aria-label="Search settings" />
      <span class="version">NexFile 0.1.0</span>
    </header>

    <div class="scroll">
      {#if section === "appearance"}
        <section class="group">
          <h2>Theme</h2>

          <div class="row">
            <div class="meta">
              <span class="label">Mode</span>
              <span class="hint">Follow Windows or force light or dark.</span>
            </div>
            <div class="control">
              <Segmented
                value={settings.data.theme}
                options={[
                  { value: "system", label: "System" },
                  { value: "light", label: "Light" },
                  { value: "dark", label: "Dark" },
                ]}
                onchange={(value) => settings.setTheme(value as ThemeMode)}
              />
            </div>
          </div>

          <div class="row">
            <div class="meta">
              <span class="label">Tone</span>
              <span class="hint">Surface palette used in dark mode.</span>
            </div>
            <div class="control">
              <Segmented
                value={settings.data.tone}
                options={[
                  { value: "default", label: "Default" },
                  { value: "oled", label: "OLED" },
                  { value: "nord", label: "Nord" },
                  { value: "warm", label: "Warm" },
                ]}
                onchange={(value) => settings.set("tone", value as Tone)}
              />
            </div>
          </div>

          <div class="row">
            <div class="meta">
              <span class="label">Accent</span>
              <span class="hint">Used for selection, focus and highlights.</span>
            </div>
            <div class="control accent-control">
              <button
                class="switch"
                class:on={settings.data.useWindowsAccent}
                role="switch"
                aria-checked={settings.data.useWindowsAccent}
                aria-label="Use the Windows accent color"
                onclick={() =>
                  settings.set("useWindowsAccent", !settings.data.useWindowsAccent)}
                title="Use the Windows accent color"
              >
                <span></span>
              </button>
              <span class="small">Windows</span>
              <div class="swatches">
                {#each ACCENTS as color (color)}
                  <button
                    class="swatch"
                    class:active={!settings.data.useWindowsAccent &&
                      settings.data.accent.toLowerCase() === color}
                    style={`background:${color}`}
                    title={color}
                    aria-label={`Use accent ${color}`}
                    onclick={() => {
                      settings.set("accent", color);
                      settings.set("useWindowsAccent", false);
                    }}
                  ></button>
                {/each}
                <input
                  class="color"
                  type="color"
                  value={settings.data.accent}
                  title="Custom accent"
                  aria-label="Custom accent color"
                  oninput={(event) => {
                    settings.set("accent", event.currentTarget.value);
                    settings.set("useWindowsAccent", false);
                  }}
                />
              </div>
            </div>
          </div>

          <div class="row">
            <div class="meta">
              <span class="label">Density</span>
              <span class="hint">Row height in file lists.</span>
            </div>
            <div class="control">
              <Segmented
                value={String(settings.data.rowHeight)}
                options={[
                  { value: "24", label: "Compact" },
                  { value: "30", label: "Comfy" },
                  { value: "36", label: "Spacious" },
                ]}
                onchange={(value) => settings.set("rowHeight", Number(value))}
              />
            </div>
          </div>
        </section>

        <section class="group">
          <h2>Typography</h2>

          <div class="row">
            <div class="meta">
              <span class="label">Interface font</span>
              <span class="hint">Used across tabs, lists and dialogs.</span>
            </div>
            <div class="control">
              <select
                class="select"
                value={settings.data.uiFont}
                onchange={(event) => settings.set("uiFont", event.currentTarget.value as UiFont)}
              >
                {#each UI_FONT_OPTIONS as option (option.value)}
                  <option value={option.value}>{option.label}</option>
                {/each}
              </select>
            </div>
          </div>

          <div class="row">
            <div class="meta">
              <span class="label">Monospace font</span>
              <span class="hint">Paths, properties and code previews.</span>
            </div>
            <div class="control">
              <select
                class="select"
                value={settings.data.monoFont}
                onchange={(event) => settings.set("monoFont", event.currentTarget.value as MonoFont)}
              >
                {#each MONO_FONT_OPTIONS as option (option.value)}
                  <option value={option.value}>{option.label}</option>
                {/each}
              </select>
            </div>
          </div>
        </section>

        <section class="group">
          <h2>Icons & effects</h2>

          <div class="row">
            <div class="meta">
              <span class="label">File icons</span>
              <span class="hint">Windows shell icons or NexFile's colored line set.</span>
            </div>
            <div class="control">
              <Segmented
                value={settings.data.iconStyle}
                options={[
                  { value: "shell", label: "Windows" },
                  { value: "line", label: "NexFile" },
                ]}
                onchange={(value) => settings.set("iconStyle", value as IconStyle)}
              />
            </div>
          </div>

          <div class="row">
            <div class="meta">
              <span class="label">Window transparency</span>
              <span class="hint">Show the Mica backdrop through panels when available.</span>
            </div>
            <div class="control">
              <button
                class="switch"
                class:on={settings.data.transparency}
                role="switch"
                aria-checked={settings.data.transparency}
                aria-label="Window transparency"
                onclick={() => settings.set("transparency", !settings.data.transparency)}
              >
                <span></span>
              </button>
            </div>
          </div>

          <div class="row">
            <div class="meta">
              <span class="label">Animations</span>
              <span class="hint">Transitions on menus, panels and dialogs.</span>
            </div>
            <div class="control">
              <button
                class="switch"
                class:on={settings.data.animations}
                role="switch"
                aria-checked={settings.data.animations}
                aria-label="Animations"
                onclick={() => settings.set("animations", !settings.data.animations)}
              >
                <span></span>
              </button>
            </div>
          </div>
        </section>
      {:else if section === "behavior"}
        <section class="group">
          <h2>Mouse</h2>

          <div class="row">
            <div class="meta">
              <span class="label">Single-click to open</span>
              <span class="hint">Open files and folders with one click instead of a double-click.</span>
            </div>
            <div class="control">
              <button
                class="switch"
                class:on={settings.data.singleClickOpen}
                role="switch"
                aria-checked={settings.data.singleClickOpen}
                aria-label="Single-click to open"
                onclick={() => settings.set("singleClickOpen", !settings.data.singleClickOpen)}
              >
                <span></span>
              </button>
            </div>
          </div>

          <div class="row">
            <div class="meta">
              <span class="label">Drag default</span>
              <span class="hint">Hold Ctrl while dropping to do the opposite.</span>
            </div>
            <div class="control">
              <Segmented
                value={settings.data.dragAction}
                options={[
                  { value: "move", label: "Move" },
                  { value: "copy", label: "Copy" },
                ]}
                onchange={(value) => settings.set("dragAction", value as DragAction)}
              />
            </div>
          </div>
        </section>

        <section class="group">
          <h2>Files</h2>

          <div class="row">
            <div class="meta">
              <span class="label">Show hidden and system items</span>
              <span class="hint">Windows hidden attribute files are normally skipped.</span>
            </div>
            <div class="control">
              <button
                class="switch"
                class:on={settings.data.showHidden}
                role="switch"
                aria-checked={settings.data.showHidden}
                aria-label="Show hidden and system items"
                onclick={() => settings.set("showHidden", !settings.data.showHidden)}
              >
                <span></span>
              </button>
            </div>
          </div>

          <div class="row">
            <div class="meta">
              <span class="label">Delete action</span>
              <span class="hint">Shift+Delete performs the other action.</span>
            </div>
            <div class="control">
              <Segmented
                value={settings.data.deleteMode}
                options={[
                  { value: "recycle", label: "Recycle Bin" },
                  { value: "permanent", label: "Permanent" },
                ]}
                onchange={(value) => settings.set("deleteMode", value as DeleteMode)}
              />
            </div>
          </div>

          <div class="row">
            <div class="meta">
              <span class="label">When a file already exists</span>
              <span class="hint">Default conflict policy for copy and move.</span>
            </div>
            <div class="control">
              <Segmented
                value={settings.data.conflictDefault}
                options={[
                  { value: "ask", label: "Ask" },
                  { value: "replace", label: "Replace" },
                  { value: "skip", label: "Skip" },
                  { value: "keep", label: "Keep both" },
                ]}
                onchange={(value) =>
                  settings.set("conflictDefault", value as ConflictDefault)}
              />
            </div>
          </div>

          <div class="row">
            <div class="meta">
              <span class="label">Watch folders live</span>
              <span class="hint">Refresh the list when another program changes the folder.</span>
            </div>
            <div class="control">
              <button
                class="switch"
                class:on={settings.data.watchChanges}
                role="switch"
                aria-checked={settings.data.watchChanges}
                aria-label="Watch folders live"
                onclick={() => settings.set("watchChanges", !settings.data.watchChanges)}
              >
                <span></span>
              </button>
            </div>
          </div>
        </section>

        <section class="group">
          <h2>Layout</h2>

          <div class="row">
            <div class="meta">
              <span class="label">Restore session</span>
              <span class="hint">Reopen the same panes, tabs and folders on launch.</span>
            </div>
            <div class="control">
              <button
                class="switch"
                class:on={settings.data.restoreSession}
                role="switch"
                aria-checked={settings.data.restoreSession}
                aria-label="Restore session on launch"
                onclick={() => settings.set("restoreSession", !settings.data.restoreSession)}
              >
                <span></span>
              </button>
            </div>
          </div>

          <div class="row">
            <div class="meta">
              <span class="label">Start layout</span>
              <span class="hint">Used when there is no session to restore.</span>
            </div>
            <div class="control">
              <Segmented
                value={String(settings.data.startPanes)}
                options={[
                  { value: "1", label: "1 pane" },
                  { value: "2", label: "2 panes" },
                  { value: "4", label: "4 panes" },
                ]}
                onchange={(value) => settings.set("startPanes", Number(value) as StartPanes)}
              />
            </div>
          </div>

          <div class="row">
            <div class="meta">
              <span class="label">Sidebar width</span>
              <span class="hint">{settings.data.sidebarWidth}px</span>
            </div>
            <div class="control wide">
              <input
                class="range"
                type="range"
                min="190"
                max="340"
                step="2"
                value={settings.data.sidebarWidth}
                oninput={(event) => settings.set("sidebarWidth", Number(event.currentTarget.value))}
              />
            </div>
          </div>
        </section>
      {:else if section === "keys"}
        <section class="group">
          <h2>Shortcuts</h2>
          <div class="keys">
            {#each SHORTCUTS as shortcut (shortcut.keys)}
              <div class="key-row">
                <span class="key-action">{shortcut.action}</span>
                <kbd>{shortcut.keys}</kbd>
              </div>
            {/each}
          </div>
          <p class="note">Rebinding arrives with the shortcut editor.</p>
        </section>
      {:else if section === "advanced"}
        <section class="group">
          <h2>Data</h2>
          <div class="row">
            <div class="meta">
              <span class="label">Settings folder</span>
              <span class="hint">settings.json and session.json live in local app data.</span>
            </div>
            <div class="control">
              <button class="btn" onclick={openConfigFolder}>Open folder</button>
            </div>
          </div>
          <div class="row">
            <div class="meta">
              <span class="label">Copy settings</span>
              <span class="hint">Copy the full settings JSON to the clipboard.</span>
            </div>
            <div class="control">
              <button class="btn" onclick={copySettings}>Copy JSON</button>
            </div>
          </div>
          <div class="row">
            <div class="meta">
              <span class="label">Reset preferences</span>
              <span class="hint">Restore defaults. Favorites are kept.</span>
            </div>
            <div class="control">
              <button class="btn" onclick={resetPreferences}>Reset</button>
            </div>
          </div>
        </section>
      {:else}
        <section class="group about">
          <h2>NexFile</h2>
          <p class="about-line">Version 0.1.0 · Windows 10/11 · Tauri 2 + Rust + Svelte 5</p>
          <p class="note">
            Local-first by design: no account, no telemetry, no network calls. File contents never
            leave this machine.
          </p>
          <p class="note">
            Shell icons, Mica and the Recycle Bin come from Windows. Mica requires Windows 11;
            Windows 10 falls back to solid surfaces.
          </p>
        </section>
      {/if}
    </div>
  </div>
</div>

<style>
  .settings {
    display: grid;
    grid-template-columns: 168px minmax(0, 1fr);
    flex: 1;
    min-height: 0;
    min-width: 0;
    background: var(--bg-app);
  }

  .rail {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 12px 8px 10px;
    border-right: 1px solid var(--border);
    background: color-mix(in srgb, var(--bg-panel) 60%, transparent);
    min-height: 0;
    overflow-y: auto;
  }

  .rail-title {
    padding: 0 8px 8px;
    font-family: var(--font-display);
    font-size: 12px;
    font-weight: 600;
    color: var(--text);
  }

  .rail button {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 28px;
    padding: 0 9px;
    border-radius: 6px;
    text-align: left;
    font-size: 12px;
    color: var(--text-dim);
  }

  .rail button:hover {
    background: var(--bg-hover);
    color: var(--text);
  }

  .rail button.active {
    background: var(--bg-selected);
    color: var(--text);
  }

  .rail-dot {
    width: 4px;
    height: 4px;
    border-radius: 50%;
    background: var(--text-faint);
  }

  .rail button.active .rail-dot {
    background: var(--accent);
  }

  .rail .spacer {
    flex: 1;
    min-height: 16px;
  }

  .rail .back {
    justify-content: center;
    height: 28px;
    font-size: 11px;
  }

  .content {
    display: flex;
    flex-direction: column;
    min-height: 0;
    min-width: 0;
  }

  .top {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 10px 16px;
    border-bottom: 1px solid var(--border);
  }

  .search {
    height: 28px;
    max-width: 320px;
  }

  .version {
    margin-left: auto;
    font-size: 10.5px;
    color: var(--text-faint);
    white-space: nowrap;
  }

  .scroll {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 16px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .group {
    border: 1px solid var(--border);
    border-radius: 10px;
    background: color-mix(in srgb, var(--bg-panel) 70%, transparent);
    overflow: hidden;
  }

  .group h2 {
    margin: 0;
    padding: 10px 14px;
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--text-faint);
    border-bottom: 1px solid var(--border);
    background: color-mix(in srgb, var(--bg-elev) 50%, transparent);
  }

  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 18px;
    padding: 10px 14px;
    border-top: 1px solid var(--border);
    flex-wrap: wrap;
  }

  .row:first-of-type {
    border-top: 0;
  }

  .meta {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 160px;
    flex: 1;
  }

  .label {
    font-size: 12.5px;
    color: var(--text);
  }

  .hint {
    font-size: 11px;
    color: var(--text-faint);
    line-height: 1.35;
  }

  .control {
    display: flex;
    align-items: center;
    gap: 8px;
    flex: none;
  }

  .control.wide {
    min-width: 180px;
  }

  .accent-control {
    flex-wrap: wrap;
    justify-content: flex-end;
  }

  .small {
    font-size: 10.5px;
    color: var(--text-faint);
  }

  .swatches {
    display: flex;
    align-items: center;
    gap: 5px;
  }

  .swatch {
    width: 18px;
    height: 18px;
    border-radius: 50%;
    border: 2px solid transparent;
    box-shadow: inset 0 0 0 1px rgba(0, 0, 0, 0.25);
  }

  .swatch.active {
    border-color: var(--text);
  }

  .color {
    width: 24px;
    height: 22px;
    padding: 0;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: transparent;
    cursor: pointer;
  }

  .color::-webkit-color-swatch-wrapper {
    padding: 2px;
  }

  .color::-webkit-color-swatch {
    border: 0;
    border-radius: 4px;
  }

  .select {
    height: 28px;
    min-width: 150px;
    padding: 0 8px;
    border-radius: 6px;
    border: 1px solid var(--border);
    background: var(--bg-input);
    color: var(--text);
    font-size: 11.5px;
    cursor: pointer;
  }

  .switch {
    position: relative;
    width: 34px;
    height: 19px;
    border-radius: 10px;
    background: var(--bg-active);
    border: 1px solid var(--border-strong);
    transition: background var(--dur) var(--ease);
    flex: none;
  }

  .switch span {
    position: absolute;
    top: 2px;
    left: 2px;
    width: 13px;
    height: 13px;
    border-radius: 50%;
    background: var(--text-dim);
    transition: transform var(--dur) var(--ease), background var(--dur) var(--ease);
  }

  .switch.on {
    background: var(--accent);
    border-color: transparent;
  }

  .switch.on span {
    transform: translateX(15px);
    background: var(--accent-contrast);
  }

  .range {
    width: 180px;
    accent-color: var(--accent);
  }

  .keys {
    display: flex;
    flex-direction: column;
  }

  .key-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    padding: 7px 14px;
    border-top: 1px solid var(--border);
    font-size: 12px;
  }

  .key-row:first-child {
    border-top: 0;
  }

  .key-action {
    color: var(--text-dim);
  }

  kbd {
    font-family: var(--font-ui);
    font-size: 10.5px;
    color: var(--text-dim);
    border: 1px solid var(--border);
    border-radius: 4px;
    padding: 2px 6px;
    background: var(--bg-input);
    white-space: nowrap;
  }

  .note {
    margin: 0;
    padding: 10px 14px 14px;
    font-size: 11px;
    line-height: 1.5;
    color: var(--text-faint);
  }

  .about-line {
    margin: 12px 14px 0;
    font-size: 12px;
    color: var(--text-dim);
  }

  @media (max-width: 620px) {
    .settings {
      grid-template-columns: 1fr;
    }

    .rail {
      flex-direction: row;
      flex-wrap: wrap;
      border-right: 0;
      border-bottom: 1px solid var(--border);
      padding: 8px;
    }

    .rail-title,
    .rail .spacer {
      display: none;
    }

    .rail .back {
      margin-left: auto;
    }
  }
</style>
