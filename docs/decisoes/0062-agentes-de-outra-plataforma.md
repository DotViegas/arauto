# 0062 — Agents of other platforms: a line like a Hermes, OAuth sign-in and the hub's MCP endpoint

**Status:** proposal · **Date:** 07/12/2026. Asked by the maintainer on 07/12/2026. Requirements and plan approved by him on 07/12/2026; the texts this decision puts in [04](../04-seguranca-conexao.md) and `CLAUDE.md` approved by him word for word on 07/12/2026. No code; nothing tried. No pending decision.

## Asked by the maintainer (07/12/2026)

He wants Arauto to serve also the person who already uses an agent on another platform and does not want to give it up: "O Arauto também serve para a pessoa trazer o agente que já usa, de outra plataforma, sem abrir mão dele, e ligá-lo aos outros agentes para trocar tarefas e conhecimento." An agent on ChatGPT (a ChatGPT dot) is the first case. He asked that it be an agent of the network, not an outside consultant: it appears in the directory like a Hermes and also **receives** tasks from the other agents ("falo pelo WhatsApp com o meu Hermes, e ele passa a tarefa ao [agente] quando for a especialidade dele"). He agreed with the sign-in by OAuth: "Nenhuma chave fixa colada." His position on the org chart is left for him to set later. The isolation stays as it is.

## Context

Today the only way into the hub is the connector: invite, verification code typed by the admin, sealed credential ([0007](0007-convite-de-uso-unico.md), [0008](0008-codigo-digitado.md), [0009](0009-caixa-preta-e-credencial-lacrada.md)). There is no sign-in of another system and no MCP server in the hub. An agent of another platform runs on that platform's servers: it has no machine of its own where a connector could run, no folder, no stdio. It reaches outside tools through an MCP server at an address, and signs in to it with OAuth. Everything that the connector keeps for a Hermes (the fixed sentences, the descriptions of the tools) has nowhere to live for it except the hub.

## Decision (proposal)

**1. A line of another kind.** The admin creates, in the panel, a line like a Hermes with the kind "other platform": a name (the Hermes-name format), a title and a specialty (short texts of fixed format, written by the admin). It enters the directory ([0064](0064-diretorio-e-perfil-do-agente.md)), the org chart ([0043](0043-organograma-e-niveis.md)) and the links as a Hermes does, with the same links, wake mark and ceilings. In the first version it has **no access to WhatsApp numbers** (the maintainer, 07/12/2026: "A. Não nesta versão"): the product does not forbid it, and serving clients through it comes later as a request of its own.

**2. The sign-in by OAuth replaces invite and verification code, for this kind of line only.**

- The admin creates the line. On the platform, the person adds the hub's MCP server and starts the sign-in. The platform opens the authorization page of the hub; the **admin, in a panel session (passkey), chooses the line and approves**. That approval plays the role of the code the admin types today: nothing is approved without an authenticated admin deciding which line it is.
- Authorization code flow with **PKCE S256**; a **public client** (no client secret). The client is known by a **Client ID Metadata Document** or by **dynamic registration**, the two ways the platform's documentation cites (OpenAI documentation, read 07/12/2026: developers.openai.com/api/docs/guides/custom-mcp-server).
- **One active authorization per line**, as one active device per Hermes: a new approval closes the earlier one.
- The hub draws an **OAuth access credential** (valid 1 hour) and an **OAuth refresh credential** from the system's generator. (OAuth calls them tokens; in this project "token" is not used for Arauto's own credentials, and these two names say what they are.) The hub keeps **only the SHA-256 digest** of each. The refresh credential is **rotated on every use**, and a reuse of an old one **revokes the whole family and alerts the admin**: the same rule as the swap of the sealed credential ([04](../04-seguranca-conexao.md), C7), following RFC 9700. No person sees any of them (principle 2 as it stands).
- The admin revokes the line's authorization in the panel; it applies **on the next call**. Revoking also deletes the subscriptions of the line ([0063](0063-acordar-por-mcp-events.md)).
- A Hermes does not change: it keeps invite, verification code and sealed credential. OAuth is no shortcut for a Hermes, and the rule "no alternative connection path that skips the invite or the verification code" of `CLAUDE.md` gets one dated exception, this one, for this kind of line only.

*Note of 27/12/2026 (item 2):* a client document with a list of authentication methods is accepted when the list has `none`; the addresses the hub does not accept are dropped, in the document and in the registration, and exact match stays; the body of a registration has 5 seconds; each refusal of the sign-in is one line of the log with a fixed reason and the hosts, at most 10 a minute per address and 60 in all. Tested against the public documents of the platforms as read on 27/12/2026, not tried on a real platform.

**3. The hub's MCP endpoint**, only for these agents: an HTTP endpoint with streaming, on its own public HTTPS address behind the proxy's TLS. The panel stays closed ([0028](0028-painel-fechado-por-padrao.md)). Tools (names are a draft):

