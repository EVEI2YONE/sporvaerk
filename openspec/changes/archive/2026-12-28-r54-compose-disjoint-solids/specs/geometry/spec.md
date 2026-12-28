# Spec delta — r54-compose-disjoint-solids

## ADDED Requirements

### Requirement: Disjoint parts are composed, not unioned

The geometry engine MUST combine pairwise-disjoint parts with `Manifold::compose` rather than a
CSG union: the magnet-hole cylinders, the base units of the shell, and any cutter batch whose
parts do not touch. Parts that overlap (the wall onto the base deck, a bevel against its
pocket) MUST still go through a boolean. Composing MUST NOT change the result: the bin's
volume, triangle count and watertightness MUST match the unioned build for the same spec.

#### Scenario: A bin with magnets composes the hole cylinders

- **WHEN** a 3×5×4 bin is built with magnets and the stacking lip
- **THEN** the mesh is watertight, the status is `NoError`, and the volume and triangle count
  equal the unioned build's (713336.5848 mm³ and 17004 triangles for the default spec)

#### Scenario: Composed holes still cut

- **WHEN** the composed magnet cutter is subtracted from the composed shell
- **THEN** every hole is present (the volume is the shell less 60 holes) and the mesh is
  watertight

#### Scenario: Overlapping parts still take the boolean

- **WHEN** the wall is added to the composed base deck
- **THEN** the union is a boolean (the wall overlaps the units) and the shell's triangle count
  and volume equal the `batch_boolean(Add)` shell's
