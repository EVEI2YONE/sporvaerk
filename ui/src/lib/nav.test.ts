import { describe, expect, it } from 'vitest';
import { backFrom, backLabel, backTargetFor, pushTrail, stopLabel, viewStops } from './nav';
import type { View } from './nav';

describe('pushTrail', () => {
  it('records the view being left', () => {
    expect(pushTrail([], 'home', 'trace')).toEqual(['home']);
    expect(pushTrail(['home'], 'trace', 'bin')).toEqual(['home', 'trace']);
  });

  it('moving to the view you are on is not a move', () => {
    expect(pushTrail(['home'], 'trace', 'trace')).toEqual(['home']);
  });

  it('home is the root: going there clears the trail', () => {
    expect(pushTrail(['home', 'trace'], 'bin', 'home')).toEqual([]);
  });

  it('does not mutate the trail it is given', () => {
    const before: View[] = ['home'];
    const next = pushTrail(before, 'trace', 'bin');
    expect(before).toEqual(['home']);
    expect(next).toEqual(['home', 'trace']);
  });
});

describe('backFrom', () => {
  it('pops the last view off the trail', () => {
    expect(backFrom(['home', 'trace'])).toEqual({ to: 'trace', rest: ['home'] });
  });

  it('an empty trail has nowhere to go', () => {
    expect(backFrom([])).toBeNull();
  });

  it('a trail of one goes back to home and leaves an empty trail', () => {
    expect(backFrom(['home'])).toEqual({ to: 'home', rest: [] });
  });
});

describe('backLabel', () => {
  it('names the destination in the button text', () => {
    expect(backLabel('home')).toBe('← Back to home');
    expect(backLabel('trace')).toBe('← Back to the trace');
    expect(backLabel('bin')).toBe('← Back to the bin');
  });
});

describe('stopLabel', () => {
  it('names each stop', () => {
    expect(stopLabel('home')).toBe('Home');
    expect(stopLabel('trace')).toBe('Trace');
    expect(stopLabel('bin')).toBe('Bin');
    expect(stopLabel('foam')).toBe('Foam');
    expect(stopLabel('tray')).toBe('Tray');
  });
});

describe('viewStops', () => {
  it('home has no header, so no stops', () => {
    expect(viewStops('home', true, true)).toEqual([]);
  });

  it('trace shows home and trace, and bin and foam only when a tool is selected', () => {
    expect(viewStops('trace', true, false)).toEqual(['home', 'trace']);
    expect(viewStops('trace', true, true)).toEqual(['home', 'trace', 'bin', 'foam', 'tray']);
  });

  it('bin shows trace only while a photo is in play', () => {
    expect(viewStops('bin', true, true)).toEqual(['home', 'trace', 'bin', 'foam', 'tray']);
    expect(viewStops('bin', false, true)).toEqual(['home', 'bin', 'foam', 'tray']);
  });

  it('foam shows the bin and itself, and home', () => {
    expect(viewStops('foam', true, true)).toEqual(['home', 'bin', 'foam', 'tray']);
    expect(viewStops('foam', false, false)).toEqual(['home', 'foam', 'tray']);
  });
});

describe('backTargetFor', () => {
  it('prefers the view that was actually left', () => {
    expect(backTargetFor('bin', ['home', 'trace'])).toBe('trace');
    expect(backTargetFor('trace', ['home'])).toBe('home');
  });

  it('falls back to home when nothing is behind the view', () => {
    expect(backTargetFor('trace', [])).toBe('home');
    expect(backTargetFor('bin', [])).toBe('home');
  });

  it('home itself has nowhere to go back to', () => {
    expect(backTargetFor('home', [])).toBeNull();
  });
});
