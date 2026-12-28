import { describe, expect, it } from 'vitest';
import { BoxGeometry, type LineBasicMaterial } from 'three';
import { disposeOverlay, edgeColor, edgeOverlay, recolorOverlay } from './viewer';

function extent(lines: ReturnType<typeof edgeOverlay>) {
  lines.geometry.computeBoundingBox();
  const b = lines.geometry.boundingBox!;
  return [b.min.x, b.min.y, b.min.z, b.max.x, b.max.y, b.max.z].map((v) => +v.toFixed(1));
}

describe('edgeOverlay', () => {
  it('builds the overlay from the geometry it is given', () => {
    const small = edgeOverlay(new BoxGeometry(10, 20, 5), 'solid');
    const large = edgeOverlay(new BoxGeometry(60, 80, 5), 'solid');
    expect(extent(small)).toEqual([-5, -10, -2.5, 5, 10, 2.5]);
    expect(extent(large)).toEqual([-30, -40, -2.5, 30, 40, 2.5]);
  });

  it('carries the mode colour on its material', () => {
    expect(edgeColor('solid')).toBe('#1e3d5c');
    expect(edgeColor('edges')).toBe('#5ab4de');
    const solid = edgeOverlay(new BoxGeometry(10, 10, 10), 'solid');
    const edges = edgeOverlay(new BoxGeometry(10, 10, 10), 'edges');
    expect((solid.material as LineBasicMaterial).color.getHexString()).toBe('1e3d5c');
    expect((edges.material as LineBasicMaterial).color.getHexString()).toBe('5ab4de');
  });

  it('is a LineSegments named for the viewer', () => {
    const lines = edgeOverlay(new BoxGeometry(10, 10, 10), 'solid');
    expect(lines.type).toBe('LineSegments');
    expect(lines.name).toBe('edge-overlay');
    expect(lines.geometry.attributes.position.count).toBeGreaterThan(0);
  });

  it('disposes its geometry and material', () => {
    const lines = edgeOverlay(new BoxGeometry(10, 10, 10), 'solid');
    let geoDisposed = false;
    let matDisposed = false;
    const geo = lines.geometry;
    const mat = lines.material as { dispose?: () => void };
    const origGeo = geo.dispose.bind(geo);
    geo.dispose = () => {
      geoDisposed = true;
      origGeo();
    };
    const origMat = mat.dispose!.bind(mat);
    mat.dispose = () => {
      matDisposed = true;
      origMat();
    };
    disposeOverlay(lines);
    expect(geoDisposed).toBe(true);
    expect(matDisposed).toBe(true);
  });

  it('tolerates a null overlay', () => {
    expect(() => disposeOverlay(null)).not.toThrow();
  });
});

describe('recolorOverlay', () => {
  it('moves the material colour between the two mode colours in place', () => {
    const lines = edgeOverlay(new BoxGeometry(10, 10, 10), 'solid');
    const geo = lines.geometry;
    const mat = lines.material as LineBasicMaterial;
    recolorOverlay(lines, 'edges');
    expect(mat.color.getHexString()).toBe('5ab4de');
    recolorOverlay(lines, 'solid');
    expect(mat.color.getHexString()).toBe('1e3d5c');
    expect(lines.geometry).toBe(geo);
    expect(lines.material).toBe(mat);
  });

  it('is a no-op in the mode the overlay already shows', () => {
    const lines = edgeOverlay(new BoxGeometry(10, 10, 10), 'solid');
    recolorOverlay(lines, 'solid');
    expect((lines.material as LineBasicMaterial).color.getHexString()).toBe('1e3d5c');
  });
});
