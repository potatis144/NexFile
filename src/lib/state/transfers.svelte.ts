import {
  cancelTransfer,
  pauseTransfer,
  startTransfer,
  type TransferDone,
  type TransferProgress,
  type TransferRequest,
} from "../ipc/api";

export interface TransferJob {
  id: number;
  kind: "copy" | "move";
  dest: string;
  phase: string;
  filesDone: number;
  filesTotal: number;
  bytesDone: number;
  bytesTotal: number;
  current: string;
  speed: number;
  eta: number;
  paused: boolean;
  done: boolean;
  canceled: boolean;
  errors: string[];
  sampleAt: number;
  sampleBytes: number;
}

function blankJob(id: number, kind: "copy" | "move", dest: string): TransferJob {
  return {
    id,
    kind,
    dest,
    phase: "scanning",
    filesDone: 0,
    filesTotal: 0,
    bytesDone: 0,
    bytesTotal: 0,
    current: "",
    speed: 0,
    eta: 0,
    paused: false,
    done: false,
    canceled: false,
    errors: [],
    sampleAt: performance.now(),
    sampleBytes: 0,
  };
}

class TransferStore {
  jobs = $state<TransferJob[]>([]);
  panelOpen = $state(false);
  minimized = $state(false);

  get activeCount(): number {
    return this.jobs.filter((job) => !job.done).length;
  }

  async start(request: TransferRequest) {
    const kind = request.moveItems ? "move" : "copy";
    const id = await startTransfer(request);
    let job = this.jobs.find((entry) => entry.id === id);
    if (!job) {
      job = blankJob(id, kind, request.dest);
      this.jobs = [...this.jobs, job];
    } else {
      job.kind = kind;
      job.dest = request.dest;
    }
    this.panelOpen = true;
    this.minimized = false;
    return id;
  }

  progress(update: TransferProgress) {
    let job = this.jobs.find((entry) => entry.id === update.id);
    if (!job) {
      job = blankJob(update.id, "copy", "");
      this.jobs = [...this.jobs, job];
      this.panelOpen = true;
    }

    const now = performance.now();
    const elapsed = (now - job.sampleAt) / 1000;
    if (elapsed >= 0.45 && update.bytesDone >= job.sampleBytes) {
      const instant = (update.bytesDone - job.sampleBytes) / elapsed;
      job.speed = job.speed > 0 ? job.speed * 0.65 + instant * 0.35 : instant;
      job.sampleAt = now;
      job.sampleBytes = update.bytesDone;
    }

    job.phase = update.phase;
    job.filesDone = update.filesDone;
    job.filesTotal = update.filesTotal;
    job.bytesDone = update.bytesDone;
    job.bytesTotal = update.bytesTotal;
    job.current = update.current;
    job.eta =
      job.speed > 1024 && update.bytesTotal > 0
        ? Math.max(0, (update.bytesTotal - update.bytesDone) / job.speed)
        : 0;
  }

  finish(update: TransferDone) {
    const job = this.jobs.find((entry) => entry.id === update.id);
    if (!job) return;
    job.done = true;
    job.canceled = update.canceled;
    job.errors = update.errors;
    job.phase = "done";
    job.bytesDone = Math.max(job.bytesDone, update.bytesDone);
    job.filesDone = Math.max(job.filesDone, update.filesDone);
    job.eta = 0;
    this.panelOpen = true;
  }

  async cancel(id: number) {
    await cancelTransfer(id).catch(() => {});
  }

  async togglePause(id: number) {
    const job = this.jobs.find((entry) => entry.id === id);
    if (!job || job.done) return;
    job.paused = !job.paused;
    await pauseTransfer(id, job.paused).catch(() => {});
  }

  clearFinished() {
    this.jobs = this.jobs.filter((job) => !job.done);
    if (!this.jobs.length) this.panelOpen = false;
  }
}

export const transfers = new TransferStore();