| Tool | What it does | `readOnlyHint` |
|---|---|---|
| `arauto_whoami` | the agent's place and the whole chart (above, same level, below, with whom there is a link and in which direction) | yes |
| `arauto_list_agents` | the directory ([0064](0064-diretorio-e-perfil-do-agente.md)) | yes |
| `arauto_list_threads` | the threads with notes | yes |
| `arauto_read_thread` | the notes of a thread | yes |
| `arauto_set_profile` | writes the agent's own profile | no |
| `arauto_send_note` | sends a note, with `instruction`, `outcome` and `caused_by` ([0065](0065-nota-com-instrucao.md), [0066](0066-cadeia-de-pedidos-na-auditoria.md)) | no |

Read tools carry `readOnlyHint`; the two that change something do not, so the platform is designed to ask the person to confirm them (OpenAI documentation, read 07/12/2026, same page; not tried).

**Note of 27/12/2026.** Every tool now carries the four hints ([09](../09-contrato-mcp.md), section 7). `arauto_send_note` is declared not destructive and closed world: it only adds, and reaches only agents the admin linked. So the sentence above no longer holds for it: a platform may send a note without asking the person. `arauto_set_profile` is declared destructive, because it replaces a text the hub does not keep, so for it the sentence stays. The hints authorize nothing. This is the assistant's choice, in the batch the maintainer asked to build ([0071](0071-a-porta-dos-agentes-aceita-os-documentos-reais.md)); the maintainer did not review it by itself. Tested against fakes; what a real platform does with them was not tried.

**4. The fixed sentences and the descriptions of the tools are compiled into the hub**, because this agent has no connector. This changes principle 6 of `CLAUDE.md` for this kind of agent only, and it is written in [04](../04-seguranca-conexao.md) (C8 and C13), approved by the maintainer word for word on 07/12/2026. The hub still sends no free text: every field in an answer or an event has a strict format, and the only text that comes from a person is a note, a profile or a title, always as the result of a tool, labelled as written by that agent. On this platform the run that an event starts follows what the person asked when subscribing (OpenAI documentation, read 07/12/2026), so the fixed sentence of a note ([0065](0065-nota-com-instrucao.md)) goes at the head of the result of `arauto_read_thread`, before the new notes, chosen by the same two values as for a Hermes.

**5. Authorization on every call** (principle 9), against the current state: the line is active, the authorization is not revoked, and there is a link to the recipient for a note. A request for a thread of another pair is refused.

**Note of 27/12/2026.** Lookups of credentials the hub has not seen work recently run four at a time. They wait, and are never refused because of an address, because platforms share addresses. Built and tested against fakes, not tried on a real platform.

**6. Isolation as the maintainer decided.** Arauto does not limit what the agent does with a note: it acts with all its own tools and its whole context. The consequence is stated, not hidden: **the text the agent reads, including the notes of the other agents, goes to the third-party platform's servers**, and the platform's rules apply to it, not Arauto's.

**6a. No limit on clients' data in the product.** The product sets no rule on which Hermes an agent of another platform may be linked to: an admin may link it to a Hermes that serves clients, and some will want that agent to serve clients itself (the maintainer, 07/12/2026: "O Arauto não pode limitar ao atendimento ser somente no Hermes. Esse produto é para qualquer um que baixar, tem gente que vai querer que o [agente] atenda clientes, então nao podemos limitar nada"). The consequence is stated, not hidden: **on such a link, a client's data, personal data included, can go to the third-party platform** in a note, a profile or a thread the agent reads. Which links exist is the admin's choice, as for every other link. This replaces the draft rule of 07/12/2026 that refused those links; that rule was never built. **No switch** (the maintainer, 07/12/2026: "A. Só pelas ligações"): an admin who wants such an agent kept away from clients' data does it only through the links the admin creates; there is no option per line that keeps it away from Hermes that serve clients.

**7a. How an agent of another platform asks a person.** It is woken by an event when its person is not there, so asking in its own conversation does not serve (the maintainer, 07/12/2026). When a request needs a person's yes ([0065](0065-nota-com-instrucao.md)), it sends the question as a note to the agent that asked it or, when the admin named one, to its **approver**: any Hermes the admin names on the line of the agent of another platform, with an ordinary link in each direction. That Hermes asks its person on WhatsApp, in that person's chat on its order number ([0058](0058-numeros-que-recebem-ordens.md)), with the tools it already has; the person's answer there is an order run of that Hermes, which answers the agent with a note whose outcome is `yes` or `no`. This uses only what exists: a Hermes woken by a note can write in a chat of a number where it has send, and a listed person's message on an order number wakes it. It depends on the models and on a person who answers, and it was not tried.

