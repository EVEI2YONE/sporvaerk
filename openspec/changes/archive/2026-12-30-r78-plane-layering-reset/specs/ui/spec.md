## ADDED Requirements

### Requirement: Channels sit above the pockets

On the layout plane every channel MUST be drawn above the placed tools, so where a channel's
footprint overlaps a pocket a press grabs the channel, not the tool. The channel MUST keep
its footprint and centre grip, and a tool outside every channel MUST still drag as before.

#### Scenario: A press on the overlap grabs the channel

- **WHEN** a channel's footprint covers a placed tool's pocket and the pointer presses there
- **THEN** the channel is the element under the pointer and the drag moves the channel, not the tool

#### Scenario: A tool outside the channel still drags

- **WHEN** the pointer presses the tool's pocket outside every channel
- **THEN** the drag moves the tool

### Requirement: A moved element can be reset to where it was

The plane MUST remember where every placed tool and channel was before its last move — a
drag, a turn or a burst of arrow nudges — and show a reset handle only while one is
remembered: `data-testid` `reset-<tool_id>` on a tool and `channel-reset-<i>` on a channel,
with an `aria-label` naming the reset. Pressing it MUST put the element back there, post the
board, and remove the handle.

#### Scenario: A drag is undone by its reset

- **WHEN** the user drags a placed tool away and presses its reset handle
- **THEN** the tool returns to where it was before the drag, the board is posted, and the handle is gone

#### Scenario: A turn is undone by the reset

- **WHEN** the user turns a placed tool a quarter and presses its reset handle
- **THEN** the pocket returns to its old centre and turn

#### Scenario: An unmoved element has no reset

- **WHEN** the board loads and nothing has been moved
- **THEN** no reset handle is drawn

#### Scenario: A nudge burst is one move

- **WHEN** the user nudges a channel three times with the arrow keys and presses its reset handle
- **THEN** the channel returns to where it was before the first nudge
