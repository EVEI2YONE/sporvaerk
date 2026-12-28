import { BoxGeometry, type BufferGeometry } from 'three';
import { describe, expect, it } from 'vitest';
import { binSolid, disposeSolid, loadSolid, type BinSolid } from './binSolid';

function span(g: BufferGeometry): number[] {
  g.computeBoundingBox();
  const { min, max } = g.boundingBox!;
  return [min.x, min.y, min.z, max.x, max.y, max.z];
}

describe('binSolid', () => {
  it('the edge lines follow a turned bin, 3x6 and then 6x3', () => {
    for (const [w, d] of [
      [126, 252],
      [252, 126],
    ]) {
      const solid = binSolid(new BoxGeometry(w, d, 28).translate(w / 2, d / 2, 14));
      expect(span(solid.geometry)).toEqual([-w / 2, -d / 2, 0, w / 2, d / 2, 28]);
      expect(span(solid.edges)).toEqual(span(solid.geometry));
    }
  });

  it('frees the solid and its edges together', () => {
    const solid = binSolid(new BoxGeometry(10, 10, 10));
    const freed: string[] = [];
    solid.geometry.addEventListener('dispose', () => freed.push('geometry'));
    solid.edges.addEventListener('dispose', () => freed.push('edges'));
    disposeSolid(solid);
    expect(freed).toEqual(['geometry', 'edges']);
  });
});

describe('loadSolid', () => {
  it('a late STL does not replace a newer one, and its late error is ignored', () => {
    const loads: Record<string, { end: (g: BufferGeometry) => void; fail: (e: unknown) => void }> = {};
    const loader = {
      load: (url: string, end: (g: BufferGeometry) => void, _?: unknown, fail?: (e: unknown) => void) =>
        void (loads[url] = { end, fail: fail! }),
    };
    const shown: BinSolid[] = [];
    const errors: unknown[] = [];
    const load = (url: string) =>
      loadSolid(
        loader,
        url,
        (s) => shown.push(s),
        (e) => errors.push(e),
      );

    load('old')();
    load('new');
    loads.new.end(new BoxGeometry(252, 126, 28));
    loads.old.end(new BoxGeometry(126, 252, 28));
    loads.old.fail(new Error('revoked'));

    expect(shown.map((s) => span(s.geometry)[3])).toEqual([126]);
    expect(errors).toEqual([]);
  });
});
