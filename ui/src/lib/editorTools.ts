// The point editor's toolbar: which buttons it shows, their icons, labels, key badges and
// test ids, in one table so the dock cannot drift from the shortcut table it advertises.
import { POINT_SHORTCUTS, type PointShortcutId } from './shortcuts';

export type EditorToolId = 'move' | 'add' | 'remove' | 'undo' | 'redo' | 'reset' | 'keys';

export interface EditorTool {
  id: EditorToolId;
  /** Visible label beside the icon. */
  label: string;
  /** The icon name passed to Icon.svelte. */
  icon: string;
  /** The key badge shown on the button; [] when the button has no key. */
  chord: string[];
  /** The test id the button carries. */
  testId: string;
  /** The mode this button selects, when it is a mode. */
  mode?: 'move' | 'add' | 'remove';
  /** The shortcut-table row this button advertises, when it has one. */
  shortcutId?: PointShortcutId;
  /** Icon-only button: the label is its accessible name, not drawn (undo/redo, as Tracefinity). */
  iconOnly?: boolean;
}

const chordOf = (id: PointShortcutId): string[] =>
  (POINT_SHORTCUTS.find((s) => s.id === id)?.chords[0] ?? []).slice();

/** The dock's groups, in order: modes | history | utility. */
export const EDITOR_TOOL_GROUPS: EditorTool[][] = [
  [
    { id: 'move', label: 'Move', icon: 'cursor', chord: chordOf('move'), testId: 'edit-mode-move', mode: 'move', shortcutId: 'move' },
    { id: 'add', label: 'Add point', icon: 'plus', chord: chordOf('add'), testId: 'edit-mode-add', mode: 'add', shortcutId: 'add' },
    { id: 'remove', label: 'Remove point', icon: 'minus', chord: chordOf('remove'), testId: 'edit-mode-remove', mode: 'remove', shortcutId: 'remove' },
  ],
  [
    { id: 'undo', label: 'Undo', icon: 'undo', chord: chordOf('undo'), testId: 'edit-undo', shortcutId: 'undo', iconOnly: true },
    { id: 'redo', label: 'Redo', icon: 'redo', chord: chordOf('redo'), testId: 'edit-redo', shortcutId: 'redo', iconOnly: true },
  ],
  [
    { id: 'reset', label: 'Reset', icon: 'reset', chord: [], testId: 'edit-reset' },
    { id: 'keys', label: 'Keys', icon: 'help', chord: chordOf('shortcuts'), testId: 'edit-keys', shortcutId: 'shortcuts' },
  ],
];

/** Every tool in one flat list, in dock order. */
export const EDITOR_TOOLS: EditorTool[] = EDITOR_TOOL_GROUPS.flat();

/** "Ctrl+Z" for a chord, or '' when the button advertises no key. */
export function chordLabel(chord: string[]): string {
  return chord.join('+');
}

/** The aria-keyshortcuts value for a chord (WAI-ARIA wants Control, not Ctrl). */
export function ariaShortcut(chord: string[]): string | undefined {
  if (chord.length === 0) return undefined;
  return chord.map((t) => (t === 'Ctrl' ? 'Control' : t)).join('+');
}
