import { EdgesGeometry, type BufferGeometry } from 'three';
import type { STLLoader } from 'three/examples/jsm/loaders/STLLoader.js';
import { EDGE_THRESHOLD_DEG } from './trace';

/** What the 3D view draws for one STL: the solid and its edge lines, replaced and freed together. */
export interface BinSolid {
  geometry: BufferGeometry;
  edges: EdgesGeometry;
  radius: number;
}

/** Centre a loaded STL on x/y, rest it on z = 0 and derive its edge lines from the result. */
export function binSolid(geometry: BufferGeometry): BinSolid {
  geometry.computeVertexNormals();
  geometry.computeBoundingBox();
  const { min, max } = geometry.boundingBox!;
  geometry.translate(-(min.x + max.x) / 2, -(min.y + max.y) / 2, -min.z);
  geometry.computeBoundingSphere();
  return {
    geometry,
    edges: new EdgesGeometry(geometry, EDGE_THRESHOLD_DEG),
    radius: Math.max(geometry.boundingSphere!.radius, 1),
  };
}

export function disposeSolid(solid: BinSolid | null): void {
  solid?.geometry.dispose();
  solid?.edges.dispose();
}

/** Load an STL. Calling the returned function ignores a load or an error that has not arrived. */
export function loadSolid(
  loader: Pick<STLLoader, 'load'>,
  url: string,
  onSolid: (solid: BinSolid) => void,
  onError: (error: unknown) => void,
): () => void {
  let wanted = true;
  loader.load(
    url,
    (geometry) => {
      if (wanted) onSolid(binSolid(geometry));
    },
    undefined,
    (error) => {
      if (wanted) onError(error);
    },
  );
  return () => {
    wanted = false;
  };
}
