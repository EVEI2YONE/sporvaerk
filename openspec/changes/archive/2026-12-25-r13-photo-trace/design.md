# Design — r13-photo-trace

## Why the model runtime is `ort` and not `tract-onnx`

Measured on the user's photo (isnet, 1024×1024 input, Ryzen 9 9900X3D):

| runtime | load | inference | note |
| --- | --- | --- | --- |
| onnxruntime, auto threads | — | 0.31 s | baseline |
| onnxruntime, 1 thread | — | 1.65 s | 3.3× of the gap is kernels |
| `ort` + nixpkgs onnxruntime | 336 ms | 379 ms | one process, one binary |
| `tract-onnx` 0.21 | 251 ms | 5.28 s | single-threaded graph, AVX-512 stub is empty |

tract's `multithread-mm` feature only adds the executor; even with an explicit rayon pool it
reaches 3.7 s (it parallelises matmul, not the graph). nixpkgs' onnxruntime 1.27.1 ships CPU
and OpenVINO providers only (no CUDA/ROCm) and WSL2 cannot expose the host GPU for compute, so
the GPU question is deferred to the host-side model server (M6).

## Paper detection

The first implementation thresholded brightness at 200, which split the sheet in two: the
right half of the paper reads 193–198 under this photo's warm lighting, so the largest bright
component was only the left half and the tool was cropped. Saturation is the discriminator —
paper is neutral (0.10) while the wooden surface is coloured (0.57–0.89). The mask is
`luma ≥ 150 && saturation ≤ 0.20`, then closed (3×3 dilate/erode) and hole-filled (flood the
background from the frame border) so a dark tool lying on the sheet cannot split it.

## Scale

- **Sheet**: the four corners are mapped to a rectangle at 10 px/mm by a homography solved
  from eight unknowns; the corrected image is the sheet exactly. A distant sheet is capped at
  4096 px on its longest edge; `mm_per_px = sheet_mm.0 / out_w`, so the scale stays exact.
- **Reference**: `mm_per_px = length_mm / |end − start|` in pixels, no warp; a pair closer
  than 5 px or a non-positive length is refused.

## Contours

`imageproc::contours::find_contours` is Suzuki–Abe: each border is labelled Outer or Hole
and carries its parent index, so the holes-to-parent relation is free. The minimum area is
150 mm² (5000 px floor), the simplification tolerance is 1.0 mm (the legacy value), and a
Douglas–Peucker ring is closed from index 0 and re-opened after simplification.

## Real-photo evidence (PXL_20261223_140003606.jpg)

Sheet corners (240.8, 226.6) (1962.7, 136.0) (2091.2, 2577.6) (369.3, 2668.3) in a
2268×2785 photo; corrected 2100×2970 at 0.1 mm/px; birefnet-lite mask 10.8 s (first load
included), isnet 0.4 s; one outline, 35 points, 59.9 × 199.4 mm — needle-nose pliers.
