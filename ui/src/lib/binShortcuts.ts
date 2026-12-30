// The layout plane's keyboard shortcuts: one table drives the key handler, the pill's hints
// and the ? overlay, so a hint cannot advertise a key that does nothing and a key cannot act
// without its hint (as the point editor's table does). No DOM here, so vitest settles it.

export type BinShortcutId = 'select' | 'channel' | 'snap' | 'shortcuts';

export interface BinShortcutRow {
  id: BinShortcutId;
  /** alternative chords, each a list of display tokens: ['Ctrl', 'Z'] */
  chords: string[][];
  label: string;
  description: string;
}

export const BIN_SHORTCUTS: BinShortcutRow[] = [
  {
    id: 'select',
    chords: [['V']],
    label: 'Select',
    description: 'Drag a placed tool or a channel; the plane has one mode',
  },
  {
    id: 'channel',
    chords: [['C']],
    label: 'Channel',
    description: 'Add a finger channel scoop at the bin centre',
  },
  {
    id: 'snap',
    chords: [['G']],
    label: 'Snap',
    description: 'Turn snap off, or back to the last step it held',
  },
  {
    id: 'shortcuts',
    chords: [['?']],
    label: 'Keyboard shortcuts',
    description: 'Show or hide this list',
  },
];

export interface BinKeyEvent {
  key: string;
  ctrlKey?: boolean;
  metaKey?: boolean;
  altKey?: boolean;
  shiftKey?: boolean;
}

/** The plane shortcut a key event fires, or null. Ctrl, Cmd and Alt are modifiers, not keys. */
export function matchBinShortcut(e: BinKeyEvent): BinShortcutId | null {
  if (e.ctrlKey || e.metaKey || e.altKey) return null;
  if (e.key === '?') return 'shortcuts';
  const k = e.key.toLowerCase();
  if (k === 'v') return 'select';
  if (k === 'c') return 'channel';
  if (k === 'g') return 'snap';
  return null;
}
