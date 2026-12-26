// The post-trace action row and the candidate picker: pure rules so vitest settles them
// (the template alone is not reachable from a node test).

export type ActionId = 'continue' | 'save' | 'edit' | 'done';

export interface ActionRow {
  /** The row's primary button: continue to the bin, or save a hand-edited ring. */
  primary: ActionId;
  /** The row's secondary button: turn the point editor on, or finish it. */
  secondary: ActionId;
}

/**
 * The inspector's one action row, given the trace state:
 * - editing: Done + Save outline (Save is disabled by the view until a point moved);
 * - dirty, not editing: the ring has unsaved edits, so Save, never Continue;
 * - otherwise: Edit outline points + Continue to bin.
 */
export function outlineActionRow(state: {
  traced: boolean;
  editing: boolean;
  dirty: boolean;
}): ActionRow | null {
  if (!state.traced) return null;
  if (state.editing) return { primary: 'save', secondary: 'done' };
  if (state.dirty) return { primary: 'save', secondary: 'edit' };
  return { primary: 'continue', secondary: 'edit' };
}

/** The candidate picker is a control only when there is a choice to make. */
export function showCandidatePicker(count: number): boolean {
  return count > 1;
}

/** The one quiet view control's label: what it takes you to, never where you are. */
export function scaleViewLabel(view: 'photo' | 'result'): string {
  return view === 'result' ? 'Adjust the scale' : '← Back to the traced result';
}
