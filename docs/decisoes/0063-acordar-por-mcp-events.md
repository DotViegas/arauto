# 0063 — Waking an agent of another platform with MCP Events

**Status:** proposal · **Date:** 07/12/2026. Asked by the maintainer on 07/12/2026. Requirements and plan approved by the maintainer on 07/12/2026; the text this decision puts in [04](../04-seguranca-conexao.md) approved by him word for word on 07/12/2026. No code; nothing tried.

## Asked by the maintainer (07/12/2026)

An agent of another platform ([0062](0062-agentes-de-outra-plataforma.md)) must also **receive** tasks, not only ask. He proposed that Arauto expose an event, "nova tarefa/nota para você", through MCP Events: the agent subscribes once and is woken by it, like the notice that already exists for the Hermes. He asked to check the run limits, whether the woken run uses the agent's memory and whether it works on the plan in use. A scheduled task of the platform does not serve as the main way ("roda no máximo de hora em hora e pode pausar sozinha"); if a frequent check is needed, it runs on the Arauto server, and the agent is woken only when there is something. The public HTTPS address of the callback is a deploy and depends on his yes.

## Context

The notice of a note is a pointer ([0018](0018-aviso-e-ponteiro.md)) that the hub puts in a queue with a deadline of 24 hours, a lease and the id as the idempotency key. The connector turns it into a fixed sentence and wakes the Hermes. An agent of another platform has no connector and no open connection to the hub: it is woken only if the platform calls it.

## What was checked, and what was not

**Facts, from the platform's documentation (OpenAI documentation, read 07/12/2026: developers.openai.com/plugins/build/mcp-events). Not tried by us:**

- The MCP server implements three methods on its MCP endpoint: `events/list`, `events/subscribe` and `events/unsubscribe`.
- In `events/subscribe`, ChatGPT gives a **callback URL** and a **signing secret** that starts with `whsec_` (24 to 64 bytes).
- The server confirms the callback with a **signed verification challenge** before accepting the subscription.
- Each event is a **POST signed to the Standard Webhooks pattern** (HMAC-SHA256), at most **256 KiB**.
- ChatGPT renews the subscription before the time the server gives in `refreshBefore`.
- It is available "in Work chats on ChatGPT web, in Work chats in the desktop app with Cloud selected, and with dots". The person asks for the subscription in the conversation.

**Not checked (no page says it; only a trial answers):**

- Availability **per plan**, including the plan in use.
- The **run limits** for MCP events. The figures "30 per hour and 720 per day" exist only on OpenAI's page for tasks triggered by events of other services (help.openai.com/articles/10291617); whether they apply here is unknown.
- Whether the **woken run uses the agent's memory**.
- Whether the platform **reaches a server without a public address** (the design assumes it does not).
- Whether a server hosted by the platform itself can send events, and whether it accepts events from a server with no sign-in (the page speaks of an "authenticated endpoint").

None of this is a fact until the test plugin runs. Where the platform does not behave as stated, this decision is wrong in that point and is rewritten.

## Decision (proposal)

**1. The event.** The hub's MCP endpoint declares one event, `note.received`, with no arguments. Its data are fixed-format values only: `from` (the sender's name), `thread_id`, `count`, `instruction` (yes or no) and `position` (`above`, `same`, `below` or `unplaced`, see [0065](0065-nota-com-instrucao.md)). **Never text**: the event is a pointer, as the notice is. The agent reads the notes with its tools.

**2. Subscribing.** Only the authorized agent itself can subscribe, on its own line. The callback must be `https://` and public; the hub checks it with its single HTTPS client (item 4), refuses redirects, and answers the verification challenge, signed, before accepting. **At most 4 subscriptions per agent.** A subscription lasts **24 hours** by default and **7 days** at most; it is not renewed after `refreshBefore`, and then the hub stops delivering and deletes the secret.

**3. The signing secret.** It is born at the third-party platform and arrives machine to machine, in `events/subscribe`; **never through a person**. It must be read back to sign each delivery, so it is **sealed with the organization key** in the same request, **never shown, logged, audited or returned**, and **deleted** when the subscription is cancelled, expires or the line is revoked. This follows the second exception of principle 2 (a long-lived secret that is born at a third-party platform), here with a short life and without a person typing it.

