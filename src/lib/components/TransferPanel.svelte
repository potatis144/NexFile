<script lang="ts">
  import { transfers, type TransferJob } from "../state/transfers.svelte";
  import { basename, formatBytes } from "../util/format";

  function percent(job: TransferJob): number {
    if (job.done) return 100;
    if (job.bytesTotal > 0) return Math.min(100, (job.bytesDone / job.bytesTotal) * 100);
    if (job.filesTotal > 0) return Math.min(100, (job.filesDone / job.filesTotal) * 100);
    return 0;
  }

  function etaText(seconds: number): string {
    if (!seconds) return "";
    if (seconds < 60) return `${Math.max(1, Math.ceil(seconds))}s left`;
    const minutes = Math.floor(seconds / 60);
    return `${minutes}m ${Math.ceil(seconds % 60)}s left`;
  }
</script>

{#if transfers.panelOpen && transfers.jobs.length}
  <section class="panel" class:minimized={transfers.minimized} aria-label="Transfers">
    <header>
      <button
        class="icon-btn tiny"
        title={transfers.minimized ? "Expand" : "Collapse"}
        aria-label={transfers.minimized ? "Expand transfers" : "Collapse transfers"}
        onclick={() => (transfers.minimized = !transfers.minimized)}
      >
        <svg viewBox="0 0 12 12" aria-hidden="true" class:flip={transfers.minimized}>
          <path d="M2.5 4.5L6 8l3.5-3.5" />
        </svg>
      </button>
      <span class="title">Transfers</span>
      <span class="badge">{transfers.activeCount || transfers.jobs.length}</span>
      <span class="spacer"></span>
      <button
        class="icon-btn tiny"
        title="Clear finished transfers"
        aria-label="Clear finished transfers"
        onclick={() => transfers.clearFinished()}
      >
        <svg viewBox="0 0 12 12" aria-hidden="true"><path d="M2.5 2.5l7 7M9.5 2.5l-7 7" /></svg>
      </button>
    </header>

    {#if !transfers.minimized}
      <div class="jobs">
        {#each transfers.jobs as job (job.id)}
          <div class="job" class:done={job.done}>
            <div class="job-head">
              <span class="verb truncate">
                {job.kind === "move" ? "Moving" : "Copying"}
                {#if job.dest}
                  to {basename(job.dest)}
                {/if}
              </span>
              <span class="pct">{Math.round(percent(job))}%</span>
            </div>

            <div class="bar" class:pending={job.phase === "scanning" && !job.done}>
              <span style={`width:${percent(job)}%`}></span>
            </div>

            <div class="meta">
              {#if job.done}
                <span class:error={job.errors.length > 0 && !job.canceled}>
                  {job.canceled
                    ? "Canceled"
                    : job.errors.length
                      ? `${job.errors.length} error${job.errors.length === 1 ? "" : "s"}`
                      : "Done"}
                </span>
              {:else if job.phase === "scanning"}
                <span>Preparing…</span>
              {:else}
                <span class="truncate file">{job.current ? basename(job.current) : ""}</span>
              {/if}

              <span class="spacer"></span>

              {#if job.bytesTotal > 0}
                <span>{formatBytes(job.bytesDone)} / {formatBytes(job.bytesTotal)}</span>
              {/if}
              {#if !job.done && job.speed > 0}
                <span>{formatBytes(job.speed)}/s</span>
              {/if}
              {#if !job.done && job.eta > 0}
                <span>{etaText(job.eta)}</span>
              {/if}
            </div>

            {#if job.done && job.errors.length}
              <p class="error-line truncate" title={job.errors.join("\n")}>{job.errors[0]}</p>
            {/if}

            {#if !job.done}
              <div class="controls">
                <button
                  class="icon-btn tiny"
                  title={job.paused ? "Resume" : "Pause"}
                  aria-label={job.paused ? "Resume" : "Pause"}
                  onclick={() => transfers.togglePause(job.id)}
                >
                  {#if job.paused}
                    <svg viewBox="0 0 12 12" aria-hidden="true"><path d="M3 2l7 4-7 4z" /></svg>
                  {:else}
                    <svg viewBox="0 0 12 12" aria-hidden="true">
                      <path d="M3 2v8M9 2v8" />
                    </svg>
                  {/if}
                </button>
                <button
                  class="icon-btn tiny"
                  title="Cancel"
                  aria-label="Cancel transfer"
                  onclick={() => transfers.cancel(job.id)}
                >
                  <svg viewBox="0 0 12 12" aria-hidden="true"><path d="M2.5 2.5l7 7M9.5 2.5l-7 7" /></svg>
                </button>
              </div>
            {/if}
          </div>
        {/each}
      </div>
    {/if}
  </section>
{/if}

<style>
  .panel {
    position: fixed;
    right: 14px;
    bottom: 36px;
    z-index: 45;
    width: 352px;
    border-radius: 11px;
    border: 1px solid var(--border-strong);
    background: color-mix(in srgb, var(--bg-elev) 92%, transparent);
    backdrop-filter: blur(14px);
    box-shadow: var(--shadow-2);
    overflow: hidden;
    animation: slide 150ms var(--ease);
  }

  .panel.minimized {
    width: 190px;
  }

  header {
    display: flex;
    align-items: center;
    gap: 7px;
    height: 34px;
    padding: 0 8px;
    border-bottom: 1px solid var(--border);
    background: color-mix(in srgb, var(--bg-panel) 60%, transparent);
  }

  .panel.minimized header {
    border-bottom: 0;
  }

  .title {
    font-size: 11.5px;
    font-weight: 600;
    color: var(--text);
  }

  .badge {
    min-width: 16px;
    height: 16px;
    padding: 0 5px;
    border-radius: 8px;
    background: var(--accent-soft);
    color: var(--accent);
    font-size: 9.5px;
    font-weight: 600;
    display: grid;
    place-items: center;
  }

  .spacer {
    flex: 1;
  }

  .icon-btn.tiny {
    width: 20px;
    height: 20px;
  }

  .icon-btn.tiny svg {
    width: 10px;
    height: 10px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.4;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .icon-btn.tiny svg.flip {
    transform: rotate(-90deg);
  }

  .jobs {
    max-height: 320px;
    overflow-y: auto;
    padding: 8px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .job {
    position: relative;
    padding: 8px 9px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: color-mix(in srgb, var(--bg-input) 70%, transparent);
  }

  .job.done {
    opacity: 0.9;
  }

  .job-head {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 11.5px;
    color: var(--text);
  }

  .verb {
    flex: 1;
    min-width: 0;
  }

  .pct {
    flex: none;
    font-size: 10.5px;
    color: var(--text-dim);
    font-variant-numeric: tabular-nums;
  }

  .bar {
    position: relative;
    height: 4px;
    margin: 7px 0 6px;
    border-radius: 3px;
    background: var(--bg-active);
    overflow: hidden;
  }

  .bar span {
    display: block;
    height: 100%;
    border-radius: 3px;
    background: var(--accent);
    transition: width 140ms linear;
  }

  .bar.pending span {
    width: 40% !important;
    animation: slide-bar 1.2s ease-in-out infinite;
  }

  .meta {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 10px;
    color: var(--text-faint);
    font-variant-numeric: tabular-nums;
  }

  .meta .file {
    max-width: 130px;
  }

  .meta .error {
    color: var(--danger);
  }

  .error-line {
    margin: 5px 0 0;
    font-size: 10px;
    color: var(--danger);
  }

  .controls {
    position: absolute;
    top: 5px;
    right: 5px;
    display: flex;
    gap: 1px;
    opacity: 0;
    transition: opacity var(--dur) var(--ease);
  }

  .job:hover .controls {
    opacity: 1;
  }

  @keyframes slide {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
  }

  @keyframes slide-bar {
    0% {
      transform: translateX(-110%);
    }
    100% {
      transform: translateX(260%);
    }
  }
</style>
