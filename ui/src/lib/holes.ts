// A finger notch on a tool's long edge: the legacy pinch-notch rule (44 × 26 mm stadium
// straddling the middle of the long side, rotation 0 for a wide or square tool and 90 for a
// tall one). A hole at the tool's centre is inside the pocket and cuts nothing, so the add
// button posts this notch instead.
//
// The numbers are the legacy app's (M27); no size is computed here beyond the outline's own
// bounding-box edge, and the hole frame is the tool's own frame.

import type { Cut, Point } from './api';

/** The pinch notch's length along the edge and its depth across it, millimetres. */
export const NOTCH_LENGTH_MM = 44;
export const NOTCH_THICKNESS_MM = 26;

/**
 * The notch to add for a tool outline: a stadium centred on the middle of the long edge.
 * Wide or square tools put it on the top edge (rotation 0); tall tools on the left edge
 * (rotation 90). Null when the outline has no measurable edge.
 */
export function notchAtLongEdge(outline: Point[]): Cut | null {
  if (outline.length < 2) return null;
  let minX = Infinity;
  let maxX = -Infinity;
  let minY = Infinity;
  let maxY = -Infinity;
  for (const p of outline) {
    minX = Math.min(minX, p.x);
    maxX = Math.max(maxX, p.x);
    minY = Math.min(minY, p.y);
    maxY = Math.max(maxY, p.y);
  }
  const w = maxX - minX;
  const h = maxY - minY;
  if (w <= 0 && h <= 0) return null;
  const tall = h > w;
  return {
    x: tall ? minX : (minX + maxX) / 2,
    y: tall ? (minY + maxY) / 2 : minY,
    radius: NOTCH_LENGTH_MM / 2,
    shape: 'stadium',
    width: NOTCH_LENGTH_MM,
    height: NOTCH_THICKNESS_MM,
    rotation: tall ? 90 : 0,
    corner_radius: null,
    depth_override: null,
  };
}
