# 0022 — Engine with no public port, watched by the hub

**Status:** decided · **Date:** 09/11/2026

## Context

The engine has its own API and its own panel. Whoever reaches them configures an extra destination for the events and copies every message without going through invite, code or access.

## Decision

The engine stays only on the internal network, with a key of its own for the installation. The hub checks the configuration of each engine session at start and every 5 minutes; if it finds an event destination that is not the hub, it corrects and alerts.

## Consequences

- The Arauto panel replaces the engine's panel.
- The volume of the engine sessions stays out of the common backup: whoever has it has the WhatsApp.
- Pairing, restarting and removing numbers only through the panel, by an admin.

## Note of 28/11/2026

The Meta webhook ([decision 0057](0057-a-api-oficial-do-whatsapp-como-segundo-motor.md), proposal) is a public path of the **hub**, on a listener of its own, and not a public port of an engine: the engine of that kind is Meta's service. The engine of WAHA stays only on the internal network, as this decision says, and the hub still checks and corrects its configuration. The new listener serves only `/v1/meta/<handle>`, is off unless both `ARAUTO_LISTEN_WEBHOOK` and `ARAUTO_WEBHOOK_URL` are set, and shares no address with the panel or the connectors ([03](../03-arquitetura.md), section 4). This decision is not otherwise changed.