**4. Delivery reuses the notice queue.** `eventId` is the notice id: the same note never becomes two events. The POST goes through the hub's **single HTTPS client** (`crates/arauto-hub/src/fetch`): `https://` only, public IP addresses only, connecting to the address it checked. For this use **redirects are refused**. On failure it retries with growing wait until the notice deadline. **410** deletes the subscription; **413** is not retried. The ceilings of notes apply equally.

**5. No scheduled task of the platform.** Without an active subscription the note waits in the queue and the agent sees it when it next calls the hub (`arauto_list_threads`). Any frequent check, if one is ever needed, runs on the hub.

**Note of 27/12/2026.** `events/unsubscribe` also takes the event, the arguments and the webhook address the subscription was made with, not only its `id`. A subscription belongs to the sign-in that asked for it: it is written only while that sign-in is active, and ends with it. Built and tested against fakes, not tried on a real platform.

## What stays

- The notice queue, its deadline of 24 hours, the lease, the id as idempotency key and the ceilings of [0032](0032-conversa-entre-hermes-no-mvp.md).
- The hub sends no free text: the event carries values of fixed format and nothing else.
- A Hermes is woken as before, by its connector.
- A note still needs a link.

## What is not guaranteed

- **The platform may not call back at all**: no subscription, a subscription not renewed, a plan that does not offer it. Then the note waits for the agent's next call, and may expire after 24 hours.
- **A woken run may be limited or stopped** by the platform; Arauto cannot see it.
- **Delivery is at least once and may be late**; the platform may receive the same `eventId` twice and must discard the repeat.
- **The callback is an outbound call to an address the platform chose.** The hub refuses an address that is not public, but the DNS check has the limits of the fetch module (it trusts the resolver and the moment of the check) ([04](../04-seguranca-conexao.md), section 6, item 22).
- **An invaded hub** can send events for notes that do not exist, as it can forge a notice; the event is a pointer, and the agent finds no note by the tool.
- **The signing secret** is sealed but readable by the hub, by design; whoever holds the hub and the master key can sign events as the hub.

## Alternatives considered and discarded

- A scheduled task of the platform as the main way: it runs at most every hour and may pause itself.
- Keeping the secret as a digest: a digest cannot sign.
- Showing the secret to the admin to paste: it would pass through a person.
- Following redirects: the checked address would not be the one finally reached.
- A queue of its own for events: the notice queue already has the deadline, the lease and the idempotency key.
- Text in the event, for convenience: the event would write into the start of a run.

## Tests owed

Against a fake platform with its own verifier of the Standard Webhooks signature, independent of the hub's code; each new rule has a test that fails without it.

- An event signed correctly is accepted by the independent verifier; a changed body or timestamp is not.
- A callback with a private IP, without HTTPS, or that redirects is refused; a name that resolves to a private address is refused.
- The challenge is answered signed; a wrong secret fails the subscription.
- The same note gives the same `eventId`, delivered once as accepted; a repeated call does not create a second event.
- 410 deletes the subscription and its secret; 413 is not retried; other failures retry with growing wait, up to the notice deadline; expiry of the notice stops it.
- A fifth subscription is refused; a lifetime above 7 days is cut.
- The secret never appears in the database in the clear, a log, the audit or an answer (canary); it is gone after cancel, expiry and revoke.
- No text in an event: a canary in a note does not reach the event.
- By hand, in the test plugin, before any code: whether the platform subscribes, renews and delivers, and the points of "not checked" above.

## Consequences

When the code is built, these change with a dated note: [03](../03-arquitetura.md), [05](../05-modelo-de-ameacas.md), [06](../06-modelo-de-dados.md) (subscription, sealed secret), [07](../07-telas.md), [08](../08-permissoes.md), [09](../09-contrato-mcp.md), [10](../10-maquinas-de-estado.md) (the subscription's states), [11](../11-conector.md), [13](../13-conversa-entre-hermes.md), [14](../14-protocolo-do-canal.md), [15](../15-mvp.md) and the [glossary](../glossario.md). [04](../04-seguranca-conexao.md) (C13 and section 4) carries its text, approved by the maintainer word for word on 07/12/2026.
