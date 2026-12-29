import { describe, expect, it } from 'vitest';
import { steps } from './nav';

const at = { view: 'home', scaleShown: false, hasPhoto: false, traced: false, hasTool: false } as const;
const enabled = (s: ReturnType<typeof steps>) => s.filter((x) => x.enabled).map((x) => x.label);
const current = (s: ReturnType<typeof steps>) => s.filter((x) => x.current).map((x) => x.label);

describe('steps', () => {
  it('starts with only Photo open', () => {
    expect(enabled(steps(at))).toEqual(['Photo']);
    expect(current(steps(at))).toEqual(['Photo']);
  });

  it('opens Size for a photo and Outline once it is traced', () => {
    expect(enabled(steps({ ...at, view: 'trace', hasPhoto: true }))).toEqual(['Photo', 'Size']);
    expect(enabled(steps({ ...at, view: 'trace', hasPhoto: true, traced: true }))).toEqual(['Photo', 'Size', 'Outline']);
  });

  it('marks the canvas the workbench shows', () => {
    const bench = { ...at, view: 'trace', hasPhoto: true, traced: true } as const;
    expect(current(steps(bench))).toEqual(['Outline']);
    expect(current(steps({ ...bench, scaleShown: true }))).toEqual(['Size']);
    expect(current(steps({ ...bench, traced: false }))).toEqual(['Size']);
  });

  it('opens Bin only with a tool, and offers no workbench without a photo', () => {
    expect(enabled(steps({ ...at, view: 'bin', hasTool: true }))).toEqual(['Photo', 'Bin']);
  });
});
