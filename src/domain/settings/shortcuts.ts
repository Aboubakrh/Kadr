export type ShortcutAction = 'toggleRecording' | 'brush' | 'laser' | 'cursor' | 'clear';

export const SHORTCUT_ACTIONS: readonly ShortcutAction[] = ['toggleRecording', 'brush', 'laser', 'cursor', 'clear'];

/** Accélérateurs au format Tauri (`CommandOrControl+Shift+R`). */
export type ShortcutMap = Readonly<Record<ShortcutAction, string>>;

export const DEFAULT_SHORTCUTS: ShortcutMap = {
  toggleRecording: 'CommandOrControl+Shift+R',
  brush: 'CommandOrControl+Shift+D',
  laser: 'CommandOrControl+Shift+L',
  cursor: 'Escape',
  clear: 'CommandOrControl+Shift+C',
};

const KEY_LABELS: Readonly<Record<string, string>> = {
  CommandOrControl: 'Ctrl',
  Control: 'Ctrl',
  Escape: 'Échap',
  Space: 'Espace',
  Up: '↑',
  Down: '↓',
  Left: '←',
  Right: '→',
  Enter: 'Entrée',
  Backspace: 'Retour',
  Delete: 'Suppr',
};

export function formatAccelerator(accelerator: string): string {
  return accelerator
    .split('+')
    .map((part) => KEY_LABELS[part] ?? part)
    .join(' + ');
}

export interface KeyChord {
  readonly code: string;
  readonly ctrlKey: boolean;
  readonly metaKey: boolean;
  readonly shiftKey: boolean;
  readonly altKey: boolean;
}

const NAMED_CODES: Readonly<Record<string, string>> = {
  Escape: 'Escape',
  Space: 'Space',
  Enter: 'Enter',
  Backspace: 'Backspace',
  Delete: 'Delete',
  Tab: 'Tab',
  ArrowUp: 'Up',
  ArrowDown: 'Down',
  ArrowLeft: 'Left',
  ArrowRight: 'Right',
};

function keyFromCode(code: string): string | null {
  const named = NAMED_CODES[code];
  if (named !== undefined) return named;
  const letter = /^Key([A-Z])$/.exec(code);
  if (letter?.[1] !== undefined) return letter[1];
  const digit = /^(?:Digit|Numpad)(\d)$/.exec(code);
  if (digit?.[1] !== undefined) return digit[1];
  return /^F(?:[1-9]|1[0-2])$/.test(code) ? code : null;
}

/** Convertit une combinaison clavier en accélérateur ; `null` si la touche n'est pas exploitable. */
export function acceleratorFromChord(chord: KeyChord): string | null {
  const key = keyFromCode(chord.code);
  if (key === null) return null;
  const parts: string[] = [];
  if (chord.ctrlKey || chord.metaKey) parts.push('CommandOrControl');
  if (chord.altKey) parts.push('Alt');
  if (chord.shiftKey) parts.push('Shift');
  const isStandalone = key === 'Escape' || key.startsWith('F');
  if (parts.length === 0 && !isStandalone) return null;
  return [...parts, key].join('+');
}

export function findConflict(map: ShortcutMap, action: ShortcutAction, accelerator: string): ShortcutAction | null {
  const clash = SHORTCUT_ACTIONS.find((other) => other !== action && map[other] === accelerator);
  return clash ?? null;
}
