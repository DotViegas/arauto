# 0004 — The hub only isolates

**Status:** decided · **Date:** 09/11/2026

## Context

It would be easy to put rules of conduct in the hub: hours, forbidden words, service queue, approval of sending. Each of them is an opinion about how an agent should behave.

## Decision

The hub has no business rule. The only thing it imposes is isolation: a Hermes only reaches what it was given. The conduct belongs to Hermes.

## Consequences

- The hub does not filter content, does not answer on its own and does not choose which Hermes acts.
- When two Hermes overlap, the panel warns and does not prevent.
- Purely technical limits need to be justified as isolation ([0020](0020-teto-de-envio.md)).

## Change of 01/12/2026 (decision 0059)

At the maintainer's request of 01/12/2026 (quoted in [0059](0059-passos-nas-conversas-de-ordens.md)). Wording approved by him on 01/12/2026.

On a number that takes orders, when the admin turned it on, the hub sends to the person who gave an order the steps of the run that order started, in short messages. The connector of that Hermes reports the step; the hub composes the message from a fixed prefix and the name of the tool, and judges again that the person may give orders. It is the only message the hub sends that no Hermes decided to send. The hub still does not answer, filter or choose. Nothing else in this decision is reopened.
