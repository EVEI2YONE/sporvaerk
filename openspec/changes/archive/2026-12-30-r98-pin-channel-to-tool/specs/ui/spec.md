## ADDED Requirements

### Requirement: A channel row pins it to a placed tool

Every channel row MUST offer a **Pinned to** select (`data-testid` `channel-pin`) listing
`nothing` and the tools on the board. Choosing a tool MUST set `pinned_to` on that channel and
post the board; moving or turning the tool MUST carry the pinned channels in the board before
it is posted, and taking the tool off the board MUST free its channels.

#### Scenario: A channel is pinned and rides its tool

- **WHEN** the user pins a channel to a placed tool and drags the tool 10 mm
- **THEN** the channel's centre moves 10 mm with it and the posted board carries the pin

#### Scenario: Removing the tool frees the channel

- **WHEN** the user removes a tool that has a pinned channel
- **THEN** the channel stays on the board with its pin cleared
