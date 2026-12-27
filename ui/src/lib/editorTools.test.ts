import { describe, expect, it } from 'vitest';
import { EDITOR_TOOL_GROUPS, EDITOR_TOOLS, ariaShortcut, chordLabel } from './editorTools';
import { POINT_SHORTCUTS } from './shortcuts';

describe('the editor toolbar table', () => {
  it('has three groups: modes, history, utility', () => {
    expect(EDITOR_TOOL_GROUPS).toHaveLength(3);
    expect(EDITOR_TOOL_GROUPS[0].map((t) => t.mode)).toEqual(['edit', 'remove']);
    expect(EDITOR_TOOL_GROUPS[1].map((t) => t.id)).toEqual(['undo', 'redo']);
    expect(EDITOR_TOOL_GROUPS[2].map((t) => t.id)).toEqual(['reset', 'keys']);
  });

  it('gives every button an icon, a label and a test id', () => {
    for (const t of EDITOR_TOOLS) {
      expect(t.icon.length).toBeGreaterThan(0);
      expect(t.label.length).toBeGreaterThan(0);
      expect(t.testId.length).toBeGreaterThan(0);
    }
  });

  it('advertises the first chord of the shortcut row it names, so the badge cannot lie', () => {
    for (const t of EDITOR_TOOLS) {
      if (!t.shortcutId) {
        expect(t.chord).toEqual([]);
        continue;
      }
      const row = POINT_SHORTCUTS.find((s) => s.id === t.shortcutId);
      expect(row).toBeDefined();
      expect(t.chord).toEqual(row!.chords[0]);
    }
  });

  it('undo and redo are icon-only, so the dock fits on one row', () => {
    expect(EDITOR_TOOLS.find((t) => t.id === 'undo')?.iconOnly).toBe(true);
    expect(EDITOR_TOOLS.find((t) => t.id === 'redo')?.iconOnly).toBe(true);
    for (const t of EDITOR_TOOL_GROUPS[0]) expect(t.iconOnly).toBeFalsy();
    expect(EDITOR_TOOLS.find((t) => t.id === 'keys')?.iconOnly).toBeFalsy();
    expect(EDITOR_TOOLS.find((t) => t.id === 'reset')?.iconOnly).toBeFalsy();
  });

  it('the modes are Edit and Remove only: moving and adding share one mode', () => {
    expect(EDITOR_TOOLS.map((t) => t.id)).toEqual([
      'edit',
      'remove',
      'undo',
      'redo',
      'reset',
      'keys',
    ]);
    const edit = EDITOR_TOOLS.find((t) => t.id === 'edit');
    expect(edit?.label).toBe('Edit');
    expect(edit?.chord).toEqual(['V']);
  });

  it('every mode button has a key badge, and Keys shows ?', () => {
    for (const t of EDITOR_TOOL_GROUPS[0]) expect(t.chord.length).toBeGreaterThan(0);
    expect(EDITOR_TOOLS.find((t) => t.id === 'keys')?.chord).toEqual(['?']);
    expect(EDITOR_TOOLS.find((t) => t.id === 'reset')?.chord).toEqual([]);
  });

  it('prints a chord as "Ctrl+Z" and as WAI-ARIA "Control+Z"', () => {
    expect(chordLabel(['Ctrl', 'Z'])).toBe('Ctrl+Z');
    expect(ariaShortcut(['Ctrl', 'Shift', 'Z'])).toBe('Control+Shift+Z');
    expect(ariaShortcut(['V'])).toBe('V');
    expect(ariaShortcut([])).toBeUndefined();
  });
});
