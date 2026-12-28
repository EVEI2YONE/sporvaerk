// The 3D viewer's edge overlay: built from the mesh geometry the viewer currently shows,
// never cached across a mesh change. The palette is the legacy preview's three.js colours;
// the tokens in app.css are the 2D UI's and are not the 3D scene's.

import { EDGE_THRESHOLD_DEG } from './trace';
import {
  EdgesGeometry,
  LineBasicMaterial,
  LineSegments,
  type BufferGeometry,
} from 'three';

export type ViewerMode = 'solid' | 'edges';

/** The solid colour, its edge colour (legacy preview palette). */
export const SOLID = '#5ab4de';
export const SOLID_EDGE = '#1e3d5c';

/** The edge colour for a view mode: dark on the solid, light on the translucent mesh. */
export function edgeColor(mode: ViewerMode): string {
  return mode === 'solid' ? SOLID_EDGE : SOLID;
}

/** A fresh edge overlay for `geometry`: its 30-degree edges drawn as line segments. */
export function edgeOverlay(geometry: BufferGeometry, mode: ViewerMode): LineSegments {
  const lines = new LineSegments(
    new EdgesGeometry(geometry, EDGE_THRESHOLD_DEG),
    new LineBasicMaterial({ color: edgeColor(mode) }),
  );
  lines.name = 'edge-overlay';
  return lines;
}

/** Free an overlay's GPU resources; safe on null (no overlay yet). */
export function disposeOverlay(lines: LineSegments | null): void {
  if (!lines) return;
  lines.geometry.dispose();
  const material = lines.material;
  if (Array.isArray(material)) material.forEach((m) => m.dispose());
  else material.dispose();
}
