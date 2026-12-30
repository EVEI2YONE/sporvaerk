## ADDED Requirements

### Requirement: A stored tool's outline can be turned or straightened

The bin view's Tool group MUST offer a **Turn** field (-45 to 45°, 0.1 steps) with a
**Turn** button posting `POST /api/tools/{id}/turn`, and a **Straighten** button posting
`POST /api/tools/{id}/straighten`. The API MUST turn the stored outline about its centre,
finger holes with it, re-centred on its bounding box. Straighten MUST show the API's angle as
`long axis straightened by N°` (one decimal) or `long axis already plumb`. Either rebuilds
the bin.

#### Scenario: A turn rotates the outline and rebuilds the bin

- **WHEN** the user sets Turn to 90 and presses Turn
- **THEN** the outline is turned 90° clockwise about its centre, the field returns to 0 and the bin rebuilds

#### Scenario: Straighten turns the long axis plumb

- **WHEN** the user presses Straighten on an outline whose long axis is 0.8° off
- **THEN** the API turns the outline by the plumb angle and the note reads `long axis straightened by 0.8°`

#### Scenario: An already-plumb outline is left alone

- **WHEN** the outline's long axis is already plumb
- **THEN** the API answers 0° and the note reads `long axis already plumb`
