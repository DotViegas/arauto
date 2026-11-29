# 0003 — Hub and engine are separate processes

**Status:** decided · **Date:** 09/11/2026

## Context

The WhatsApp engine is a third-party program. Merging it into the hub would force a restart of every engine session at each new version of the hub. Leaving it loose, configured by hand, allows a silent error: an engine session created with the wrong option discards history without warning.

## Decision

Hub and engine remain two processes. The hub is the only one that talks to the engine and is the owner of the configuration of each engine session: it creates, configures, checks and corrects.

## Consequences

- A new version of the hub does not bring WhatsApp down.
- The configuration of an engine session exists in one place only.
- Changing the version of the engine remains an act of whoever installs. The hub does not control containers. (17/11/2026, at the maintainer's request: in the proposal of [0052](0052-a-instalacao-traz-o-motor.md), not built, the recipe of the project pins the version and whoever installs applies it.)
- The hub needs a contract test against the engine at each new version.

## Note of 28/11/2026

The official WhatsApp engine ([decision 0057](0057-a-api-oficial-do-whatsapp-como-segundo-motor.md), proposal) is a second kind of engine that is a remote service run by Meta, not a process beside the hub, so the separation of this decision holds: the hub is still the only client of the engine. One difference: for that kind the hub checks the engine's settings (for example, whether the app is subscribed to the Messaging account) and says what is wrong, but it cannot correct them, because they live in the admin's account at Meta. As this decision asks, each Graph version of Meta needs a contract test; none against the real API exists yet, and the Graph version is a constant of the build. This decision is not otherwise changed.
