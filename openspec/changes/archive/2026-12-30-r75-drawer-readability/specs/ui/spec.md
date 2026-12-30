## ADDED Requirements

### Requirement: The drawer's text reads at 12 px or more

Every text in the bin drawer MUST render at 12 px or more — labels, summaries, chips, helper
lines and buttons — reading the app.css `--text-xs`, `--text-sm` and `--text-md` tokens
(12, 13 and 14 px); section names MUST be 14 px and body text 13 px. The Cutout summary MUST
use the UI font with tabular numerals, and each parameter's label MUST carry a one-line
`title` hint (at most 70 characters) saying what it does.

#### Scenario: Nothing in the drawer is smaller than 12 px

- **WHEN** the drawer is open
- **THEN** the smallest computed font size in it is 12 px, field labels and summaries are 12 px, and section names are 14 px

#### Scenario: A parameter label carries its hint

- **WHEN** the pointer rests on a parameter label
- **THEN** its title names what the parameter does in one short sentence, e.g. padding: `Material kept between pockets and to the wall.`
