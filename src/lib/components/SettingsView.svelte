<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import { getVersion } from "@tauri-apps/api/app";
  import { COMMANDS, commandLabel, formatBinding, keysFor, normalizeKey } from "../commands";
  import { configDir, openPath, systemInfo, type SystemInfo } from "../ipc/api";
  import { dialog } from "../state/dialog.svelte";
  import { integration } from "../state/integration.svelte";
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
  import { REPO_URL, RELEASES_URL, fetchLatestVersion, isNewer } from "../updates";
  import { copyText } from "../util/clipboard";
  import { formatBytes } from "../util/format";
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

  let section = $state<SectionId>("appearance");
  let query = $state("");

  let currentVersion = $state("0.3.0");
  let system = $state<SystemInfo | null>(null);
  let checking = $state(false);
  let updateNote = $state("");
  let recordingId = $state<string | null>(null);
  let recordConflict = $state("");
  let macroStep = $state<Record<string, string>>({});

  const q = $derived(query.trim().toLowerCase());
  const groups = $derived(
    [...new Set(COMMANDS.map((command) => command.group))].map((name) => ({
      name,
      commands: COMMANDS.filter((command) => command.group === name),
    })),
  );
  const updateAvailable = $derived(
    !!settings.data.latestVersion && isNewer(settings.data.latestVersion, currentVersion),
  );

  onMount(async () => {
    currentVersion = await getVersion().catch(() => "0.3.0");
    system = await systemInfo().catch(() => null);
    if (settings.data.latestVersion) {
      updateNote = isNewer(settings.data.latestVersion, currentVersion)
        ? `Update available: ${settings.data.latestVersion}`
        : "You are up to date.";
    }
  });

  onDestroy(() => {
    if (ui.recordingShortcut) stopRecording();
  });

  $effect(() => {
    if (!q) return;
    if (KEYWORDS[section].includes(q)) return;
    const first = SECTIONS.find((entry) => KEYWORDS[entry.id].includes(q));
    if (first) section = first.id;
  });

  function openUrl(url: string) {
    void openPath(url).catch(() => ui.notify("Could not open the link"));
  }

  async function checkUpdates(manual = false) {
    checking = true;
    updateNote = "";
    try {
      const latest = await fetchLatestVersion();
      if (!latest) throw new Error("No release found");
      settings.data.latestVersion = latest;
      settings.data.lastUpdateCheck = Date.now();
      if (isNewer(latest, currentVersion)) settings.data.updateNotified = latest;
      settings.saveSoon();
      updateNote = isNewer(latest, currentVersion)
        ? `Update available: ${latest}`
        : "You are up to date.";
    } catch {
      if (manual) updateNote = "Could not reach GitHub.";
    } finally {
      checking = false;
    }
  }

  function copyDiagnostics() {
    const lines = [
      `NexFile ${currentVersion}`,
      system ? `${system.os} (${system.build})` : "",
      system ? `CPU: ${system.cpu} (${system.cores} cores)` : "",
      system ? `RAM: ${formatBytes(system.memory)}` : "",
      system?.webview2 ? `WebView2 ${system.webview2}` : "",
      system ? `Architecture: ${system.arch}` : "",
    ].filter(Boolean);
    void copyText(lines.join("\n")).then((ok) => {
      ui.notify(ok ? "System info copied" : "Could not copy system info");
    });
  }

  function conflictFor(binding: string, ignoreId: string): string | null {
    for (const command of COMMANDS) {
      if (command.id === ignoreId) continue;
      if (keysFor(command, settings.data.keybindings).includes(binding)) {
        return command.label;
      }
    }
    for (const macro of settings.data.macros) {
      if (`macro:${macro.id}` !== ignoreId && macro.keys.includes(binding)) {
        return macro.name;
      }
    }
    return null;
  }

  function startRecording(id: string) {
    recordingId = id;
    recordConflict = "";
    ui.recordingShortcut = true;
  }

  function stopRecording() {
    recordingId = null;
    recordConflict = "";
    ui.recordingShortcut = false;
  }

  function setBinding(id: string, keys: string[]) {
    if (id.startsWith("macro:")) {
      const macro = settings.data.macros.find((entry) => entry.id === id.slice(6));
      if (macro) {
        macro.keys = keys;
        settings.saveSoon();
      }
      return;
    }
    const command = COMMANDS.find((entry) => entry.id === id);
    if (!command) return;
    if (JSON.stringify(keys) === JSON.stringify(command.defaults)) {
      delete settings.data.keybindings[id];
    } else {
      settings.data.keybindings[id] = keys;
    }
    settings.saveSoon();
  }

  function onRecordKey(event: KeyboardEvent) {
    if (!recordingId) return;
    event.preventDefault();
    event.stopPropagation();
    if (event.key === "Escape") {
      stopRecording();
      return;
    }
    if (event.key === "Backspace" && !event.ctrlKey && !event.altKey) {
      setBinding(recordingId, []);
      stopRecording();
      return;
    }
    const binding = normalizeKey(event);
    if (!binding) return;
    const conflict = conflictFor(binding, recordingId);
    if (conflict) {
      recordConflict = `Already used by ${conflict}`;
      return;
    }
    setBinding(recordingId, [binding]);
    stopRecording();
  }

  function resetBinding(id: string) {
    setBinding(id, []);
  }

  function resetAllBindings() {
    settings.data.keybindings = {};
    for (const macro of settings.data.macros) macro.keys = [];
    settings.saveSoon();
    ui.notify("Shortcuts reset");
  }

  function addMacro() {
    dialog.prompt({
      title: "New macro",
      label: "Macro name",
      value: "Macro",
      submitLabel: "Create",
      onSubmit: (name) => {
        settings.data.macros.push({
          id: crypto.randomUUID(),
          name,
          steps: [],
          keys: [],
        });
        settings.saveSoon();
      },
    });
  }

  function removeMacro(id: string) {
    settings.data.macros = settings.data.macros.filter((macro) => macro.id !== id);
    settings.saveSoon();
  }

  function addStep(id: string) {
    const macro = settings.data.macros.find((entry) => entry.id === id);
    const step = macroStep[id];
    if (!macro || !step) return;
    macro.steps.push(step);
    settings.saveSoon();
  }

  function removeStep(id: string, index: number) {
    const macro = settings.data.macros.find((entry) => entry.id === id);
    if (!macro) return;
    macro.steps.splice(index, 1);
    settings.saveSoon();
  }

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

