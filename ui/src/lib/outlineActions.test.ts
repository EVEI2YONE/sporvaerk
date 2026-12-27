import { describe, expect, it } from 'vitest';
import { outlineActionRow, scaleViewLabel, showCandidatePicker } from './outlineActions';

describe('outlineActionRow', () => {
  it('offers the single Generate Bin control once a trace has picked an outline', () => {
    expect(outlineActionRow({ traced: true, picked: true })).toEqual({ primary: 'generate' });
  });

  it('offers no row before a trace', () => {
    expect(outlineActionRow({ traced: false, picked: false })).toBeNull();
    expect(outlineActionRow({ traced: false, picked: true })).toBeNull();
  });

  it('offers no row when the trace answered no candidates', () => {
    expect(outlineActionRow({ traced: true, picked: false })).toBeNull();
  });

  it('has no Edit toggle or Save in the row: the editor is always on and every edit is stored', () => {
    const row = outlineActionRow({ traced: true, picked: true });
    expect(Object.keys(row ?? {})).toEqual(['primary']);
    expect(row?.primary).toBe('generate');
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
