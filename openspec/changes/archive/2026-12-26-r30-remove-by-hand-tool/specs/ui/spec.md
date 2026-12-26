## REMOVED Requirements

### Requirement: A tool can be added by hand from the home page

**Reason**: the form only ever produced tools that could not become a bin (`outline: []` →
`409 tool N has no outline to build a bin from`), or stored a `legacy-*` fixture outline
under an unrelated typed name. The owner asked for the element to be removed from the UI.

**Migration**: the photo uploader is the home page's only tool intake; the demo seed
(`nix run .#demo-seed`) and `POST /api/tools` remain for scripts. A hand-drawn/typed
outline source is deferred to a later change.

## MODIFIED Requirements

### Requirement: The UI ships sample outlines and a seeded demo path

The UI MUST carry the traced sample outlines (millimetres, the tool's frame) as fixtures for
the demo seed, and the flake MUST expose `nix run .#demo-seed` (posting them through the API)
and `nix run .#serve` (the binary with the built SPA, flags forwarded).

#### Scenario: Seed and serve

- **WHEN** `nix run .#serve -- --port P --db D` runs and `nix run .#demo-seed -- http://127.0.0.1:P` posts
- **THEN** `/health` reports 3 tools, each with its outline, and each builds a watertight bin
