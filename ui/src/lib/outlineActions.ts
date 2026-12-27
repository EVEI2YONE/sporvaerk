// The post-trace action row and the candidate picker: pure rules so vitest settles them
// (the template alone is not reachable from a node test).

export interface ActionRow {
  /** The row's single primary control: Generate Bin. */
  primary: 'generate';
}

/**
 * The inspector's action row. A trace with a picked outline gets exactly one control —
 * Generate Bin — which stores the tool and opens the bin view with its bin built. There is no
 * Edit toggle (the editor is on as soon as the ring is on screen) and no Save control (every
 * committed edit is stored as it happens).
 */
export function outlineActionRow(state: { traced: boolean; picked: boolean }): ActionRow | null {
  if (!state.traced || !state.picked) return null;
  return { primary: 'generate' };
}

/** The candidate picker is a control only when there is a choice to make. */
export function showCandidatePicker(count: number): boolean {
  return count > 1;
}

/** The one quiet view control's label: what it takes you to, never where you are. */
export function scaleViewLabel(view: 'photo' | 'result'): string {
  return view === 'result' ? 'Adjust the scale' : '← Back to the traced result';
}
