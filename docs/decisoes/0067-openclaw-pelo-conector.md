# 0067 — OpenClaw agents through the connector

**Status:** proposal · **Date:** 07/12/2026. Asked by the maintainer on 07/12/2026. Requirements and
plan approved by the maintainer on 07/12/2026; the text this decision puts in
[04](../04-seguranca-conexao.md) (the introduction, C14, section 4, items 31 and 32 of section 6 and
section 7) approved by him word for word on 08/12/2026. No code; nothing tried with a real OpenClaw.

## Asked by the maintainer (07/12/2026)

Among the agents that can join the network, he chose that an OpenClaw agent joins **through the
connector**, like a Hermes, and not as an agent of another platform
([0062](0062-agentes-de-outra-plataforma.md)).

## Context

An OpenClaw agent runs on its person's machine, behind OpenClaw's gateway, which by default listens
only on the loopback address, port `18789` (<https://docs.openclaw.ai/gateway>). OpenClaw can start
a local tool server over MCP stdio, registered with its own command
(<https://docs.openclaw.ai/cli/mcp/registry>), and its gateway has a hook, `POST /hooks/agent`, that
wakes an agent with a text (<https://docs.openclaw.ai/automation/cron-jobs/webhooks>,
<https://docs.openclaw.ai/gateway/config-hooks>). These pages were read on 07/12/2026 and
08/12/2026; nothing was tried.

The path of [0062](0062-agentes-de-outra-plataforma.md) and [0063](0063-acordar-por-mcp-events.md)
needs a platform that calls the hub and receives events at a public address. A local OpenClaw has no
public address, and giving it one would mean opening the gateway beyond the machine.

## Decision (proposal)

**1. Same entry, same exit.** The admin clicks "Connect an agent", chooses OpenClaw and gives the
name. Invite, verification code, approval, exchange of the credential, quarantine, revocation and
`leave` are those of a Hermes (C1 to C11 of [04](../04-seguranca-conexao.md)).

**2. The connector learns the kind from the hub.** The hub keeps, with the invite, the kind the admin
chose, and says it in the answer to the enrollment. The connector does not guess the platform from
the machine. (The assistant's choice, not part of the approved text.)

**3. Registration.** At the end of the enrollment the connector registers itself with
`openclaw mcp add arauto --command <path> --arg mcp --no-probe`, built as separate arguments, with
no shell. The entry carries no secret. `leave` removes it with `openclaw mcp unset arauto`; when
OpenClaw answers that the server does not exist, it counts as already removed (to be proven while
the gateway runs).

**4. Waking.** The connector wakes the agent through the gateway's own hook, on the loopback address
only, with a hook token of its own when there is none, and never with the gateway's access token.
The hook and the token take effect only after `openclaw config validate` and
`openclaw gateway restart`, which the person runs once; the connector does not restart the gateway.
The running connector reads the hook token from OpenClaw's configuration with OpenClaw's own
command, keeps no copy and logs nothing of it (to be proven). In the body goes only the fixed
sentence compiled into the connector, with `waitForCompletion`, and in the header an
`Idempotency-Key`. If the gateway listens beyond the machine, the connector stops and changes
nothing.

**5. Notes only, at first.** The connector sends no OpenClaw session key (`sessionKey`) and leaves
`hooks.allowRequestSessionKey` as it is. An OpenClaw agent is woken only for notes, never for
WhatsApp chats, until a trial proves that the OpenClaw session key keeps each contact's
conversation apart. Turning that option on is one more change in OpenClaw's configuration, and the
text of [04](../04-seguranca-conexao.md) that says so changes again only with the maintainer's yes.

**6. The end of a run is a status.** The connector keeps only `ok`, `error` or `skipped`. It shows no
steps of an order run for an OpenClaw agent ([0059](0059-passos-nas-conversas-de-ordens.md) applies
only to Hermes).

**Note of 27/12/2026.** Until the connector side exists, the hub refuses every connector for a line of this kind (AR-401), without raising the protocol version, and makes no WhatsApp notice for it. Built and tested against fakes.

## What stays

- The connector opens no port, runs no command from the hub and shows no secret.
- The hub sends no text to wake; the sentence is fixed in the connector.
- The gateway's access token is never read or changed.
- The isolation of the hub and the links of the org chart are the same as for a Hermes.

## What is not guaranteed

- The items 31 and 32 of section 6 of [04](../04-seguranca-conexao.md): the hook token lets in
  whatever reads it on that machine and does not say who called; the end of a run is a status, not
  a report, and its replay lasts 5 minutes after the end of the run and is lost when the gateway
  restarts.
- **A copy of the connector must be running to wake.** Only the leader receives notices
  ([11](../11-conector.md), section 3). OpenClaw keeps an MCP server alive per session and retires
  it at the end of a detached one-shot run (<https://docs.openclaw.ai/cli/mcp/registry>). When no
  copy runs as a notice arrives, nothing wakes the agent. To be proven; if it fails, the design
  changes and the text of [04](../04-seguranca-conexao.md) goes back to the maintainer.
- **Which agent wakes.** The body carries no `agentId`: OpenClaw wakes the owner it resolves, and
  refuses the call when it resolves none. The registration `mcp.servers.arauto` holds for the whole
  OpenClaw installation: whether every agent of it sees Arauto's tools is to be proven.
- **Where the output of a run goes.** OpenClaw delivers by default (`deliver` is `true`), and without
  a destination a successful output can become an event of the person's main session
  (<https://docs.openclaw.ai/gateway/config-hooks>). The connector neither reads nor stops it.
  Stopping it needs `deliver: false`, a field outside the approved body, and enters only with the
  maintainer's yes.
- **A hook token given as a reference** `${NAME}`: the gateway keeps `NAME` out of the environment,
  the connector does not look for it elsewhere, and then no notice wakes the agent; `status` says so
  (to be proven).
- **Asking again.** The connector asks again with the same `Idempotency-Key` only up to 5 minutes
  after the connection dropped. After that the end is unknown and no new call leaves: OpenClaw's
  pages do not say what the same key does later, and it may wake the agent again. The connector does
  not know whether the gateway restarted.
- **A hub that lies about the kind** makes the connector register in the other program, and for
  OpenClaw turn its hook on, when that program is on the machine.
- The hook and its token stay on after `leave`.
- If OpenClaw's tool profile hides MCP tools, the woken run does not see Arauto's tools.
- Nothing was tried with a real OpenClaw.

## Alternatives considered and discarded

- **OpenClaw as an agent of another platform** (OAuth and MCP Events, 0062 and 0063): it needs a
  public address for the events and would open the gateway.
- **Using the gateway's access token**: it gives much more than waking, and it belongs to the person.
- **Sending the OpenClaw session key (`sessionKey`) of a contact from the start**: it needs one more
  option turned on, and nothing shows yet that it keeps the conversations apart.
- **Reading what the run did**: the hook does not give it, and the connector reads no content.
- **Keeping a copy of the hook token in `~/.arauto`**: it would change section 4 of
  [04](../04-seguranca-conexao.md), approved by the maintainer.

## Tests owed

With a fake OpenClaw in the suite, and a real one on a test machine, never in production:

- The registration command is built as separate arguments, with `--no-probe`, and carries no secret.
- With the hook off or without a token, the connector turns it on and saves a token drawn from the
  system's generator, with OpenClaw's own command; the gateway's access token is never read.
- The hook and the token work only after `openclaw config validate` and `openclaw gateway restart`;
  before that, `status` says nothing wakes.
- The running connector reads the hook token with OpenClaw's command and never writes it to a file
  or a log; with `hooks.token` as `${NAME}`, nothing wakes and `status` says so.
- With the gateway listening beyond loopback, `join` stops with an error that says why and changes
  nothing.
- The body of the hook carries only the fixed sentence and `waitForCompletion`, with the
  `Idempotency-Key` in the header; a repeated notice sends identical bytes; no OpenClaw session key
  (`sessionKey`) is sent.
- `ok`, `error` and `skipped` are kept; any other answer is an error; no text of the run is stored or
  logged.
- A lost answer is asked again with the same `Idempotency-Key` only up to 5 minutes after the drop;
  after that the end is reported as unknown and no new call leaves.
- A WhatsApp notice for an OpenClaw agent is not turned into a wake.
- `leave` removes the registration with `openclaw mcp unset arauto`, counts "does not exist" as
  removed, and keeps the hook and its token.
- A canary in a note, a profile and a telephone never appears in what the connector sends to the hook.
- On the test machine, before any text changes: the `--no-probe` registration while the gateway
  runs; where OpenClaw keeps the token; whether a copy of the connector is alive when a notice
  arrives, in a session and after a one-shot run; which agent wakes, and whether every agent of the
  installation sees Arauto's tools; where a successful output goes; and whether the OpenClaw session
  key keeps contacts apart.

## Consequences

When the code is built, these change with a dated note: [03](../03-arquitetura.md),
[05](../05-modelo-de-ameacas.md), [07](../07-telas.md), [11](../11-conector.md),
[14](../14-protocolo-do-canal.md) (the kind in the answer to the enrollment), [15](../15-mvp.md) and
the [glossary](../glossario.md). [04](../04-seguranca-conexao.md) carries its text, approved by the
maintainer word for word on 08/12/2026.
