export interface MenuItem {
  label?: string;
  shortcut?: string;
  danger?: boolean;
  disabled?: boolean;
  separator?: boolean;
  run?: () => void;
}

export interface MenuState {
  x: number;
  y: number;
  items: MenuItem[];
}

class UiStore {
  toast = $state<string | null>(null);
  menu = $state<MenuState | null>(null);
  private timer: ReturnType<typeof setTimeout> | undefined;

  notify(message: string) {
    this.toast = message;
    if (this.timer) clearTimeout(this.timer);
    this.timer = setTimeout(() => {
      this.toast = null;
    }, 3400);
  }

  openMenu(x: number, y: number, items: MenuItem[]) {
    this.menu = { x, y, items };
  }

  closeMenu() {
    this.menu = null;
  }
}

export const ui = new UiStore();