<svelte:window onkeydowncapture={onRecordKey} />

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
      <span class="version">NexFile {currentVersion}</span>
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

          <div class="row">
            <div class="meta">
              <span class="label">UI scale</span>
              <span class="hint">Zooms the whole interface. 100% is the default.</span>
            </div>
            <div class="control scale-control">
              <input
                class="range"
                type="range"
                min="80"
                max="150"
                step="5"
                aria-label="UI scale"
                value={Math.round(settings.data.uiScale * 100)}
                oninput={(event) =>
                  settings.set("uiScale", Number(event.currentTarget.value) / 100)}
              />
              <button
                class="scale-value"
                title="Reset to 100%"
                onclick={() => settings.set("uiScale", 1)}
              >
                {Math.round(settings.data.uiScale * 100)}%
              </button>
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
          {#if recordConflict}<p class="error">{recordConflict}</p>{/if}
          <div class="keys">
            {#each groups as group (group.name)}
              <div class="key-group-title">{group.name}</div>
              {#each group.commands as command (command.id)}
                <div class="key-row">
                  <span class="key-action">{command.label}</span>
                  <span class="binding">
                    {keysFor(command, settings.data.keybindings).map(formatBinding).join(" / ") ||
                      "Unassigned"}
                  </span>
                  <button class="btn tiny" onclick={() => startRecording(command.id)}>
                    {recordingId === command.id ? "Press a key…" : "Record"}
                  </button>
                  <button class="btn tiny" onclick={() => resetBinding(command.id)}>Reset</button>
                </div>
              {/each}
            {/each}
          </div>
          <div class="row">
            <div class="meta">
              <span class="label">Reset all shortcuts</span>
              <span class="hint">Restore every binding to its default.</span>
            </div>
            <div class="control">
              <button class="btn" onclick={resetAllBindings}>Reset all</button>
            </div>
          </div>
        </section>

        <section class="group">
          <h2>Macros</h2>
          {#each settings.data.macros as macro (macro.id)}
            <div class="macro">
              <div class="macro-head">
                <span class="label">{macro.name}</span>
                <span class="binding">
                  {macro.keys.map(formatBinding).join(" / ") || "Unassigned"}
                </span>
                <button class="btn tiny" onclick={() => startRecording(`macro:${macro.id}`)}>
                  {recordingId === `macro:${macro.id}` ? "Press a key…" : "Record"}
                </button>
                <button class="btn tiny" onclick={() => removeMacro(macro.id)}>Delete</button>
              </div>
              <div class="macro-steps">
                {#each macro.steps as step, index (index)}
                  <span class="step">
                    {commandLabel(step)}
                    <button aria-label="Remove step" onclick={() => removeStep(macro.id, index)}>
                      ×
                    </button>
                  </span>
                {/each}
                {#if !macro.steps.length}<span class="hint">No steps yet.</span>{/if}
              </div>
              <div class="macro-add">
                <select
                  class="select"
                  value={macroStep[macro.id] ?? ""}
                  onchange={(event) => (macroStep[macro.id] = event.currentTarget.value)}
                >
                  <option value="">Add step…</option>
                  {#each COMMANDS as command (command.id)}
                    <option value={command.id}>{command.label}</option>
                  {/each}
                </select>
                <button class="btn tiny" onclick={() => addStep(macro.id)}>Add</button>
              </div>
            </div>
          {/each}
          <div class="row">
            <div class="meta">
              <span class="label">New macro</span>
              <span class="hint">
                Runs a sequence of NexFile commands. Dialog commands open their dialog.
              </span>
            </div>
            <div class="control">
              <button class="btn" onclick={addMacro}>Add macro</button>
            </div>
          </div>
        </section>
      {:else if section === "advanced"}
        <section class="group">
          <h2>Windows</h2>
          <div class="row">
            <div class="meta">
              <span class="label">Explorer integration</span>
              <span class="hint">
                Context menu entries, opening folders with NexFile, and starting with Windows.
              </span>
            </div>
            <div class="control">
              <button class="btn" onclick={() => integration.openDialog()}>Set up…</button>
            </div>
          </div>
        </section>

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
        <section class="group">
          <h2>NexFile</h2>
          <div class="row">
            <div class="meta">
              <span class="label">Version {currentVersion}</span>
              <span class="hint">Tauri 2 · Rust · Svelte 5 · MIT</span>
            </div>
            <div class="control">
              <button class="btn" onclick={() => openUrl(REPO_URL)}>GitHub</button>
            </div>
          </div>

          <div class="row">
            <div class="meta">
              <span class="label">Updates</span>
              <span class="hint">
                {settings.data.latestVersion
                  ? updateAvailable
                    ? `Update available: ${settings.data.latestVersion}`
                    : `Latest: ${settings.data.latestVersion}`
                  : "Not checked yet."}
              </span>
            </div>
            <div class="control">
              <button
                class="switch"
                class:on={settings.data.updateCheck}
                role="switch"
                aria-checked={settings.data.updateCheck}
                aria-label="Check for updates automatically"
                onclick={() => settings.set("updateCheck", !settings.data.updateCheck)}
              >
                <span></span>
              </button>
              <button class="btn" onclick={() => void checkUpdates(true)} disabled={checking}>
                {checking ? "Checking…" : "Check now"}
              </button>
              <button class="btn" onclick={() => openUrl(RELEASES_URL)}>Releases</button>
            </div>
          </div>
          {#if updateNote}<p class="note">{updateNote}</p>{/if}

          <div class="row">
            <div class="meta">
              <span class="label">System</span>
              <span class="hint">{system ? `${system.os} · ${system.build}` : "Reading…"}</span>
            </div>
            <div class="control">
              <button class="btn" onclick={copyDiagnostics}>Copy info</button>
            </div>
          </div>

          {#if system}
            <div class="keys">
              <div class="key-row">
                <span class="key-action">CPU</span>
                <span>{system.cpu} · {system.cores} cores</span>
              </div>
              <div class="key-row">
                <span class="key-action">Memory</span>
                <span>{formatBytes(system.memory)}</span>
              </div>
              <div class="key-row">
                <span class="key-action">WebView2</span>
                <span>{system.webview2 ?? "Unknown"}</span>
              </div>
              <div class="key-row">
                <span class="key-action">Architecture</span>
                <span>{system.arch}</span>
              </div>
            </div>
          {/if}

          <div class="keys">
            <div class="key-row">
              <span class="key-action">Credits</span>
              <span>
                Tauri, Svelte, Rust, Fontsource (Inter, Geist, IBM Plex Sans, JetBrains Mono)
              </span>
            </div>
            <div class="key-row">
              <span class="key-action">Licenses</span>
              <span>MIT · bundled fonts SIL OFL 1.1</span>
            </div>
          </div>

          <p class="note">
            Local-first: no account or telemetry. The only network request is the optional GitHub
            update check.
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
    padding: 12px 18px;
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
    padding: 18px;
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .group {
    flex: 0 0 auto;
    border: 1px solid var(--border);
    border-radius: 10px;
    background: color-mix(in srgb, var(--bg-panel) 70%, transparent);
    overflow: hidden;
  }

  .group h2 {
    margin: 0;
    padding: 10px 16px;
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
    gap: 16px;
    padding: 12px 16px;
    border-top: 1px solid var(--border);
    flex-wrap: wrap;
    row-gap: 8px;
  }

  .row:first-of-type {
    border-top: 0;
  }

  .meta {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
    flex: 1 1 240px;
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
    justify-content: flex-end;
    gap: 8px;
    flex: 0 0 auto;
    max-width: 60%;
    flex-wrap: wrap;
    row-gap: 6px;
  }

  .control.wide {
    min-width: 0;
  }

  .scale-control {
    gap: 10px;
  }

  .scale-value {
    min-width: 46px;
    height: 24px;
    padding: 0 8px;
    border-radius: 6px;
    border: 1px solid var(--border);
    background: var(--bg-input);
    color: var(--text-dim);
    font-size: 10.5px;
    font-variant-numeric: tabular-nums;
  }

  .scale-value:hover {
    border-color: var(--border-strong);
    color: var(--text);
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
    width: 160px;
    max-width: 100%;
    accent-color: var(--accent);
  }

  .keys {
    display: flex;
    flex-direction: column;
  }

  .key-group-title {
    padding: 10px 14px 4px;
    font-size: 10px;
    font-weight: 600;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--text-faint);
  }

  .binding {
    display: inline-flex;
    align-items: center;
    min-width: 110px;
    justify-content: flex-end;
    font-size: 10.5px;
    color: var(--text-dim);
    font-family: var(--font-mono);
  }

  .btn.tiny {
    height: 22px;
    padding: 0 8px;
    font-size: 10.5px;
    flex: none;
  }

  .macro {
    padding: 10px 14px;
    border-top: 1px solid var(--border);
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .macro-head {
    display: flex;
    align-items: center;
    gap: 10px;
    flex-wrap: wrap;
    row-gap: 6px;
  }

  .macro-head .label {
    flex: 1;
  }

  .macro-steps {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    min-height: 20px;
    align-items: center;
  }

  .step {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 3px 6px 3px 8px;
    border-radius: 6px;
    border: 1px solid var(--border);
    background: var(--bg-input);
    font-size: 10.5px;
    color: var(--text-dim);
  }

  .step button {
    color: var(--text-faint);
    font-size: 12px;
    line-height: 1;
    padding: 0 2px;
  }

  .step button:hover {
    color: var(--text);
  }

  .macro-add {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .macro-add .select {
    height: 24px;
    min-width: 190px;
    font-size: 10.5px;
  }

  .error {
    margin: 8px 14px 0;
    font-size: 11px;
    color: var(--danger);
  }

  .key-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 7px 14px;
    border-top: 1px solid var(--border);
    font-size: 12px;
    flex-wrap: wrap;
    row-gap: 6px;
  }

  .key-row:first-child {
    border-top: 0;
  }

  .key-action {
    color: var(--text-dim);
  }

  .note {
    margin: 0;
    padding: 10px 14px 14px;
    font-size: 11px;
    line-height: 1.5;
    color: var(--text-faint);
  }

  @media (max-width: 900px) {
    .row {
      align-items: flex-start;
    }

    .control {
      max-width: 100%;
      justify-content: flex-start;
    }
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
