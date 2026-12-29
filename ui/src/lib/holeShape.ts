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
