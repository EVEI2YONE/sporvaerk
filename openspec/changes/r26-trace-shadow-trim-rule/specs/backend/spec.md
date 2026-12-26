## REMOVED Requirements

### Requirement: A cast shadow is trimmed off the traced mask

**Reason**: The trim was written for the older, weaker maskers (isnet, birefnet-general-lite),
whose masks included a cast shadow. With the BiRefNet V2 models the mask already excludes the
cast shadow, and the trim's hue test fires on the tool's own steel (measured: 90 % of what it
removed on the pliers photo came from inside the tool), shredding the mask into 8,094
components and turning an 86-point outline into a 179-point one.

**Migration**: The served mask is the model's mask unmodified; nothing a caller does changes.
`GET /api/traces/{id}/mask` still returns an RGBA PNG of the traced mask, now the model's own.

## ADDED Requirements

### Requirement: The served mask is the model's mask

`POST /api/traces/{id}/trace` MUST trace the saliency mask the model returned, unmodified,
and `GET /api/traces/{id}/mask` MUST serve that same mask: no shadow trim, no hue test, no
region removal. The outline MUST be taken from that mask.

#### Scenario: A shadow-coloured fringe beside a tool stays in the mask

- **WHEN** the model's mask covers a tool and a band beside it whose colour matches a cast
  shadow
- **THEN** the served mask and the outline include that band, unchanged

#### Scenario: The served mask is the traced mask

- **WHEN** a trace has run and the mask is fetched
- **THEN** the mask's pixels are the model's mask pixels and the outline is taken from them
