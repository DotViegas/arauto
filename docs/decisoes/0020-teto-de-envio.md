# 0020 — Technical send ceiling

**Status:** decided · **Date:** 10/11/2026

## Context

An LLM in a loop can send hundreds of messages and get the number blocked. A ceiling in the hub avoids that, but the hub has no business rule ([0004](0004-o-hub-so-isola.md)).

## Decision

The hub has a send ceiling per Hermes and per number, with a fixed value per minute in the first version. Above it, the sending is refused with the error AR-704. The ceiling comes in as isolation: it protects a number from a Hermes out of control, as one neighbor is protected from another. The hub does not look at the content or at the recipient.

## Consequences

- The starting value, fixed in the first MVP, is 20 sends per minute ([15-mvp.md](../15-mvp.md)). It is calibrated with use.
- The alternative considered, a ceiling adjustable by the admin in the panel, does not go into the first version.
- The care about what to send stays in the instructions of each Hermes.

## Change of 01/12/2026 (decision 0059)

At the maintainer's request of 01/12/2026 (quoted in [0059](0059-passos-nas-conversas-de-ordens.md)). Wording approved by him on 01/12/2026.

A new step message counts in the ceiling of its Hermes and number, and steps use at most 10 of the 20 places in any 60 seconds. Adding lines edits that message and has a limit of its own: one edit each 3 seconds per message and 20 in any 60 seconds per Hermes and number. A step with no place is dropped. The ceiling stays 20. Nothing else in this decision is reopened.
