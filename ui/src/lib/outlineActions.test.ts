import { describe, expect, it } from 'vitest';
import { outlineActionRow, scaleViewLabel, showCandidatePicker } from './outlineActions';

describe('outlineActionRow', () => {
  it('offers Edit outline points and Continue to bin once a trace has answered', () => {
    expect(outlineActionRow({ traced: true, editing: false, dirty: false })).toEqual({
      primary: 'continue',
      secondary: 'edit',
    });
  });

  it('swaps to Done and Save outline while the point editor is on', () => {
    expect(outlineActionRow({ traced: true, editing: true, dirty: false })).toEqual({
      primary: 'save',
      secondary: 'done',
    });
    expect(outlineActionRow({ traced: true, editing: true, dirty: true })).toEqual({
      primary: 'save',
      secondary: 'done',
    });
  });

  it('never offers Continue while the ring has unsaved edits', () => {
    expect(outlineActionRow({ traced: true, editing: false, dirty: true })).toEqual({
      primary: 'save',
      secondary: 'edit',
    });
  });

  it('has no row before a trace', () => {
    expect(outlineActionRow({ traced: false, editing: false, dirty: false })).toBeNull();
  });
});

describe('showCandidatePicker', () => {
  it('shows the picker only when there is more than one candidate', () => {
    expect(showCandidatePicker(0)).toBe(false);
    expect(showCandidatePicker(1)).toBe(false);
    expect(showCandidatePicker(2)).toBe(true);
    expect(showCandidatePicker(4)).toBe(true);
  });
});

describe('scaleViewLabel', () => {
  it('names what the control takes you to, never where you are', () => {
    expect(scaleViewLabel('result')).toBe('Adjust the scale');
    expect(scaleViewLabel('photo')).toBe('← Back to the traced result');
  });
});
