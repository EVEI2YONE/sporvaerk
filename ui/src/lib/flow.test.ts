import { describe, expect, it } from 'vitest';
import { canJump, canNext, nextStep, prevStep, stepHint, stepStates, STEPS, type FlowState } from './flow';

const fresh: FlowState = { step: 'home', uploaded: false, scaled: false, traced: false, hasTool: false };

describe('the three-step flow', () => {
  it('has exactly three steps, starting at home', () => {
    expect(STEPS.map((s) => s.id)).toEqual(['home', 'trace', 'bin']);
    expect(STEPS[0].label).toBe('Home');
  });

  it('starts on step one with only Home reachable and Next disabled', () => {
    const st = stepStates(fresh);
    expect(st.map((c) => c.state)).toEqual(['current', 'upcoming', 'upcoming']);
    expect(st.map((c) => c.reachable)).toEqual([true, false, false]);
    expect(stepHint(fresh)).toMatch(/^Step 1 of 3 — /);
    expect(canNext(fresh)).toBe(false);
    expect(nextStep(fresh)).toBe(null);
    expect(prevStep(fresh)).toBe(null);
    expect(canJump(fresh, 'trace')).toBe(false);
    expect(canJump(fresh, 'bin')).toBe(false);
    expect(canJump(fresh, 'home')).toBe(true);
  });

  it('advances to the trace step after an upload, and asks for the scale', () => {
    const s: FlowState = { ...fresh, step: 'trace', uploaded: true };
    const st = stepStates(s);
    expect(st.map((c) => c.state)).toEqual(['done', 'current', 'upcoming']);
    expect(st.map((c) => c.reachable)).toEqual([true, true, false]);
    expect(stepHint(s)).toMatch(/Step 2 of 3 — set the scale/);
    expect(canNext(s)).toBe(false);
    expect(canJump(s, 'bin')).toBe(false);
    expect(prevStep(s)).toBe('home');
  });

  it('asks for the trace once the scale is set', () => {
    const s: FlowState = { step: 'trace', uploaded: true, scaled: true, traced: false, hasTool: false };
    expect(stepHint(s)).toMatch(/run the trace/);
    expect(canNext(s)).toBe(false);
  });

  it('advances to the bin once an outline is traced', () => {
    const s: FlowState = { step: 'trace', uploaded: true, scaled: true, traced: true, hasTool: false };
    expect(nextStep(s)).toBe('bin');
    expect(canJump(s, 'bin')).toBe(true);
    expect(stepHint(s)).toMatch(/continue to the bin/);
    const bin: FlowState = { ...s, step: 'bin' };
    expect(stepStates(bin).map((c) => c.state)).toEqual(['done', 'done', 'current']);
    expect(stepHint(bin)).toMatch(/^Step 3 of 3 — create the tool/);
    expect(canNext(bin)).toBe(false);
    expect(prevStep(bin)).toBe('trace');
  });

  it('lets a stored tool open the bin directly, with no photo', () => {
    const s: FlowState = { step: 'bin', uploaded: false, scaled: false, traced: false, hasTool: true };
    expect(canJump(s, 'bin')).toBe(true);
    expect(canJump(s, 'trace')).toBe(false);
    expect(stepStates(s).map((c) => c.reachable)).toEqual([true, false, true]);
    expect(stepStates(s).map((c) => c.state)).toEqual(['upcoming', 'upcoming', 'current']);
    expect(stepHint(s)).toMatch(/tune the bin options/);
    expect(prevStep(s)).toBe('home');
  });

  it('says what the last step does when the tool is built', () => {
    const s: FlowState = { step: 'bin', uploaded: true, scaled: true, traced: true, hasTool: true };
    expect(stepStates(s)[2].state).toBe('current');
    expect(stepHint(s)).toMatch(/tune the bin options/);
    expect(stepHint(s)).toMatch(/^Step 3 of 3/);
  });
});
