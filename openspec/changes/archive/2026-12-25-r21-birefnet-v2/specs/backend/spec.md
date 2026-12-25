## ADDED Requirements

### Requirement: The trace models are BiRefNet V2

`POST /api/traces/{id}/trace` MUST accept `birefnet-v2` (the default when the body names no
model) and `birefnet-v2-lite`, and MUST refuse any other model name with 409. Both weights MUST
be packaged from the upstream BiRefNet V2 ONNX exports, fetched by sha256 and cross-checked by
md5, and both run with the same `[1, 3, 1024, 1024]` input at 10 px/mm.

#### Scenario: The default trace names the full V2 model

- **WHEN** a scaled trace is traced with no model in the body
- **THEN** the answer's `model` is `birefnet-v2`

#### Scenario: The lite V2 model is accepted

- **WHEN** a scaled trace is traced with `{"model":"birefnet-v2-lite"}`
- **THEN** the answer's `model` is `birefnet-v2-lite` and it carries at least one outline

#### Scenario: The removed models are refused

- **WHEN** a trace names `isnet` or `birefnet-general-lite`
- **THEN** the answer is 409
