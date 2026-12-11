export interface CommandDef {
  id: string;
  label: string;
  group: string;
  defaults: string[];
  scope: "global" | "files";
  allowInInput?: boolean;
}

export const COMMANDS: CommandDef[] = [
  { id: "palette", label: "Command palette", group: "General", defaults: ["Ctrl+K"], scope: "global", allowInInput: true },
  { id: "settings", label: "Open settings", group: "General", defaults: ["Ctrl+,"], scope: "global", allowInInput: true },
  { id: "refresh", label: "Refresh folder", group: "General", defaults: ["F5"], scope: "global" },
  { id: "toggle-hidden", label: "Toggle hidden items", group: "General", defaults: ["Ctrl+Shift+H"], scope: "global" },
  { id: "terminal", label: "Open terminal here", group: "General", defaults: ["Ctrl+Alt+T"], scope: "global" },
  { id: "copy-path", label: "Copy current path", group: "General", defaults: ["Alt+C"], scope: "global" },
  { id: "back", label: "Back", group: "Navigation", defaults: ["Alt+ArrowLeft"], scope: "global" },
  { id: "forward", label: "Forward", group: "Navigation", defaults: ["Alt+ArrowRight"], scope: "global" },
  { id: "up", label: "Parent folder", group: "Navigation", defaults: ["Alt+ArrowUp"], scope: "global" },
  { id: "mouse-back", label: "Mouse back button", group: "Mouse", defaults: ["MouseBack"], scope: "global" },
  { id: "mouse-forward", label: "Mouse forward button", group: "Mouse", defaults: ["MouseForward"], scope: "global" },
  { id: "new-tab", label: "New tab", group: "Tabs", defaults: ["Ctrl+T"], scope: "global" },
  { id: "close-tab", label: "Close tab", group: "Tabs", defaults: ["Ctrl+W"], scope: "global" },
  { id: "next-tab", label: "Next tab", group: "Tabs", defaults: ["Ctrl+Tab"], scope: "global" },
  { id: "prev-tab", label: "Previous tab", group: "Tabs", defaults: ["Ctrl+Shift+Tab"], scope: "global" },
  { id: "split-pane", label: "Split pane", group: "Tabs", defaults: ["Ctrl+\\"], scope: "global" },
  { id: "switch-pane", label: "Switch pane", group: "Tabs", defaults: ["Tab"], scope: "files" },
  { id: "copy", label: "Copy", group: "Files", defaults: ["Ctrl+C"], scope: "files" },
  { id: "cut", label: "Cut", group: "Files", defaults: ["Ctrl+X"], scope: "files" },
  { id: "paste", label: "Paste", group: "Files", defaults: ["Ctrl+V"], scope: "files" },
  { id: "delete", label: "Delete", group: "Files", defaults: ["Delete"], scope: "files" },
  { id: "delete-permanent", label: "Delete permanently", group: "Files", defaults: ["Shift+Delete"], scope: "files" },
  { id: "rename", label: "Rename", group: "Files", defaults: ["F2"], scope: "files" },
  { id: "new-folder", label: "New folder", group: "Files", defaults: ["Ctrl+Shift+N"], scope: "files" },
  { id: "new-file", label: "New file", group: "Files", defaults: ["Ctrl+N"], scope: "files" },
  { id: "select-all", label: "Select all", group: "Files", defaults: ["Ctrl+A"], scope: "files" },
  { id: "filter", label: "Filter folder", group: "Files", defaults: ["Ctrl+F"], scope: "global" },
  { id: "edit-path", label: "Edit path", group: "Files", defaults: ["Ctrl+L"], scope: "global" },
];

const PURE_MODIFIERS = new Set(["Control", "Shift", "Alt", "Meta"]);

export function normalizeKey(event: KeyboardEvent): string | null {
  if (PURE_MODIFIERS.has(event.key)) return null;
  const parts: string[] = [];
  if (event.ctrlKey || event.metaKey) parts.push("Ctrl");
  if (event.altKey) parts.push("Alt");
  if (event.shiftKey) parts.push("Shift");

  let key = event.key;
  if (key === " ") key = "Space";
  else if (key.length === 1) key = key.toUpperCase();
  parts.push(key);
  return parts.join("+");
}

export function formatBinding(binding: string): string {
  return binding
    .replace(/MouseBack/g, "Mouse Back")
    .replace(/MouseForward/g, "Mouse Forward");
}

export function keysFor(command: CommandDef, overrides: Record<string, string[]>): string[] {
  return overrides[command.id] ?? command.defaults;
}

export function commandLabel(id: string): string {
  return COMMANDS.find((command) => command.id === id)?.label ?? id;
}