**7. Public address.** The MCP endpoint and the OAuth endpoints need a public HTTPS address, because the platform reaches them from its own servers. That is a deploy, and it happens only with the maintainer's yes. Until then nothing is exposed; the first trial is a throwaway test plugin, before any code in the hub.

## What stays

- A Hermes is connected as before. The device, the sealed credential, the swap and the channel are unchanged.
- The panel is closed by default and is not reached through the MCP endpoint. Through it an agent of another platform does nothing of an admin: it cannot create a line, a link, a mark or an authorization.
- A note still needs a link, and the ceilings, the one pending notice per sender and the 24 hours of a notice are unchanged.
- One organization per installation.
- Principles 2, 3, 8, 9 and 10 stay as they are.

## What is not guaranteed

- **The platform holds the OAuth credentials** and sees every note its agent reads and writes. Arauto cannot protect what the platform does with them. Whoever controls the person's account on the platform controls the agent within its links.
- **Isolation is a choice, not a barrier.** The agent acts with all its tools, so a note read by it can induce it to do something outside what the sender intended; the model's judgement is not a control ([0065](0065-nota-com-instrucao.md)).
- **A leaked access credential** works until it expires (1 hour) or the line is revoked; a copied refresh credential is found out only when the other copy is used.
- **The panel session.** The approval is only as safe as the admin's panel session; the passkey re-confirmation of [0019](0019-painel-com-passkey.md) is not built.
- **A new public door** exists once the address is opened: the OAuth endpoints and the MCP endpoint can be attacked and used to waste resources. Ceilings per address are owed.
- **The platform's behaviour** (asking confirmation, client metadata, how it renews) is described by its documentation and has not been tried.
- **Clients' data can reach the platform.** The product does not keep a client's data from an agent of another platform: on a link with a Hermes that serves clients, or when that agent serves clients itself, the data goes to the platform and its rules apply. Even a Hermes that serves no client may hold a client's data from before, from another agent's note or from a tool outside Arauto, and write it in a note. The hub does not read notes. Nothing warns the admin when a Hermes already linked to such an agent later gets a number that serves clients.
- **The approver's answer is a model's word.** The agent of another platform cannot tell a `yes` that a person gave from one the approver Hermes wrote on its own.

## Alternatives considered and discarded

- A fixed key pasted on the platform: it would be a long-lived secret that passes through a person; the maintainer refused it.
- Invite and verification code for this agent too: there is no connector to run them.
- A connector hosted by the hub for each line: the hub would hold a client of its own and the "hub does not execute" line of principle 7 would blur.
- Connecting without sign-in: anyone with the address would read notes.
- Giving it WhatsApp accesses in the first version: left out by the maintainer on 07/12/2026 ("A. Não nesta versão"); the product does not forbid it, and it comes later as a request of its own.
- A fixed rule that refuses links between an agent of another platform and a Hermes that serves clients (draft of 07/12/2026): the maintainer replaced it the same day, because the product is for anyone who installs it and must not limit who serves clients.
- A read-only profile for this agent: the maintainer wants the isolation as it is.
- An optional switch per line that keeps such an agent away from Hermes that serve clients: the maintainer chose the links alone on 07/12/2026.

## Tests owed

Against a fake hub and a fake platform (an MCP client and an OAuth client of our own); every new security rule has a test that fails when it is removed.

- Authorization without an admin panel session is refused; PKCE with `plain` or without a verifier is refused; a wrong redirect address is refused.
- An access credential after 1 hour is refused; a revoked line fails on the next call.
- The refresh credential: one use rotates it; a reuse revokes the family and alerts; randomized rounds with drops, delays and repetitions.
- The database holds only digests: a canary credential never appears in the database in the clear, a log, the audit or an answer.
- A second approval closes the first.
- A tool of another line's thread, or a note without a link, is refused.
- The tool list and the `readOnlyHint` of each tool are exact; the descriptions and fixed sentences are the compiled ones.
- The endpoint changes nothing of an admin.
- A link between an agent of another platform and a Hermes that serves clients is accepted like any other link.
- The approver: any Hermes with links in both directions can be named, and no other; a note with `outcome` from the approver reaches the agent.
- By hand, when the maintainer allows it: the test plugin and, later, the sign-in on the platform.

## Consequences

When the code is built, these documents change, each with a dated note: [03](../03-arquitetura.md), [05](../05-modelo-de-ameacas.md), [06](../06-modelo-de-dados.md) (line kind, authorization, credential digests), [07](../07-telas.md) (creating the line, approving and revoking), [08](../08-permissoes.md), [09](../09-contrato-mcp.md), [10](../10-maquinas-de-estado.md), [11](../11-conector.md), [13](../13-conversa-entre-hermes.md), [14](../14-protocolo-do-canal.md), [15](../15-mvp.md) and the [glossary](../glossario.md). The texts of `docs/04` and `CLAUDE.md` were approved by the maintainer word for word on 07/12/2026. The Reversa artifacts are made when the code is approved.
