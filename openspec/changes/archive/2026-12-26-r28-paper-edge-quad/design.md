# Design — r28-paper-edge-quad

## What tooltrace.ai actually does (decoded from its client JS)

`POST /api/services/paper` with `FormData{ paper_mask, tool_masks, original_image }` → JSON
`{ corners: [{x,y}], avg_width, avg_height, paper_type, has_paper,
has_paper_is_fully_in_frame, ... }`. The client scales the corners by `1 / (w/1024)` and
`1 / (h/1024)` (it downscales both images to 1024 for upload), then computes the quad's mean
side lengths (`avg_width`, `avg_height`), the corner angles, and the mm/px scale as
`(paper.width / avg_width + paper.height / avg_height) / 2`. The status dialog it shows is
built from `has_paper` and `has_paper_is_fully_in_frame`, not from any client-side corner
work. So its accuracy is a **server-side** corner fit on a segmentation mask — the same
place our detection runs. Porting the *idea* (fit the four edges, intersect them) to the
Rust core is the right move; the client code has nothing to copy.

## Decision: fit four edge lines to the mask, intersect to a perspective quad

| # | Option | Rejected because | Falsifier |
| --- | --- | --- | --- |
| 1 | Coarse quad from the four sharpest convex-hull turns, each side scanned along its outward normal to the outermost mask pixel, TLS line per side, adjacent lines intersected (taken) | — | on the 3 sample photos each corner within ~3 px of a luminance-gradient edge fit; synthetic trapezoid test within 4 px of its true corners |
| 2 | Keep the minimum-area rectangle, just widen the mask | a rectangle cannot represent perspective; the corner error is geometric, not a mask defect (mask edge is ~1 px from the luminance edge everywhere) | measured: rect corner error 26–73 px on the samples |
| 3 | Fit the quad to the raw boundary pixels inside a band (v1 prototype) | tool and object contours inside the paper land in the band and skew a side (photo 2 right side: 2945 points, median residual 7.7 px, corner 11 px off) | photo 2 bottom-right corner 11.5 px off before the fix, 0.4 px after |
| 4 | Port tooltrace's client JS | it is a thin API client around a server endpoint; the geometry is server-side | no corner math in the client beyond avg_width/corner_angles display |

## Fallback

`min_area_rect` over the closed mask boundary stays. `edge_quad` returns None (too few
scan points, degenerate intersection, or a corner > 8 % of the frame diagonal from its
coarse vertex) → the old rectangle corners are returned, so no photo that worked before
loses its corners.

## Measured

| photo | old corner error | new corner error | aspect error old → new |
| --- | --- | --- | --- |
| 140003606 | 26 px | 1.5 px | 1.4180 → 1.4152 (A4 1.4143) |
| 142325427 | 53 px | 10 px* | 1.3831 → 1.4031 |
| 182606240 | 73 px | 1.4 px | 1.3964 → 1.4125 |

\* photo 2's remaining gap is against the luminance edge at the bottom-right corner where the
paper edge sits in soft shadow; the fitted corner is within 3 px of the mask's own edge.

## The algorithm

1. `paper_mask`: luma ≥ 150 and saturation ≤ 0.20.
2. Downscale to max edge 800, close 3×3, fill holes, largest component → boundary points.
3. Convex hull of those points; the 4 hull turns with the smallest interior-angle cosine
   (sharpest corners), greedily skipping any within 5 % of the hull perimeter of one already
   chosen → coarse quad (scaled back to full-res).
4. Per coarse side `a→b`: 80 sample points along the side (t = 0.08…0.92), scan ±3 % of the
   side length along the outward normal in 0.5 px steps, take the **outermost** mask pixel.
   TLS line fit, then re-fit dropping points > 3 px off the line.
5. Intersect side `i−1` with side `i` → corner `i` (the coarse vertex). Reject if a corner
   moves more than 8 % of the frame diagonal from its coarse vertex.
6. `order_corners` as before.
