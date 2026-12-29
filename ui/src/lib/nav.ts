/** The three views the single page can show. */
export type View = 'home' | 'trace' | 'bin';

/** One entry of the header's step bar. `scale` picks which canvas the workbench shows. */
export interface Step {
  label: 'Photo' | 'Size' | 'Outline' | 'Bin';
  view: View;
  scale?: boolean;
  current: boolean;
  enabled: boolean;
}

/**
 * The header's four steps. Photo is the library; Size and Outline are the workbench's two
 * canvases; Bin needs a tool. A step is enabled only when there is something to show there.
 */
export function steps(at: {
  view: View;
  scaleShown: boolean;
  hasPhoto: boolean;
  traced: boolean;
  hasTool: boolean;
}): Step[] {
  const onBench = at.view === 'trace';
  const sizing = onBench && (at.scaleShown || !at.traced);
  return [
    { label: 'Photo', view: 'home', current: at.view === 'home', enabled: true },
    { label: 'Size', view: 'trace', scale: true, current: sizing, enabled: at.hasPhoto },
    { label: 'Outline', view: 'trace', scale: false, current: onBench && !sizing, enabled: at.hasPhoto && at.traced },
    { label: 'Bin', view: 'bin', current: at.view === 'bin', enabled: at.hasTool },
  ];
}
