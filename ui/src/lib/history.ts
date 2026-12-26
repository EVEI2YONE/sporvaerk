// The outline point editor's undo/redo history: a list of rings and a cursor into it, the same
// model the legacy editor's useHistory uses (50 entries, a new edit drops the redo tail). Pure,
// no DOM, so vitest settles it in node.

export const MAX_HISTORY = 50;

export interface History<T> {
  entries: T[];
  index: number;
}

/** A history holding one entry: the state the editor opened on. */
export function startHistory<T>(initial: T): History<T> {
  return { entries: [initial], index: 0 };
}

/** The entry the cursor is on. */
export function current<T>(h: History<T>): T {
  return h.entries[h.index];
}

export function canUndo<T>(h: History<T>): boolean {
  return h.index > 0;
}

export function canRedo<T>(h: History<T>): boolean {
  return h.index < h.entries.length - 1;
}

/**
 * Record a new state: the redo tail is dropped, and the oldest entry goes once the list would
 * pass `max` entries. The cursor lands on the new entry.
 */
export function record<T>(h: History<T>, value: T, max = MAX_HISTORY): History<T> {
  const entries = h.entries.slice(0, h.index + 1);
  entries.push(value);
  while (entries.length > max) entries.shift();
  return { entries, index: entries.length - 1 };
}

/** Step back one entry, or null when there is none (the caller keeps its history). */
export function undo<T>(h: History<T>): History<T> | null {
  if (!canUndo(h)) return null;
  return { entries: h.entries, index: h.index - 1 };
}

/** Step forward one entry, or null when there is none. */
export function redo<T>(h: History<T>): History<T> | null {
  if (!canRedo(h)) return null;
  return { entries: h.entries, index: h.index + 1 };
}
