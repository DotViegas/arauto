# 0068 — OpenBot on the Arauto network

**Status:** proposal · **Date:** 10/12/2026. Requirements and plan approved by the maintainer; the
texts this decision puts in [04](../04-seguranca-conexao.md) (C13, C15, section 4, items 33 to 35 of
section 6 and section 7) and in principle 2 of `CLAUDE.md` approved by him word for word on
10/12/2026. Built and tested against fakes; nothing tried with a real OpenBot.

## Context

OpenBot is a desktop program that runs many AI agents on its person's computer. It speaks MCP and
OAuth like the platforms of [0062](0062-agentes-de-outra-plataforma.md), but three things differ:

- It is a desktop program, known only by its Client ID Metadata Document at
  `https://openbot.run/oauth/mcp-client.json`, and its sign-in returns to `http://127.0.0.1:<port>`.
  It tries port 28417 and takes another one when that is busy. The hub accepted only `https://`
  return addresses, so the sign-in failed.
- It does not call `events/subscribe`. Its way to be told is a routine, reached through its relay at
  `https://signal.openbot.run/v1/webhooks/<id>`, that takes a signed JSON with a `type`.
- One person has many agents in OpenBot, and the hub does not know which should receive the notes.

These facts come from the public document of the client and from reading the installed program
(its text, not running it); nothing was tried live.

## Decision (proposal)

**1. OpenBot is a kind of line.** The kind `openbot` signs in by OAuth, like `dot`, `grok` and `duet`.
The platform is told by the exact `client_id` above, not by the return address, which is
`127.0.0.1`.

**2. The sign-in returns to this computer, only for OpenBot.** For that exact client, the hub
accepts the return `http://127.0.0.1:<port>/<path>` with the path of its document and any port from
1 to 65535 (RFC 8252, section 7.3). `localhost`, `[::1]`, other hosts, the program's own scheme,
users and fragments are refused, and so is this form for every other client; dynamic registration
stays `https://` only. PKCE S256 and the approval of an admin in a panel session stay. The approval
page says that the sign-in returns to this computer.

*Note of 27/12/2026 (item 2):* OpenBot registers itself first, with the loopback address; a registration whose addresses all return to this computer is refused with 403 in place of 400, because OpenBot goes on with its client document only after a 401 or a 403 (read in its source, v0.96.8; not tried). Nothing more is accepted.

**3. The note alert is created in the panel.** OpenBot gets no `events/subscribe`. On an OpenBot
line with an active sign-in, the admin pastes the address of a routine, accepted only as
`https://signal.openbot.run/v1/webhooks/<id>`, and its signing secret, born in OpenBot. The alert has
no challenge and no deadline, lasts until the admin turns it off, the sign-in ends (for any reason except a newer sign-in replacing it) or the line is removed,
and counts among the 4 subscriptions of the line. The signature is always Standard Webhooks, the
one the hub already uses: there is no second format (the plan foresaw a `format` column; only
`origin` was made). The secret is the third-party exception of principle 2 ([04](../04-seguranca-conexao.md), C15).

**4. The delivery.** Same loop and same outbound client as the other callbacks. The body takes the
shape of an OpenBot routine: `type` `note.received`, `occurredAt` and `data` with the pointer
(`from`, `thread_id`, `count`, `instruction`, `position`) and `to`, the OpenBot agent that receives
the notes. Never the text. 2xx is done; 503 (the computer is off or busy) and any other answer are
retried as for the other callbacks; 404 or 410 (routine deleted) and 401 (signature refused) stop the
alert, and the panel says why.

**5. The list of agents and the orchestrator.** An OpenBot agent sends the list of OpenBot's agents
with `arauto_set_team`, a tool only OpenBot lines see, in a strict format with fixed limits; a list
outside them is refused whole. The text is hostile, kept for the panel only and always escaped. The
admin chooses in the panel which agent receives the notes; by default, the one that sent the list;
if the chosen agent leaves a new list, the notes go back to the sender and the panel warns. The hub
only puts that identifier in `data.to`. "Ask OpenBot for the list again" is one signed call
(`agents.requested`, no text) straight to the routine, outside the queue.

**6. One routine forwards.** The hub knows one routine address per line. That routine, in OpenBot,
is the one that hands the note to the agent named in `data.to`; whether the chosen agent wakes is up
to OpenBot.

## What stays

- The hub reads no note and gives the platform no text in the alert.
- The isolation of the hub, the links of the org chart and the revoking on the next call are those
  of the other platform agents.
- The Hermes and the connector do not change; only the version of the connector's build moves
  (0.5.2, [11](../11-conector.md)).

## What is not guaranteed

- The items 33 to 35 of section 6 of [04](../04-seguranca-conexao.md): another program of the same
  computer can start a sign-in as OpenBot; the signing secret went through a person; the list of
  agents is only what OpenBot's agent declares.
- Whether the routine hands the note to the chosen agent and wakes it.
- When the computer is off, the alert is retried for one day and the note stays in the thread.
- Nothing was tried with a real OpenBot.

## Alternatives considered and discarded

- **An address of the program's own scheme (`openbot://`).** OpenBot reserves it, but its document
  lists only the loopback address.
- **Accepting `http://127.0.0.1` for every client.** It would open the loopback return to any
  program that names itself; only the exact identifier of OpenBot has it.
- **A secret drawn by the hub and shown once** (version A of the draft). It would be a third
  exception to principle 2; the secret that OpenBot already holds is pasted instead (the second
  exception, widened to name it).
- **A second signature format.** OpenBot accepts Standard Webhooks, which the hub already speaks.
- **A fixed name for the agent that receives the notes.** The admin chooses; there is no name in the
  code.
- **Giving the secret to an OpenBot agent to hand over.** It could pass through the model.

## Tests owed

With a fake OpenBot in the suite; the real one only with the maintainer's yes:

- The sign-in with the document of OpenBot on port 28417 and on another port; `localhost`, `[::1]`,
  `127.0.0.2`, the program's scheme, another client, port 0, a user in the address and another path
  are refused; no PKCE is refused.
- The approval page says "this computer" and the form may go only to the exact origin of the request.
- The alert accepts only the address of an OpenBot routine; the signature is checked by a verifier
  written in the test from the specification; the body has `type` and `data.to` and no text; 404 and
  401 stop it, 503 repeats; revoking deletes it; the secret never appears in an answer, log or audit.
- Each limit of `arauto_set_team` refuses the whole list; hostile text leaves the panel escaped; a
  chosen agent that leaves the list sends the notes back to the sender; no other kind sees the tool.

## Consequences

[03](../03-arquitetura.md), [06](../06-modelo-de-dados.md) (migration 0033), [07](../07-telas.md),
[09](../09-contrato-mcp.md), [10](../10-maquinas-de-estado.md), [11](../11-conector.md) and the
[glossary](../glossario.md) carry a dated note. [04](../04-seguranca-conexao.md) carries its text and
principle 2 of `CLAUDE.md` its parenthesis, approved word for word by the maintainer on 10/12/2026.
