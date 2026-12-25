// The three-step workflow as a pure state machine: which chip is current, what to do next.
//
// Step 1 is the Home page: the photo uploader and the tool library. The uploader's own
// stage machine lives in `home.ts`; this file only tracks which of the three pages you are on.

export type Step = 'home' | 'trace' | 'bin';

export const STEPS: { id: Step; label: string }[] = [
  { id: 'home', label: 'Home' },
  { id: 'trace', label: 'Scale & trace' },
  { id: 'bin', label: 'Bin & 3D' },
];

export interface FlowState {
  step: Step;
  uploaded: boolean;
  scaled: boolean;
  traced: boolean;
  hasTool: boolean;
}

export type ChipState = 'done' | 'current' | 'upcoming';

export interface Chip {
  id: Step;
  index: number;
  label: string;
  state: ChipState;
  /** A chip may be jumped to only when every earlier step is satisfied. */
  reachable: boolean;
}

function isDone(s: FlowState, id: Step): boolean {
  switch (id) {
    case 'home':
      return s.uploaded;
    case 'trace':
      return s.traced;
    case 'bin':
      return s.hasTool;
  }
}

/** A step is reachable when everything before it is done. */
export function canJump(s: FlowState, to: Step): boolean {
  switch (to) {
    case 'home':
      return true;
    case 'trace':
      return s.uploaded;
    case 'bin':
      return s.traced || s.hasTool;
  }
}

export function stepStates(s: FlowState): Chip[] {
  return STEPS.map((st, index) => ({
    id: st.id,
    index,
    label: st.label,
    state: s.step === st.id ? 'current' : isDone(s, st.id) ? 'done' : 'upcoming',
    reachable: canJump(s, st.id),
  }));
}

export function nextStep(s: FlowState): Step | null {
  if (s.step === 'home' && s.uploaded) return 'trace';
  if (s.step === 'trace' && s.traced) return 'bin';
  return null;
}

export function prevStep(s: FlowState): Step | null {
  if (s.step === 'trace') return 'home';
  if (s.step === 'bin') return s.uploaded ? 'trace' : 'home';
  return null;
}

export function canNext(s: FlowState): boolean {
  return nextStep(s) !== null;
}

/** One line that says where the user is and what is next. */
export function stepHint(s: FlowState): string {
  const index = STEPS.findIndex((st) => st.id === s.step);
  return `Step ${index + 1} of ${STEPS.length} — ${bodyHint(s)}`;
}

function bodyHint(s: FlowState): string {
  switch (s.step) {
    case 'home':
      return s.uploaded
        ? 'photo loaded — continue to the trace'
        : 'drop a photo of a tool on a sheet, or open one from the library';
    case 'trace':
      if (!s.uploaded) return 'upload a photo first';
      if (!s.scaled) return 'set the scale: drag the four paper corners, or measure a caliper length';
      if (!s.traced) return 'scale set — run the trace and pick the outline';
      return 'outline chosen — continue to the bin';
    case 'bin':
      if (s.hasTool) return 'tune the bin options, then download the STL';
      if (s.traced) return 'create the tool from the traced outline';
      return 'trace a tool, or open one from the library';
  }
}
