## ADDED Requirements

### Requirement: A bin's outer margin is a slider that bounds the plane

The Dimensions group MUST carry an **Outer margin** slider (1 to 20 mm in 0.5 mm steps, default
5 mm) with a "?" tip, its summary MUST name the margin, and the 2D plane's dotted interior MUST
draw at the margin (the larger of the API's last `x-sporvaerk-inset-mm` and the slider's
value). Changing the slider MUST pull every placed tool and channel inside the new margin and
rebuild the bin; the margin MUST be stored with the bin and restored on reload.

#### Scenario: The margin slider moves the dotted line

- **WHEN** the user sets the margin to 12 mm on a 2 × 5 bin
- **THEN** the dotted keep-out sits at x 12, y 12, 60 × 186 mm, the summary reads
  `4 u · margin 12 mm · 2×5 · 84 × 210 mm`, and the bin is rebuilt and saved

#### Scenario: Raising the margin pulls elements inside

- **WHEN** a placed tool sits 2 mm from the edge and the margin is raised to 12 mm
- **THEN** the API answers its centre pulled inside the margin and the plane draws it there

#### Scenario: The margin is kept with the bin

- **WHEN** the user reloads the stored bin
- **THEN** the slider reads the margin the bin was saved with
