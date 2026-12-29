## ADDED Requirements

### Requirement: The notch follows a dip in the outline

**+ Add notch** MUST place the 44 × 26 mm notch at the centre of the deepest **notch-shaped
concavity** on the outline's long edge — a run of the ring that turns inward (reflex against
the ring's winding) whose two mouth endpoints lie on the long edge line within 1.5 mm, with a
mouth no wider than the notch (44 mm) and a sagitta between 5 mm and 26 mm. With no such
concavity the notch MUST sit at the middle of the long edge.

#### Scenario: A dented outline puts the notch at the dent

- **WHEN** the user presses **+ Add notch** on a wide outline with a 40 mm mouth, 18 mm
  sagitta dent on its top edge a third of the way along
- **THEN** the posted notch is centred on that dent, 44 × 26 mm, rotation 0

#### Scenario: A plain outline falls back to the midpoint

- **WHEN** the user presses **+ Add notch** on a rectangular outline
- **THEN** the notch is centred on the middle of the long edge

#### Scenario: A taper or ripple is not a notch

- **WHEN** the outline's long edge tapers to a jaw tip or ripples 2 mm inward
- **THEN** neither qualifies and the notch stays at the middle of the long edge

#### Scenario: A concavity that does not open onto the long edge is ignored

- **WHEN** the outline has a reflexive gap whose mouth endpoints sit inside the outline
- **THEN** no notch is placed there; the midpoint rule applies

#### Scenario: A tall outline turns the notch on its left edge

- **WHEN** a tall outline has a qualifying dent on its left edge
- **THEN** the posted notch is rotation 90 and centred on that dent
