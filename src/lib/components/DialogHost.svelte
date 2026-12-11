<script lang="ts">
  import type { ConflictPolicy } from "../ipc/api";
  import { dialog } from "../state/dialog.svelte";
  import { basename } from "../util/format";

  let input = $state<HTMLInputElement | undefined>();
  let value = $state("");
  let choice = $state("");
  let confirmButton = $state<HTMLButtonElement | undefined>();
  let replaceButton = $state<HTMLButtonElement | undefined>();

  $effect(() => {
    const current = dialog.current;
    if (!current || current.kind !== "prompt") return;
    value = current.value;
    choice = current.choices?.[0]?.id ?? "";
    const text = current.value;
    const selectStem = current.selectStem;
    requestAnimationFrame(() => {
      input?.focus();
      if (!input) return;
      if (selectStem) {
        const dot = text.lastIndexOf(".");
        if (dot > 0) input.setSelectionRange(0, dot);
        else input.select();
      } else {
        input.select();
      }
    });
  });

  $effect(() => {
    const current = dialog.current;
    if (current?.kind === "confirm") {
      requestAnimationFrame(() => confirmButton?.focus({ preventScroll: true }));
    } else if (current?.kind === "conflicts") {
      requestAnimationFrame(() => replaceButton?.focus({ preventScroll: true }));
    }
  });

  function close() {
    dialog.close();
  }

  function cancel() {
    const current = dialog.current;
    if (current?.kind === "conflicts") current.onResolve(null);
    close();
  }

  function submitPrompt() {
    const current = dialog.current;
    if (!current || current.kind !== "prompt") return;
    const chosen = current.choices?.find((option) => option.id === choice);
    let name = value.trim();
    if (!name) return;
    if (chosen?.extension && !name.includes(".")) name += chosen.extension;
    close();
    current.onSubmit(name);
  }

  function selectStem() {
    requestAnimationFrame(() => {
      const element = input;
      if (!element) return;
      element.focus();
      const dot = value.lastIndexOf(".");
      if (dot > 0) element.setSelectionRange(0, dot);
      else element.select();
    });
  }

  function choose(id: string) {
    const current = dialog.current;
    if (!current || current.kind !== "prompt" || !current.choices) return;
    const next = current.choices.find((option) => option.id === id);
    if (!next) return;
    const previous = current.choices.find((option) => option.id === choice);
    let stem = value.trim();
    if (
      previous?.extension &&
      stem.toLowerCase().endsWith(previous.extension.toLowerCase())
    ) {
      stem = stem.slice(0, -previous.extension.length);
    }
    if (next.extension) {
      const dot = stem.lastIndexOf(".");
      if (dot > 0) stem = stem.slice(0, dot);
      value = `${stem || "New file"}${next.extension}`;
    } else {
      value = stem;
    }
    choice = id;
    selectStem();
  }

  function confirm() {
    const current = dialog.current;
    if (!current || current.kind !== "confirm") return;
    close();
    current.onConfirm();
  }

  function resolve(policy: ConflictPolicy | null) {
    const current = dialog.current;
    if (!current || current.kind !== "conflicts") return;
    close();
    current.onResolve(policy);
  }

  function onWindowKeydown(event: KeyboardEvent) {
    const current = dialog.current;
    if (!current) return;
    if (event.key === "Escape") {
      event.preventDefault();
      cancel();
      return;
    }
    if (event.key !== "Enter") return;
    const target = event.target as HTMLElement | null;
    if (target?.closest("button")) return;
    if (current.kind === "confirm") {
      event.preventDefault();
      confirm();
    } else if (current.kind === "conflicts") {
      event.preventDefault();
      resolve("replace");
    } else {
      event.preventDefault();
      submitPrompt();
    }
  }
</script>

<svelte:window onkeydown={onWindowKeydown} />

