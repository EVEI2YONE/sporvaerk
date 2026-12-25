# Design - r20-shadow-trim

## Why the photo can tell shadow from tool

A cast shadow is the paper lit less. The light dims; it does not recolour, so the shadow
keeps the paper's blue/green ratio while the tool's own dark material does not. Measured on
the user's photo: paper b/g 0.940 (p10 0.930, p90 0.948); black rubber b/g 0.85-0.90; cast
shadow b/g 0.95-1.02. The shadow is often *bluer* than the paper, so the test is one-sided:
`b/g >= paper_bg - 0.01`.

## Seed at the tool, grow through shadow

A boundary-driven rule ("peel dark paper-hued pixels from the mask edge") was tried first
and rejected: a neutral-black tool has the paper's own hue, so that rule would eat it.
Seeding at pixels that are hue-shifted from the paper (`b/g < paper_bg - 0.03`, the tool's
own material) and growing through shadow-valued pixels only means a tool with the paper's
hue has no seed and the trim does nothing.

The growth steps over up to 4 non-shadow pixels so the anti-aliased mask edge does not stop
it, is capped at 4 mm so a misclassification cannot eat a wide band of tool, and stops at
the tool's plastic (the hue-shifted seed).

## Mask and outline from the same geometry

The API used to serve `mask_png(&mask)` of the raw model mask while tracing the outline from
that same raw mask. With the trim both must move together, so `trace_corrected_mask` returns
the trimmed mask beside the outlines and the API builds the PNG from the returned mask.

## Numbers

On the user's photo, `isnet`: raw mask shadow-coloured 10.84 % -> trimmed 4.44 %; precision
against the rubber-hue proxy 0.695 -> 0.758; recall unchanged (0.720 -> 0.719); tool-hue
pixels removed 0.18 %. Row-right edges pull in by 0-3.4 mm depending on the row; the left
(no shadow) edge is unchanged.
