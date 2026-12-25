import { describe, expect, it } from 'vitest';
import type { Traced, TracedOutline, Uploaded } from './api';
import {
  STAGES,
  filterTools,
  sizeLabel,
  stageIndex,
  toolCardMeta,
  traceSummary,
  uploadPath,
  whenLabel,
} from './home';

function uploaded(paper: string | null, corners: [number, number][] | null): Uploaded {
  return {
    trace: {
      id: 1,
      width: 100,
      height: 100,
      corners,
      sheet: paper,
      mode: paper ? 'sheet' : 'none',
      reference: null,
      mm_per_px: null,
      outline: [],
    },
    paper,
    papers: ['a4', 'letter'],
  };
}

const ring = (w: number, h: number, pts: number): TracedOutline => ({
  points: Array.from({ length: pts }, (_, i) => ({ x: (i % 2) * w, y: (i % 2) * h })),
  holes: [],
  origin_mm: [0, 0],
  width_mm: w,
  height_mm: h,
});

const traced = (outlines: TracedOutline[]): Traced => ({
  model: 'birefnet-v2',
  mm_per_px: 0.1,
  photo_mm: [210, 297],
  outlines,
  symmetrize: false,
});

describe('the upload stage machine', () => {
  it('runs reading, sheet, scale, trace, done in that order', () => {
    expect(STAGES.map((s) => s.id)).toEqual(['reading', 'sheet', 'scale', 'trace', 'done']);
    expect(stageIndex('idle')).toBe(-1);
    expect(stageIndex('reading')).toBe(0);
    expect(stageIndex('done')).toBe(STAGES.length - 1);
  });
});

describe('uploadPath', () => {
  it('is automatic when the detector found a sheet', () => {
    const u = uploaded('a4', [
      [0, 0],
      [100, 0],
      [100, 100],
      [0, 100],
    ]);
    const p = uploadPath(u);
    expect(p.automatic).toBe(true);
    expect(p.detected).toBe(true);
    expect(p.paper).toBe('a4');
    expect(p.corners).toHaveLength(4);
  });

  it('is not automatic when no sheet was found: the corners must be placed by hand', () => {
    const p = uploadPath(uploaded(null, null));
    expect(p.automatic).toBe(false);
    expect(p.detected).toBe(false);
    expect(p.corners).toBeNull();
    expect(p.paper).toBeNull();
  });

  it('does not auto-apply a sheet name that came with no corners', () => {
    const p = uploadPath(uploaded('a4', null));
    expect(p.automatic).toBe(false);
    expect(p.corners).toBeNull();
  });
});

describe('traceSummary', () => {
  it('names the largest outline, not the first', () => {
    const t = traced([ring(7.7, 7.7, 12), ring(56.8, 198.5, 166), ring(20, 20, 30)]);
    const s = traceSummary(t);
    expect(s.count).toBe(3);
    expect(s.widthMm).toBe(56.8);
    expect(s.heightMm).toBe(198.5);
    expect(s.points).toBe(166);
  });

  it('survives a trace with nothing found', () => {
    const s = traceSummary(traced([]));
    expect(s.count).toBe(0);
    expect(s.points).toBe(0);
  });
});

describe('sizeLabel and toolCardMeta', () => {
  it('prints the bounding box in millimetres', () => {
    expect(sizeLabel({ outline: [{ x: -20, y: -10 }, { x: 20, y: 10 }] })).toBe('40.0 × 20.0 mm');
    expect(sizeLabel({ outline: [] })).toBe('no outline');
  });

  it('joins the size, the point count and the thickness', () => {
    const tool = {
      outline: [{ x: -50, y: -11 }, { x: 50, y: 11 }],
      thickness_mm: 18,
    };
    expect(toolCardMeta(tool)).toBe('100.0 × 22.0 mm · 2 pts · 18 mm thick');
    expect(toolCardMeta({ ...tool, thickness_mm: null })).toContain('no thickness');
    expect(toolCardMeta({ outline: [], thickness_mm: null })).toBe('no outline · no thickness');
  });
});

describe('whenLabel', () => {
  const now = 1_000_000_000_000;
  it('reads like a relative time', () => {
    expect(whenLabel(now - 10_000, now)).toBe('just now');
    expect(whenLabel(now - 3 * 60_000, now)).toBe('3 min ago');
    expect(whenLabel(now - 5 * 3_600_000, now)).toBe('5 h ago');
    expect(whenLabel(now - 2 * 86_400_000, now)).toBe('2 d ago');
  });
});

describe('filterTools', () => {
  const tools = [{ name: 'Pliers' }, { name: 'Ceramic knife' }, { name: 'needle-nose PLIERS' }];
  it('filters by name, case-insensitively', () => {
    expect(filterTools(tools, 'pliers').map((t) => t.name)).toEqual(['Pliers', 'needle-nose PLIERS']);
    expect(filterTools(tools, '  knife ').map((t) => t.name)).toEqual(['Ceramic knife']);
    expect(filterTools(tools, '')).toHaveLength(3);
    expect(filterTools(tools, 'zzz')).toHaveLength(0);
  });
});