{#if dialog.current}
  {@const current = dialog.current}
  <div
    class="backdrop"
    role="presentation"
    onmousedown={(event) => {
      if (event.target === event.currentTarget) cancel();
    }}
  >
    <div class="dialog" role="dialog" aria-modal="true" aria-label={current.title}>
      <h2>{current.title}</h2>

      {#if current.kind === "prompt"}
        {#if current.choices?.length}
          <span class="label" id="dialog-file-type">File type</span>
          <div class="types" role="radiogroup" aria-labelledby="dialog-file-type">
            {#each current.choices as option (option.id)}
              <button
                type="button"
                class="type"
                class:active={choice === option.id}
                role="radio"
                aria-checked={choice === option.id}
                onclick={() => choose(option.id)}
              >
                {option.label}
              </button>
            {/each}
          </div>
        {/if}
        <label class="label" for="dialog-input">{current.label}</label>
        <input
          id="dialog-input"
          class="field"
          bind:this={input}
          bind:value={value}
          placeholder={current.placeholder ?? ""}
          spellcheck="false"
          autocomplete="off"
          onkeydown={(event) => {
            if (event.key === "Enter") {
              event.preventDefault();
              submitPrompt();
            }
          }}
        />
        <div class="actions">
          <button class="btn" onclick={cancel}>Cancel</button>
          <button class="btn primary" onclick={submitPrompt} disabled={!value.trim()}>
            {current.submitLabel}
          </button>
        </div>
      {:else if current.kind === "confirm"}
        <p class="message">{current.message}</p>
        <div class="actions">
          <button class="btn" onclick={cancel}>Cancel</button>
          <button
            class="btn"
            class:danger={current.danger}
            bind:this={confirmButton}
            onclick={confirm}
          >
            {current.confirmLabel}
          </button>
        </div>
      {:else}
        <p class="message">
          {current.conflicts.length} item{current.conflicts.length === 1 ? "" : "s"} in this folder
          already use the same name.
        </p>
        <ul class="conflicts">
          {#each current.conflicts.slice(0, 7) as conflict (conflict)}
            <li class="truncate" title={conflict}>{basename(conflict)}</li>
          {/each}
          {#if current.conflicts.length > 7}
            <li class="more">and {current.conflicts.length - 7} more</li>
          {/if}
        </ul>
        <div class="actions wrap">
          <button class="btn" onclick={() => resolve(null)}>Cancel</button>
          <button class="btn" onclick={() => resolve("keep")}>Keep both</button>
          <button class="btn" onclick={() => resolve("skip")}>Skip existing</button>
          <button
            class="btn primary"
            bind:this={replaceButton}
            onclick={() => resolve("replace")}
          >
            Replace
          </button>
        </div>
      {/if}
    </div>
  </div>
{/if}

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 70;
    display: grid;
    place-items: center;
    padding: 24px;
    background: color-mix(in srgb, #000 34%, transparent);
    backdrop-filter: blur(6px);
    animation: fade 120ms var(--ease);
  }

  .dialog {
    width: min(440px, calc(100vw - 48px));
    padding: 20px;
    border-radius: 13px;
    border: 1px solid var(--border-strong);
    background: var(--bg-elev);
    box-shadow: var(--shadow-2);
    animation: rise 140ms var(--ease);
  }

  h2 {
    margin: 0 0 12px;
    font-family: var(--font-display);
    font-size: 14px;
    font-weight: 600;
    color: var(--text);
  }

  .label {
    display: block;
    margin-bottom: 6px;
    font-size: 11px;
    color: var(--text-dim);
  }

  .types {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
    margin-bottom: 10px;
  }

  .type {
    height: 25px;
    padding: 0 9px;
    border-radius: 7px;
    border: 1px solid var(--border);
    background: var(--bg-input);
    color: var(--text-dim);
    font-size: 11.5px;
    transition:
      background var(--dur) var(--ease),
      border-color var(--dur) var(--ease),
      color var(--dur) var(--ease);
  }

  .type:hover {
    color: var(--text);
  }

  .type.active {
    border-color: var(--accent-line);
    background: var(--bg-selected-strong);
    color: var(--text);
  }

  .message {
    margin: 0 0 6px;
    font-size: 12.5px;
    line-height: 1.5;
    color: var(--text-dim);
  }

  .conflicts {
    margin: 10px 0 16px;
    padding: 8px 10px;
    list-style: none;
    max-height: 132px;
    overflow-y: auto;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: var(--bg-input);
    font-size: 11.5px;
    color: var(--text-dim);
  }

  .conflicts li {
    padding: 2px 0;
  }

  .conflicts .more {
    color: var(--text-faint);
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 16px;
  }

  .actions.wrap {
    flex-wrap: wrap;
  }

  .btn.danger {
    border-color: color-mix(in srgb, var(--danger) 55%, transparent);
    background: color-mix(in srgb, var(--danger) 16%, transparent);
    color: var(--danger);
  }

  .btn.danger:hover {
    background: color-mix(in srgb, var(--danger) 24%, transparent);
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
