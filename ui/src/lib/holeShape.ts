// The hole editor's field rule: which numbers actually shape a cut. A stadium, rectangle or
// rounded square takes its footprint from width x height (radius only sets the default when a
// side is absent); a circle, cylinder or square is sized by radius alone. Showing a radius
// input for a stadium would be a field that changes nothing.

import type { Cut } from './api';

/** True when a cut's footprint is its radius (nothing to edit beyond it). */
export function sizedByRadius(shape: Cut['shape']): boolean {
  return shape === 'circle' || shape === 'cylinder' || shape === 'square';
}

/** The width a cut's editor shows: the explicit width, else the radius-based default. */
export function cutWidth(cut: Cut): number {
  return cut.width && cut.width > 0 ? cut.width : cut.radius * 2;
}

/** The height a cut's editor shows: the explicit height, else the radius-based default. */
export function cutHeight(cut: Cut): number {
  return cut.height && cut.height > 0 ? cut.height : cut.radius * 2;
}

/** A short human label for a cut's shape. */
export function shapeLabel(shape: Cut['shape']): string {
  return shape.replace(/_/g, ' ');
}

/** The seven cut shapes a finger hole can be (sporvaerk_core::CutShape). */
export type HoleShape = Cut['shape'];

export const HOLE_SHAPES: HoleShape[] = [
  'circle',
  'cylinder',
  'square',
  'rectangle',
  'stadium',
  'rounded_square',
  'filleted_rectangle',
];

/** A copy of `cut` with a new shape: the footprint is kept where the shape family allows.
 *  Radius shapes keep the radius and drop the sides; extent shapes take width/height (from
 *  the sides already set, else twice the radius). The corner radius follows the shape: the
 *  radius for a circle, 0 for a square, half the short side for a stadium, unset otherwise. */
export function cutWithShape(cut: Cut, shape: HoleShape): Cut {
  const side = (v: number | null | undefined) => (v && v > 0 ? v : cut.radius * 2);
  const w = side(cut.width);
  const h = side(cut.height);
  if (sizedByRadius(shape)) {
    const corner = shape === 'circle' ? cut.radius : shape === 'square' ? 0 : null;
    return { ...cut, shape, width: null, height: null, corner_radius: corner };
  }
  const corner =
    shape === 'stadium' ? Math.min(w, h) / 2 : shape === 'square' ? 0 : null;
  return { ...cut, shape, width: w, height: h, corner_radius: corner };
}
