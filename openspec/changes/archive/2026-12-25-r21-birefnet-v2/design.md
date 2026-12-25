# Design - r21-birefnet-v2

## The two weights

BiRefNet V2 ships as two ONNX exports on Hugging Face (ZhengPeng7, MIT):
`ZhengPeng7/BiRefNet-V2-DIS5K/onnx/model.onnx` (1.25 GB, DINOv3-L backbone) and
`ZhengPeng7/BiRefNet-V2_lite-DIS5K/onnx/model.onnx` (144 MB, DINOv3-S+). Both take
`input_image [1,3,1024,1024]` float and return `output_image [1,1,1024,1024]` logits, so the
existing preprocess (values 0..1, mean 0.485/0.456/0.406, std 0.229/0.224/0.225) and the
sigmoid + min-max pipeline are unchanged.

`<name>.onnx` is the file the binary resolves for a `ModelChoice`, so the packaged names are
`birefnet-v2.onnx` and `birefnet-v2-lite.onnx`.

## fp32, not fp16

Both repos also carry fp16/int8/quantized exports. Measured on the probe photo: fp32 and fp16
give the same mask (1 048 572 of 1 048 576 pixels agree; max prob delta 0.008) and the same
runtime (full 8.6 s vs 8.7 s, lite 2.9 s vs 2.8 s). fp32 is chosen because the package is the
directory the binary reads without extra flags, and the upstream README documents the fp32
export for ONNX.

## Largest outline first

The API contract says the largest outline is the one stored on the session, but `trace_mask`
pushed contours in discovery order and the handler took `outlines.first()`. V2 lite also picks
up the fixture's four registration dots (5 components, top 373263 / 5255 / 5234 / 2158 / 1232
px), so discovery order can put a dot first. `trace_mask` now sorts the outlines by enclosed
area descending; one test covers it.

## Numbers (probe photo, 2100x2970 corrected at 0.1 mm/px)

| model | run | precision | recall | shadow % of mask |
| --- | --- | --- | --- | --- |
| birefnet-general-lite (old) | 6.4 s | 0.718 | 0.841 | 8.45 |
| isnet (old) | 0.3 s | 0.702 | 0.845 | 10.23 |
| birefnet-v2 | 8.6 s | 0.743 | 0.829 | 6.09 |
| birefnet-v2-lite | 2.9 s | 0.730 | 0.834 | 7.27 |

Peak RSS (arena off): v2 4.3 GB, v2-lite 2.8 GB (the old birefnet-lite 6.0 GB).
Live binary: birefnet-v2-lite 4 s -> 56.9 x 198.8 mm, 61 pts; birefnet-v2 11 s -> 56.7 x 198.5
mm, 57 pts; no model in the body -> `birefnet-v2`.
