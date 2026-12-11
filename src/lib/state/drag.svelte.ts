class DragStore {
  active = $state(false);
  x = $state(0);
  y = $state(0);
  count = $state(0);
  over = $state<string | null>(null);
  outbound = false;
  paths: string[] = [];

  begin(paths: string[]) {
    this.paths = [...paths];
    this.count = paths.length;
    this.active = true;
  }

  reset() {
    this.active = false;
    this.over = null;
    this.paths = [];
    this.count = 0;
  }
}

export const drag = new DragStore();
