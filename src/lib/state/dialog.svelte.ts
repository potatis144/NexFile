import type { ConflictPolicy } from "../ipc/api";

export interface DialogChoice {
  id: string;
  label: string;
  extension?: string;
}

export type DialogRequest =
  | {
      kind: "prompt";
      title: string;
      label: string;
      value: string;
      placeholder?: string;
      submitLabel: string;
      selectStem: boolean;
      choices?: DialogChoice[];
      onSubmit: (value: string) => void;
    }
  | {
      kind: "confirm";
      title: string;
      message: string;
      confirmLabel: string;
      danger: boolean;
      onConfirm: () => void;
    }
  | {
      kind: "conflicts";
      title: string;
      conflicts: string[];
      onResolve: (policy: ConflictPolicy | null) => void;
    };

class DialogStore {
  current = $state<DialogRequest | null>(null);

  prompt(options: {
    title: string;
    label?: string;
    value?: string;
    placeholder?: string;
    submitLabel?: string;
    selectStem?: boolean;
    choices?: DialogChoice[];
    onSubmit: (value: string) => void;
  }) {
    this.current = {
      kind: "prompt",
      title: options.title,
      label: options.label ?? "Name",
      value: options.value ?? "",
      placeholder: options.placeholder,
      submitLabel: options.submitLabel ?? "OK",
      selectStem: options.selectStem ?? false,
      choices: options.choices,
      onSubmit: options.onSubmit,
    };
  }

  confirm(options: {
    title: string;
    message: string;
    confirmLabel?: string;
    danger?: boolean;
    onConfirm: () => void;
  }) {
    this.current = {
      kind: "confirm",
      title: options.title,
      message: options.message,
      confirmLabel: options.confirmLabel ?? "Continue",
      danger: options.danger ?? false,
      onConfirm: options.onConfirm,
    };
  }

  conflicts(conflicts: string[], onResolve: (policy: ConflictPolicy | null) => void) {
    this.current = {
      kind: "conflicts",
      title: "These items already exist here",
      conflicts,
      onResolve,
    };
  }

  close() {
    this.current = null;
  }
}

export const dialog = new DialogStore();
