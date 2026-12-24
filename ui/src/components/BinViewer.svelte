<script lang="ts">
  import { T, Canvas } from '@threlte/core';
  import { OrbitControls } from '@threlte/extras';
  import { DoubleSide } from 'three';
  import { STLLoader } from 'three/examples/jsm/loaders/STLLoader.js';
  import { onDestroy } from 'svelte';

  let { url }: { url: string | null } = $props();

  // The parsed geometry is kept as raw triangles; the mesh fits itself to the bin's extent so
  // any grid size or height lands centred in view.
  let geometry = $state.raw<import('three').BufferGeometry | null>(null);
  let centre = $state<[number, number, number]>([0, 0, 0]);
  let radius = $state(60);
  let failure = $state<string | null>(null);
  let loadedUrl = $state<string | null>(null);

  $effect(() => {
    const current = url;
    if (current === null) {
      geometry = null;
      failure = null;
      loadedUrl = null;
      return;
    }
    if (current === loadedUrl) return;
    loadedUrl = current;
    failure = null;
    const loader = new STLLoader();
    loader.load(
      current,
      (g) => {
        g.computeBoundingBox();
        const box = g.boundingBox;
        if (box) {
          const c = box.getCenter({ x: 0, y: 0, z: 0 } as never) as {
            x: number;
            y: number;
            z: number;
          };
          const size = box.getSize({ x: 0, y: 0, z: 0 } as never) as {
            x: number;
            y: number;
            z: number;
          };
          centre = [c.x, c.y, c.z];
          radius = Math.hypot(size.x, size.y, size.z) / 2;
        }
        geometry = g;
      },
      undefined,
      (e) => {
        failure = e instanceof Error ? e.message : 'could not read the STL';
        geometry = null;
      },
    );
  });

  onDestroy(() => {
    geometry?.dispose();
  });

  const cam = $derived(radius * 2.2);
</script>

{#if failure}
  <p class="error" role="alert">{failure}</p>
{:else if geometry === null}
  <p class="muted">No solid yet — generate a bin.</p>
{:else}
  <div class="viewer" data-testid="viewer">
    <Canvas>
      <T.PerspectiveCamera makeDefault position={[cam, cam * 0.8, cam]} lookAt={centre} />
      <T.AmbientLight intensity={0.8} />
      <T.DirectionalLight position={[60, 120, 80]} intensity={1.4} />
      <T.Mesh {geometry} position={[0, 0, 0]}>
        <T.MeshStandardMaterial color="#7ab8ff" {DoubleSide} flatShading />
      </T.Mesh>
      <OrbitControls target={centre} />
    </Canvas>
  </div>
{/if}

<style>
  .viewer {
    width: 100%;
    height: 360px;
    border: 1px solid var(--line);
    border-radius: 8px;
    overflow: hidden;
    background: var(--bg);
    margin-top: 0.75rem;
  }
  .muted {
    color: var(--muted);
    margin-top: 0.75rem;
  }
  .error {
    color: var(--danger);
    margin-top: 0.75rem;
  }
</style>
