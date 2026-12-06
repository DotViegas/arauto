# 0014 — Bring your own engine

**Status:** proposal, to be validated in the prototype · **Date:** 09/11/2026

**17/11/2026:** at the maintainer's request, the installation is to bring the engine
([0052](0052-a-instalacao-traz-o-motor.md), proposal, not built). When that is built, this decision
describes only the advanced path: an engine of whoever installs, given by address and key. Until
then it describes what exists.

## Context

The engine used today is third-party, is an unofficial WhatsApp client, and the image that was checked declares an undefined license.

## Decision

Arauto does not embed or redistribute the engine. Whoever installs gives the address and the key of their own engine. The engine stays behind an interface, so that another one, including the official API, can come in as an adapter.

## Consequences

- The license, the cost and the risk of the engine belong to whoever installs it, and the project says so clearly.
- The hub checks the version of the engine at start and reports when it is not a tested version.
- A second adapter can be added without touching the core.

## Update of 29/11/2026

The second adapter this decision foresaw exists: the official WhatsApp API (Meta's Cloud API), as a second kind of engine ([decision 0057](0057-a-api-oficial-do-whatsapp-como-segundo-motor.md), proposal, built, covered by tests against a fake Meta, **not tried on a real Meta account**). It does not follow the rule of this decision in one point: nothing is brought by whoever installs, because the engine of that kind is a service run by Meta, reached by a fixed host with the keys the admin pastes once. The decision otherwise holds: Arauto does not embed or redistribute WAHA, and WAHA keeps its exact behaviour. The adapter's code is in the `meta` module of the hub and the tools choose by the kind of the number; the trait `WhatsappEngine` is unchanged. This decision's status does not change.

## Note of 05/12/2026

An organization may now have several engines of the kind `meta_cloud`, one for each official account, each with its own keys ([decision 0061](0061-mais-de-uma-conta-oficial.md), proposal, built, tested against a fake Meta, not tried on a real Meta account). WAHA keeps one engine per organization. This decision's status does not change.
