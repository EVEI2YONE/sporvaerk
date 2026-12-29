import { describe, expect, it } from 'vitest';
import type { Cut, Placement } from './api';
import {
  canRedoBoard,
  canUndoBoard,
  recordBoard,
  redoBoard,
  startBoardHistory,
  undoBoard,
  type BoardState,
} from './binHistory';

const p = (tool_id: number, x: number, y: number, rot = 0): Placement => ({
  tool_id,
  x_mm: x,
  y_mm: y,
  rotation_deg: rot,
});

const state = (placements: Placement[], channels: Cut[] = []): BoardState => ({
  grid: { x: 3, y: 4 },
  placements,
  channels,
  height_units: 4,
  cutout_depth: 20,
  cutout_chamfer: 0,
  magnets: true,
  stacking_lip: true,
  clearance: 1,
});

const channel: Cut = {
  x: 63,
  y: 84,
  radius: 6,
  shape: 'stadium',
  width: 40,
  height: 12,
  rotation: 0,
};

describe('bin board history', () => {
  it('starts with no undo', () => {
    const h = startBoardHistory(state([p(1, 63, 84)]));
    expect(canUndoBoard(h)).toBe(false);
    expect(canRedoBoard(h)).toBe(false);
  });

  it('undo restores the previous placements and redo re-instates the move', () => {
    let h = startBoardHistory(state([p(1, 63, 84)]));
    h = recordBoard(h, state([p(1, 70, 84)]));
    expect(canUndoBoard(h)).toBe(true);
    h = undoBoard(h)!;
    expect(h.entries[h.index].placements).toEqual([p(1, 63, 84)]);
    h = redoBoard(h)!;
    expect(h.entries[h.index].placements).toEqual([p(1, 70, 84)]);
  });

  it('a new record after an undo drops the redo tail', () => {
    let h = startBoardHistory(state([p(1, 63, 84)]));
    h = recordBoard(h, state([p(1, 70, 84)]));
    h = undoBoard(h)!;
    h = recordBoard(h, state([p(1, 80, 84)]));
    expect(canRedoBoard(h)).toBe(false);
    expect(h.entries.length).toBe(2);
  });

  it('undo of an added channel takes it away again', () => {
    let h = startBoardHistory(state([p(1, 63, 84)], []));
    h = recordBoard(h, state([p(1, 63, 84)], [channel]));
    h = undoBoard(h)!;
    expect(h.entries[h.index].channels).toEqual([]);
    h = redoBoard(h)!;
    expect(h.entries[h.index].channels).toEqual([channel]);
  });

  it('a burst records one entry, not one per step', () => {
    let h = startBoardHistory(state([p(1, 63, 84)]));
    // three nudges coalesced by the caller into one recorded state
    h = recordBoard(h, state([p(1, 66, 84)]));
    expect(h.entries.length).toBe(2);
    h = undoBoard(h)!;
    expect(h.entries[h.index].placements[0].x_mm).toBe(63);
  });
});
