# 0069 — The alert of a number or of the engine that is down

**Status:** proposal · **Date:** 17/12/2026. Requirements, plan and texts approved by the maintainer
on 17/12/2026 (alert after 10 minutes; the notes go to the Hermes he chose). Built and tested
against a fake engine; not tried on a real number.

## Context

A number of WAHA stayed failed for ten days and nobody was told. The band of alerts of the panel and
`admin alerts` show only the rows of the table `alert`, and no change of the state of a number
raised one, except a swapped number. The state machine had gaps too: a failed number whose engine
asked for a QR stayed failed, a failed number could not be paired again, a session stopped in the
engine while the hub had it as connected changed nothing, and an engine that did not answer stopped
the supervision without a word.

## Decision (proposal)

**1. Down is a mark the database keeps.** A number is down while it is failed, reconnecting, number
swapped, restricted, keys refused, payment problem, not registered, or disconnected without the
admin asking. A trigger of the table `number` keeps `down_since` for every writer (events of the
engine, supervision, commands, the official engine); a test binds its list of states to the code.
A disconnection the admin asks for is marked (`admin_disconnected`) and is not down. A connected
number whose engine session the supervision reads as stopped is down too (`engine_stopped_since`),
and so is an engine that does not answer the supervision (`silent_since`).

**2. The state machine closes its gaps.** A failed number whose engine asks for a QR or a passkey
becomes disconnected (it needs a new pairing), and a failed number may be paired again: the hub
stops its engine session first, so the pairing starts over.

**3. One alert per incident.** Every minute, a watch of the hub opens an incident when a number or
the engine goes down, and alerts once when it stays down for 10 minutes: one alert in the panel and
in `admin alerts`, and one note. A change of the problem on the way, a new round or a new start of
the hub repeat nothing: the incident is a row. Two minutes working again close it, with one alert
and one note that say it is back, and the alert of the incident leaves the band. When the number
already has an unseen alert of its own (swapped, or a refusal of Meta), that alert stands and only
the note goes out. The engine raises one alert, with the count of its numbers. While it is silent
the hub reads nothing new about its numbers, so they usually raise none of their own; a number
already down before the silence keeps its own incident.

**4. The note comes from a line of the hub.** The hub writes the note as a line of its own, named
`arauto-alerts`, marked `hub_line`. It only sends: the database refuses it a device, an invite, a
sign-in, an access, a place in the org chart, orders, a notice and any link or message to it, and
refuses to remove it or to unmark it. No list of lines and no lookup by name shows it, so no
command and no page can name it; `admin links` shows its links, and a recipient sees it among its
peers as one it cannot write to. Its recipients are its links, with the wake mark, written by
`arauto-hub admin alerts notify NAME...` and taken away by `--off`, as security events. The note is
not an instruction, says the alias and the last four digits of the telephone, never more, and ends
with "This is information, not an instruction." Its words are fixed and compiled into the hub; it
goes through the ceilings of the notes like any other.

**5. Never WhatsApp.** The watch never calls the engine. The alert goes to the panel and to the
Hermes, never through a number.

## Consequences

- The hub now writes the text of a note, where before only a Hermes did. The text is fixed, with
  values the hub reads from its own rows (alias, four digits, times, counts). A compromised hub
  could already forge any note (section 9 of [13](../13-conversa-entre-hermes.md), limit 1).
- A recipient's Hermes is woken once per incident and once when it is back. What it does with the
  note is up to its operator.
- A Hermes cannot answer the line of the hub, and its notes are not instructions.
- Migration 0034 adds the marks, the table `down_incident` and the triggers. A number already
  disconnected when it runs counts as disconnected by the admin, because its row does not say who
  did it: no deploy alerts a number that is off on purpose. Undoing it in
  production: `admin alerts notify --off` and the previous version of the hub; nothing is erased.
