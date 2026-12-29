# 0071 — The door of the agents takes the documents the platforms really publish

**Status:** proposal, built · **Date:** 27/12/2026; item 9 on 28/12/2026. The maintainer asked for the study and for this
batch of fixes on 27/12/2026; the choices inside it and the wording are the assistant's. Built and
tested against fakes and copies of the public documents read on 27/12/2026; not tried on a real
platform.

## Context

Decisions [0062](0062-agentes-de-outra-plataforma.md) to [0068](0068-openbot-na-rede.md) opened a door
for agents of other platforms, whose automatic tests ran only against fakes written from the
documentation. Compared on
27/12/2026 with the client documents that ChatGPT, Claude, Cursor (which Grok Bot signs in through),
Claude Code and OpenBot publish, the hub was stricter than they are: it refused the documents of
ChatGPT and Cursor whole, and said nothing about it in the log. The same reading found defects behind
the door.

## Decision (proposal)

**1. The client document.** When it lists its authentication methods, the list rules, and it needs
`none`; without a list, the single value rules as before. Redirect addresses the hub does not accept are
dropped, in the document and in a registration, and a client with none left is refused. What is kept is
still compared exactly, and nothing more is accepted than before: a return to this computer is only for
OpenBot's exact document.

**2. A registration that returns only to this computer** gets 403 in place of 400. OpenBot goes on with
its client document only after a 401 or a 403 (read in its source, v0.96.8).

**3. Grok Bot through Cursor** is known by two whole addresses of `www.cursor.com`, and shown as "Grok
(Cursor)". The one of `/agents/` also serves other agents of Cursor, and the approval page says so.
Cursor sends both on to `cursor.com`, and Grok Bot's from there to its application (read on 27/12/2026).
A browser checks every redirect after a form, so the approval page allows those fixed places, for these two
addresses only. Without them the browser blocked the return after the sign-in was already approved (seen in
a Chromium browser with local servers that make the same jumps).

**4. Refusals are seen.** Each refused step of a sign-in is one line of the log: a fixed reason and the
hosts, never an address, a name, a code or a credential. At most 10 a minute per address and 60 in all.

**5. A subscription belongs to the sign-in that asked for it.** It is written only while that sign-in is
active, held until the commit, so it cannot pass to the next one or outlive a revocation.
`events/unsubscribe` also takes the event, the arguments and the address.

**6. Strangers wait, nobody is refused.** Lookups of credentials the hub has not seen work recently share
four turns. Addresses are not counted, because the platforms call from shared ones. The body of a
registration has five seconds to arrive.

**7. The four hints of MCP on every tool.** `arauto_send_note` says it is not destructive, so a platform may
send a note without asking the person. `arauto_set_profile` and `arauto_set_team` say they are, because they
replace something the hub does not keep. The hints authorize nothing.

**8. OpenClaw waits for its connector** ([0067](0067-openclaw-pelo-conector.md)). Every connector is refused
for a line of this kind, without spending the invite, WhatsApp makes no notice for it, and the panel shows
the kind as "Not available yet". The protocol version does not change.

**9. A sign-in left open closes after 30 minutes** (28/12/2026; the maintainer approved the sentence of
[04](../04-seguranca-conexao.md), C13). The time counts from the creation of the line or from "Sign in
again". After it the approval page does not offer the line, an approval is refused and writes nothing, and
the list says "Sign-in closed". The hub compares the time on every approval; no job closes it. An approval given in time still has the
minute of its code to be completed.

## Consequences

- Nothing here says that a platform works with Arauto. That is known only after a trial with a real account.
- Whether Grok Bot really returns to one of the two addresses is not known. If it returns to `localhost`,
  this is not enough, and accepting it would change [04](../04-seguranca-conexao.md).
- The places Cursor sends the browser on to are fixed in the hub. If Cursor changes them, the browser blocks
  the return again, and the person has to sign in again after an update of the hub.
- Enough addresses together can hide a real refusal in the log for a minute, and enough connections together
  delay the first call of a credential the hub has not seen. The port has no ceiling of connections.
- The 30 minutes use the clock of the hub: a clock set back keeps a sign-in open for longer.
- An OpenClaw line that already exists stays in the list, and an invite issued for it leads nowhere.
