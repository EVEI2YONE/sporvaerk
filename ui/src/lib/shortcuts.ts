// The trace step's point-editor keyboard shortcuts: one table drives the key handler, the
// toolbar hints and the ? overlay, so a hint cannot advertise a key that does nothing and a key
// cannot act without its hint. Mirrors the legacy editors' shortcut tables.
// No DOM here beyond a tag-name check, so vitest settles it in the node environment.

export type PointShortcutId =
  | 'move'
  | 'add'
  | 'remove'
  | 'delete'
  | 'undo'
  | 'redo'
  | 'leave'
  | 'shortcuts';

export interface PointShortcutRow {
  id: PointShortcutId;
  /** alternative chords, each a list of display tokens: ['Ctrl', 'Z'] */
  chords: string[][];
  label: string;
  description: string;
}

export const POINT_SHORTCUTS: PointShortcutRow[] = [
  {
    id: 'move',
    chords: [['V']],
    label: 'Move',
    description: 'Drag points to move them',
  },
  {
    id: 'add',
    chords: [['A']],
    label: 'Add point',
    description: 'Click the outline to add a point on the nearest edge',
  },
  {
    id: 'remove',
    chords: [['X']],
    label: 'Remove point',
    description: 'Click a point to remove it (an outline keeps at least three)',
  },
  {
    id: 'delete',
    chords: [['Del'], ['Backspace']],
    label: 'Delete point',
    description: 'Remove the selected point (an outline keeps at least three)',
  },
  {
    id: 'undo',
    chords: [['Ctrl', 'Z']],
    label: 'Undo',
    description: 'Undo the last point edit',
  },
  {
    id: 'redo',
    chords: [
      ['Ctrl', 'Shift', 'Z'],
      ['Ctrl', 'Y'],
    ],
    label: 'Redo',
    description: 'Redo the last undone point edit',
  },
  {
    id: 'leave',
    chords: [['Esc']],
    label: 'Back to Move',
    description: 'Leave the current mode and return to Move',
  },
  {
    id: 'shortcuts',
    chords: [['?']],
    label: 'Keyboard shortcuts',
    description: 'Show or hide this list',
  },
];

export interface ShortcutEvent {
  key: string;
  ctrlKey?: boolean;
  metaKey?: boolean;
  shiftKey?: boolean;
  altKey?: boolean;
}

/** The point-editor shortcut a key event fires, or null. Ctrl and Cmd are the same modifier. */
export function matchPointShortcut(e: ShortcutEvent): PointShortcutId | null {
  if (e.altKey) return null;
  const mod = !!(e.ctrlKey || e.metaKey);
  const k = e.key;
  if (mod) {
    if (k.toLowerCase() === 'z') return e.shiftKey ? 'redo' : 'undo';
    if (k.toLowerCase() === 'y' && !e.shiftKey) return 'redo';
    return null;
  }
  // '?' is Shift+/ on a keyboard, so it is matched before the Shift guard
  if (k === '?') return 'shortcuts';
  if (e.shiftKey) return null;
  if (k === 'Escape') return 'leave';
  if (k === 'Delete' || k === 'Backspace') return 'delete';
  switch (k.toLowerCase()) {
    case 'v':
      return 'move';
    case 'a':
      return 'add';
    case 'x':
      return 'remove';
    default:
      return null;
  }
}

/** true while focus is in a text field: shortcuts must not swallow what is being typed */
export function isTypingTarget(target: EventTarget | null): boolean {
  const el = target as HTMLElement | null;
  if (!el || typeof el.tagName !== 'string') return false;
  return (
    el.tagName === 'INPUT' || el.tagName === 'TEXTAREA' || el.tagName === 'SELECT' || el.isContentEditable === true
  );
}
