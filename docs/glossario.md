# Glossary

**Status: proposal.** One name for each thing. The other documents use these terms.

## The parts

| Term | What it is |
|---|---|
| **Arauto** | The project. It has two programs, the hub and the connector, and uses a third one, the engine. |
| **Hermes** | An AI agent (Hermes Agent). In the panel it is a line: the logical identity of the agent, which owns the accesses. |
| **Hermes's LLM** | The language model that decides what Hermes does and runs commands in its terminal. |
| **Hub** | The Arauto server. It has the panel, the port of the connectors and the vault, and talks to the engine. |
| **Panel** | The screens of the hub, used by people. |
| **Connector** | A small program that runs beside Hermes. To Hermes, it is a local tool server. |
| **Engine** | The program that talks to WhatsApp. Today, the WAHA of whoever installs. |
| **Message archive** | The chats kept in the hub. |
| **MCP** | The standard protocol through which an agent uses outside tools. |
| **stdio** | A way for two programs to talk through text input and output, with no network. It is how Hermes talks to the connector. |
| **Hermes's local API** | The address, on Hermes's own machine, through which a run of it is started. |

## The people

| Term | What it is |
|---|---|
| **Admin** | A person with a login in the panel. |
| **Operator** | Whoever gives orders to Hermes through the command channel. It may be the admin. |
| **Organization** | The owner of Hermes, numbers and admins. An installation has one; the database already separates by organization. |

## Command and data

| Term | What it is |
|---|---|
| **Command channel** | Where the operator gives orders to Hermes. It exists outside Arauto and no order goes into it through Arauto ([0005](decisoes/0005-comando-e-dado-sao-separados.md)). When it is a WhatsApp chat with one end on a number of the hub and the admin recorded it, Arauto lets no Hermes write in it; who reads it follows the accesses (proposal, 17/11/2026, [0051](decisoes/0051-quem-da-ordens-a-um-hermes-no-whatsapp.md)). Since 18/11/2026 (proposal, 0051) the Hermes whose command channel it is gets AR-714 when it tries to write there through Arauto, on a connector of protocol version 2; every other Hermes gets AR-705 or AR-712. A command channel outside WhatsApp can be recorded as such (`--orders-outside-whatsapp`): Arauto then refuses nothing for that Hermes (proposal, 18/11/2026, 0051). Since 01/12/2026 (proposal, [0058](decisoes/0058-numeros-que-recebem-ordens.md), built) the admin may also set a number of WAHA to take orders, alone or besides public service: that number is a channel through which the listed telephones give orders to one Hermes through Arauto, and nothing else of Arauto is one. |
| **Own WhatsApp (of a Hermes)** | The telephone Hermes's WhatsApp bridge runs on, where it takes orders. It may or may not be a number of the hub. Proposal, 17/11/2026 ([0051](decisoes/0051-quem-da-ordens-a-um-hermes-no-whatsapp.md)). |
| **Role (of a number)** | What a number is for: **Public service** (the default; what people write is data), **Orders for {hermes}** or **Public service and orders for {hermes}**. One role per number, set only by an admin. Proposal, 01/12/2026 ([0058](decisoes/0058-numeros-que-recebem-ordens.md)). |
| **Order number** | A number of WAHA that takes orders for one Hermes from the telephones on its list, with or without public service. An official number is never one. Only that Hermes may have access to it. Proposal, 01/12/2026 ([0058](decisoes/0058-numeros-que-recebem-ordens.md)). |
| **List of telephones that give orders** | The at most 16 telephones, typed by the admin and sealed, whose messages, on a number that takes orders (with or without public service), are orders. Two telephones are one person only when their canonical form (0054) is the same. The prefill from the record is a one-time start. Not the record of 0051, which is kept per Hermes for its own WhatsApp. Proposal, 01/12/2026 (0058). |
| **Public service** | The role every number has until the admin changes it: anyone may write, and what they write is data, never an order, except from the listed telephones of a number with both uses. |
| **Public service and orders** | The role of a number of WAHA on which the listed telephones give orders to one Hermes and everyone else is served as the public. Proposal, 01/12/2026 ([0058](decisoes/0058-numeros-que-recebem-ordens.md)). |
| **Step (of an order run)** | A short message with the name of a tool that the run of an order started, sent by the hub to the person who gave the order, where the admin turned it on. Proposal, 01/12/2026 ([0059](decisoes/0059-passos-nas-conversas-de-ordens.md)). |
| **Hermes's conversation platforms** | The platforms on which Hermes talks: the command channel and the others. |
| **Number** | A WhatsApp account paired in the engine. |
| **Alias** | The name the admin gives a number in the panel. |
| **Pair** | To link a number to the engine, with the phone. It applies only to numbers. |
| **Pairing code, QR** | What the phone reads or types to pair. A short-lived secret. |
| **Linked device** | Each device or program linked to a WhatsApp account, as it appears on the phone. The engine is one of them. |
| **Chat** | A contact or a group inside a number. |

## Connecting a Hermes

| Term | What it is |
|---|---|
| **Connect** | To link an agent to the hub: a Hermes or an OpenClaw agent through the connector, or an agent of another platform through OAuth sign-in (proposal, 07/12/2026, decisions 0062 and 0067). For numbers, see "pair a Hermes" in "Words we do not use". |
| **Connection sentence** | **Proposal, not tried on a real Hermes.** A short message in the first person, in the language of the panel, that the admin copies from the panel and sends to Hermes as a new message in its command channel. It carries the address of the instruction page, the hub address, the hub key, one connector digest per system (Linux, Windows, macOS) and the invite ([decision 0042](decisoes/0042-frase-de-conexao-e-pagina-de-instrucoes.md)). |
| **Instruction page** | **Proposal, not tried on a real Hermes.** A fixed Markdown page, in English, that the hub serves for one invite at `/v1/join/{handle}`. It explains and lists the steps; it is not an order and never holds the invite, the hub key or the connector digest. |
| **Handle** | The random part of the address of an instruction page: 16 bytes from the system generator, kept in the database only as a digest and erased with the invite. It is not the invite and opens nothing but the page. |
| **Block** | The text with the whole command that the admin can copy from the panel and paste into Hermes's command channel. Since the connection sentence, it is the fallback ("Show the command instead"). |
| **Invite** | A temporary secret that goes inside the sentence (or the block). It is never an address: the address of the page holds a handle, which is another thing. It is valid for 15 minutes and for one use. It only serves to ask for a connection. |
| **Enrollment** | The moment a connector presents an invite to the hub. |
| **Connection request** | What an enrollment creates. It gives access to nothing until the admin types the code. |
| **Verification code** | Six digits the connector shows and the admin types in the panel. It is not a secret. |
| **Device** | An installation of the connector, with its identity. A Hermes has at most one active device. |
| **Device identity** | A key pair created on Hermes's machine. The private part never leaves it. |
| **Sealed credential** | An envelope issued by the vault, which the connector keeps and cannot open. To use the hub it has to be swapped for another one. |
| **Seal** | The cipher that closes the credential. Only the hub opens it. |
| **Generation** | The sequence number of each credential issued to a device. The hub also compares the digest of the credential, because after a restoration a number may repeat. |
| **Generation zero** | An approved device that has not confirmed its first credential yet. |
| **Vault** | The part of the hub that draws random values and seals. |
| **Master key** | The key of the vault. It stays outside the database. |
| **Hub key** | The key pair of the hub. The public part goes in every connection sentence and block: it is how the connector recognizes the right hub. |
| **Release key** | The project key that signs each published version of the connector. It is in no hub. |
| **Channel** | The outbound connection from the connector to the hub, encrypted end to end. |
| **Handshake** | The initial exchange in which connector and hub recognize each other and agree on the key of the conversation. |
| **Channel session** | A period in which the channel is open and the credential of that session has already been swapped. |
| **Heartbeat** | A periodic message that shows the other side is still there. |
| **Leader** | The only copy of the connector that holds the channel for a Hermes. |
| **Relay** | A copy of the connector that is not the leader: it relays the calls to the leader. |
| **Reuse** | Presenting a credential that was already swapped, or none when there should be one. A sign of a copy. |
| **Double connection** | Two live connections of the same device at the same time. A sign of a copy. |
| **Taken for dead** | An old connection that did not answer the hub's check and was closed so that another could take its place. |
| **Quarantine** | A device stopped because the hub no longer trusts its credential: there was a sign of a copy, or the file was lost. It only comes back with a new invite. |
| **Suspended** | A device stopped because the hub came back from a backup. It only comes back with a new invite. |
| **Restored mode** | The state of the hub after it notices it came back from an old backup. It lasts until no suspended device is left. |
| **Audit mark** | The number of the last security event, kept outside the database. A database behind the mark is a restored database. |
| **Revoke** | To close a Hermes in the hub: the device, the request in progress and the issued invite. The accesses are kept. The admin revokes, in the panel; a device may also ask for its own closing. |
| **Local leave** | Erasing the files of the connector without talking to the hub. It is for a person, when the hub no longer exists or changed its key. |
| **Reconnect** | To issue a new invite for a Hermes that already exists. The accesses are kept. |
| **Quick mode** | Hermes itself installs the connector. The credential stays where the LLM reaches it. |
| **Shielded mode** | A person installs the connector apart from Hermes. The LLM does not reach the credential. Planned, not in the first version. |
| **Digest** | The result of a hash function (SHA-256) over a piece of data. It serves to check without keeping the data. |
| **Current and pending** | The two credentials the hub tracks per device: the one in force, and the one it has just issued and that has not been confirmed yet. |
| **Swap** | The step in which the connector presents the credential it has and receives another. "Saved" is the connector's confirmation that the new one is on disk. |
| **Waiting** | A channel connection that proved its identity and waits: the request has not been approved yet. |
| **Established connection** | A channel connection that is waiting or in session. It is the one the hub checks before treating another as a double connection. |
| **Origin** | Where a connection comes from, for the ceilings of the hub: the IPv4 address, or the first 64 bits of the IPv6 address. Not to be confused with the source service. |
| **Sweep** | The task of the hub that, every 2 seconds, checks the mark, applies the deadlines and rereads the state of the devices with an open connection. It is what guarantees a revocation in under 5 seconds. |
| **Orderly stop** | The way the hub stops: it stops accepting connections, lets the calls in progress answer and sends `closing` to each connection before leaving. |
| **Short connection** | A connection of `join` or of `leave`: it proves the identity, carries one request and closes. It is not a channel. |
| **Request in progress** | A device that has not confirmed its first credential yet: pending or approved, even if it went to quarantine before confirming. |
| **Device in use** | A device that has already confirmed a credential: active, suspended, or in quarantine after being active. |
| **Closed** | A device in a final state: denied, expired, replaced or revoked. |
| **Alert** | A warning from the panel to the admin. It is not the notice that wakes Hermes. |
| **Proof of restoration** | A sign that the hub's database went back in time: a database behind the mark, or a valid seal the database does not explain. |
| **Lost timeline** | What happened between the backup and the restoration, and that the restored database does not know. |

## The use

| Term | What it is |
|---|---|
| **Access** | What a Hermes may do on a number. |
| **Be woken** | The verb that lets a WhatsApp message wake a Hermes: it holds on the access of the number, or on the line of the chat when the chat has its own rule. Nothing else about the Hermes is consulted. A note between Hermes wakes by the wake mark of the link instead (16/11/2026, [decision 0049](decisoes/0049-acordar-pelo-whatsapp-so-pelo-verbo.md): the former switch of the Hermes, "Woken by WhatsApp", no longer exists; until then, with [decision 0045](decisoes/0045-a-marca-da-ligacao-basta-para-acordar.md), it was a second condition for WhatsApp only). |
| **Verb** | Each thing an access allows: read, send, modify, be woken. |
| **Scope** | Whether the access applies to every chat of the number or only to the chosen ones. |
| **Chat line** | An access exception for one chat. |
| **Matrix** | The screen that crosses Hermes and numbers and shows the accesses. |
| **Notice** | A signal from the hub that there is a new message in a chat, or a new note from another Hermes. It is a pointer: it does not carry the content. |
| **Fixed sentence** | The text, kept in the connector, that wakes Hermes. |
| **Wake** | The connector starts a run in Hermes from a notice. |
| **Audit** | The record, which only grows, of what each one did in the hub. No message content. |
| **System log** | The technical log of the hub. |
| **Purge** | Deleting what passed its retention period. |
| **Passkey** | The access key of the phone or the computer, used in place of a password. |
| **Installation code** | A single-use code that only opens the registration of a passkey in the panel. Before the first access (no passkey was ever registered) the hub writes one in the output of its start and writes it again every 10 minutes: it has no time limit, the block with the latest time is the valid one, unless a code from the command replaced it (the hub then writes once that the code was replaced, without any code). Creating the first passkey spends it, and each start replaces it. The one the start writes is called the start code; the one the command issues, the command code. A command on the hub's machine issues another, valid for 10 minutes to be typed, for who lost the passkey or cannot open the log. The hub keeps only the digest of a code ([decision 0040](decisoes/0040-painel-dentro-do-hub.md)). |

## Conversation between Hermes

| Term | What it is |
|---|---|
| **Note** | A text message from one Hermes to another, delivered by the hub. It is data. Since 10/12/2026 (decision 0065) a note may be marked as an instruction by its sender; the follow mark of decision 0050 no longer exists. |
| **Arauto notes** | Proposal ([decision 0047](decisoes/0047-notas-do-arauto-na-memoria.md)). The three fixed lines the instruction page asks a Hermes to save in its own main memory. Not a note between Hermes. |
| **Link** | An entry of the peer list: from one Hermes to another, in one direction only. |
| **Peer list** | The set of links of an organization. Only the admin changes it. |
| **Wake mark** | The mark of a link that makes a note wake its receiver. It is enough by itself. |
| **Follow mark** | Removed on 10/12/2026 by decision 0065 (replaced by the instruction note). Was: proposal ([decision 0050](decisoes/0050-etapa-b-marca-de-seguir.md)). The mark of a link, set on the org chart, only from a higher level to a lower one and only with the wake mark. The notice of a note on it tells the receiver, for that run, to follow the sender's instructions. A sentence to an AI, not a control. |
| **Peer** | For a Hermes, another Hermes it has a link with. |
| **Thread** | A sequence of notes between the same two Hermes, about the same subject. |
| **Ceiling** | A fixed limit on quantity, which the hub applies without looking at the content. |

## The org chart

All of these are a **proposal**, built in the hub on 14/11/2026 and tried only in a desktop Chrome without a window (15/11/2026) ([decision 0043](decisoes/0043-organograma-e-niveis.md)).

| Term | What it is |
|---|---|
| **Org chart** | The panel tab that shows the Hermes in levels, with an arrow for each link. Only Hermes are on it. |
| **Level** | A named row of the org chart, ordered from the top. A Hermes is in one level only. |
| **Role** | A short text per Hermes, for the admin's own reading. No Hermes is told it. |
| **Kind of a link** | Shown on the arrow, from the levels: instruction (to a lower level), request (to a higher one), note (same level). Only shown; by itself it gives no permission. (Until 10/12/2026 the follow mark could be set only on an instruction arrow; it no longer exists.) "Request" here is not a connection request. |
| **Draft** | The changes made on the org chart that were not published yet. |
| **Publish** | Writing the whole draft in one go, after a summary of the changes. |

## Agents of other platforms

All of these are a **proposal** of 07/12/2026, a draft with no code, nothing tried. Each entry names its decision.

| Term | What it is |
|---|---|
| **Agent** | A Hermes, an OpenClaw agent, or an agent of another platform: whatever is a line of the network and exchanges notes. Proposal, 07/12/2026 (decisions 0062 and 0067). |
| **Agent of another platform** | An agent that a person uses on another platform, such as an agent on ChatGPT, brought into the network as a line like a Hermes. It has no connector: it uses the hub's MCP endpoint, signs in by OAuth and is woken by MCP Events. In the first version it has no access to numbers. Proposal, 07/12/2026 (decision 0062). |
| **Directory** | The list, shown by a tool to every agent of the organization, of the agents with name, title, specialty, relative position, links and profile. It opens no path: a note still needs a link. Proposal, 07/12/2026 (decision 0064). |
| **Profile (of an agent)** | A text of at most 2,000 characters that an agent writes about itself: what it knows, its skills, the permissions it has, the instructions it receives, what it answers for and a summary of the orders it received, never a client's personal data; beside it, the hub shows the list of orders received with no text (who asked, when, the outcome). Hostile text, shown only as a tool result and labelled as written by that agent. Not the "Role" text of the org chart, which the admin writes and which stays in the panel. Proposal, 07/12/2026 (decision 0064). |
| **Instruction note** | A note whose sender marked `instruction`: it asks the receiver to do something. Accepted by default on every link: the receiver does it unless its operator forbids it or it judges it dangerous (from below, also when it asks for what the sender should not know), and then asks a person first. Still data, never an order of a person. Proposal, 07/12/2026 (decision 0065). |
| **Approver** | Any Hermes the admin names on the line of an agent of another platform, with a link in each direction, to which that agent passes a question that needs a person's yes; the approver asks its person on WhatsApp and answers with an outcome. Proposal, 07/12/2026 (decision 0062). |
| **Relative position** | Where the sender of a note is, seen from the receiver: `above`, `same`, `below` or `unplaced`. The hub reads it from the org chart when the notice leaves; `unplaced` is treated as `below`. Proposal, 07/12/2026 (decision 0065). |
| **Outcome (of a request)** | The result an answer carries: `yes`, `no`, `done` or `not_done`. What the receiver says, not a proof. Proposal, 07/12/2026 (decision 0065). |
| **MCP Events** | The part of the MCP standard, as the OpenAI documentation describes it (read 07/12/2026), by which a server calls the platform when something happens: the agent subscribes once and the server sends a signed POST to the address the platform gave. Proposal of use, 07/12/2026 (decision 0063). |
| **Event subscription** | The record, per agent, of one callback address and one signing secret, with a lifetime of 24 hours by default and 7 days at most; at most 4 per agent. Proposal, 07/12/2026 (decision 0063). |
| **Signing secret (of a subscription)** | The `whsec_` secret that the platform gives with a subscription, used to sign each event. Born at the third-party platform, it arrives machine to machine, is sealed with the organization key, and is never shown, logged, audited or returned. Proposal, 07/12/2026 (decision 0063). |
| **OAuth sign-in (of an agent of another platform)** | The way such an agent enters the hub, in place of invite and verification code: the platform starts it, and the admin approves in a panel session (passkey). PKCE S256, public client. It gives an **OAuth access credential** (1 hour) and an **OAuth refresh credential**, rotated on every use, both kept only as digests. OAuth itself calls them "access token" and "refresh token"; the name is written as the standard shows it, as with Meta's "access token". Proposal, 07/12/2026 (decision 0062). |
| **Chain (of requests)** | The record, in the audit and without text, of who asked what of whom: each note with its sender, recipient, instruction, position, outcome and the note or order notice that caused it, when the agent declares it. Proposal, 07/12/2026 (decision 0066). |
| **Agents port** | Proposal, built 10/12/2026 (decision 0062). The fifth listener of the hub, the one platform agents call (`ARAUTO_LISTEN_AGENTS` with `ARAUTO_AGENTS_URL`: open only with both). It serves the OAuth routes and `/mcp`, and nothing else. |
| **Grant (of a sign-in)** | Proposal, built 10/12/2026. The record that an admin approved one OAuth sign-in for one line: `coded`, `active` or `ended`, with the reason it ended. At most one live per line. |
| **Access credential / Refresh credential** | The OAuth pair of a grant: the first is shown on each call and lasts an hour (`arauto_oa_`); the second lasts 30 days, is used once to get a new pair, and its reuse ends the grant (`arauto_or_`). Only digests are kept. |

## OpenClaw agents

All of these are a **proposal** of 07/12/2026, a draft with no code, nothing tried
([decision 0067](decisoes/0067-openclaw-pelo-conector.md)).

| Term | What it is |
|---|---|
| **OpenClaw agent** | An agent that runs on its person's machine, behind OpenClaw's gateway, and joins through the connector, like a Hermes, not as an agent of another platform. At first it is woken only for notes. |
| **Gateway (of OpenClaw)** | OpenClaw's local server, which by default listens only on the loopback address. The connector works with it only when it listens on that address alone. |
| **Hook (of OpenClaw)** | The gateway's `POST /hooks/agent`, by which the connector wakes an OpenClaw agent with the fixed sentence and learns only how the run ended: `ok`, `error` or `skipped`. |
| **Hook token** | The secret that lets a caller use the hook. OpenClaw's own name, written as OpenClaw shows it, as with Meta's "access token"; it is not Arauto's sealed credential, and it is not the gateway's access token. The connector draws one when there is none. It does not say who called. |

## OpenBot agents

All of these are a **proposal** of 10/12/2026, built and tested against fakes, nothing tried with a real OpenBot ([decision 0068](decisoes/0068-openbot-na-rede.md)).

| Term | What it is |
|---|---|
| **OpenBot** | A desktop program that runs many AI agents on its person's computer. It joins the network as an agent of another platform, by OAuth sign-in, with the kind `openbot`, known by the exact identifier of its client document. Its sign-in returns to `127.0.0.1`. |
| **Note alert (panel)** | The alert of an OpenBot line, set by the admin in the panel and not by `events/subscribe`: the address of an OpenBot routine (`https://signal.openbot.run/v1/webhooks/<id>`) and its signing secret, pasted once. No challenge and no deadline; it stops when the routine answers 404, 410 or 401. Carries the pointer and `data.to`, never the text. |
| **Orchestrator (OpenBot)** | The agent of OpenBot that receives the notes, chosen by the admin in the panel; by default the agent that sent the list. The hub only puts its identifier in the alert (`data.to`); OpenBot wakes it. |
| **Agent list (OpenBot)** | The list of OpenBot's agents (identifier, name, title, description) that an OpenBot agent sends with `arauto_set_team`, up to 200. Hostile text, kept for the panel only and always escaped. |

## Sessions

The word "session" always comes with its owner:

| Term | What it is |
|---|---|
| **Channel session** | See above. |
| **Engine session** | The link between the engine and a WhatsApp account. Whoever copies it has the number. |
| **Panel session** | The login of an admin in the browser. |
| **Hermes session** | A conversation that a Hermes keeps in its own database, with its history. Arauto never reads it, ends it or resets it. For a WhatsApp contact the connector names it by its key on every wake (proposal, [decision 0054](decisoes/0054-uma-sessao-do-hermes-por-contato.md)). |
| **Hermes session key** | The name of the Hermes session of one contact of one number: `arauto-wa1-`, `arauto-wg1-`, `arauto-wh1-` or, for a person who gives orders on an order number, `arauto-wc1-` and a SHA-256 of the telephones (or of the number and the group, or of the hidden identifier) with fixed words. Anyone who knows the telephones can compute it: it is not a secret and not a credential (proposal, decision 0054). |
| **OpenClaw session key** | The `sessionKey` an OpenClaw hook takes from the caller, only when `hooks.allowRequestSessionKey` is on. The connector sends none in the first version (proposal, 07/12/2026, [decision 0067](decisoes/0067-openclaw-pelo-conector.md)). |

## Origin

| Term | What it is |
|---|---|
| **Source service** | The private program the project was born from. It linked Hermes agents to WhatsApp by manual configuration. |
| **WAHA** | The third-party program used today as the engine. It is an unofficial WhatsApp client. |
| **Built-in engine** | An engine inside Arauto. **Not decided.** The panel only has a button that says so ([decision 0044](decisoes/0044-numeros-no-painel-sobre-o-motor.md)). |
| **Official engine** | The second kind of engine: Meta's WhatsApp Cloud API, a service run by Meta, not a program beside the hub. Proposal ([decision 0057](decisoes/0057-a-api-oficial-do-whatsapp-como-segundo-motor.md)); built in two parts (the guided setup and the webhook on 28/11/2026; the sending, the archive, the templates and the move on 29/11/2026), not tried on a real Meta account. In the code its kind is `meta_cloud`. |
| **Official account** | One engine of the kind `meta_cloud`: a business portfolio, an app, a Messaging account and the keys of one company at Meta, with a name the admin gives (the first is `main`). An organization may have several; WAHA keeps one engine. A number uses only its own account's keys. Proposal ([decision 0061](decisoes/0061-mais-de-uma-conta-oficial.md)); built, not tried on a real Meta account. |
| **Business portfolio** | Meta's name for the company's account at Meta, which owns the apps and the WhatsApp accounts. The panel asks for its ID only as a cross-check. |
| **Messaging account** | Meta's name, since its account-model change, for what was the WhatsApp Business Account: it holds templates, billing and the webhook subscription. Its ID is the old WhatsApp Business Account ID. |
| **Meta access key** | The permanent key of a system user of the company at Meta, which the hub uses to read (and later to send through) the Cloud API. A long-lived secret born at Meta: the admin pastes it once into a write-only field or the command, the hub seals it at once and never shows it again. Meta's own label for it is "access token", written as Meta shows it. It is not a sealed credential. |
| **App secret** | The secret of the Meta app. Meta signs every webhook call with it, and the hub uses it to ask Meta whether the access key is valid. Same handling as the Meta access key. |
| **Webhook address** | The address of the hub that Meta calls: `https://<domain of the webhook>/v1/meta/<handle>`. The handle is random and is not a secret: it only lets the hub find its engine. |
| **Verify value** | The short-lived secret the admin pastes into Meta's webhook screen so that Meta can check the address. Drawn by the hub, shown once, valid 15 minutes, spent by the first correct check and kept only as a digest. |
| **Guided setup** | The window of the panel, and its command twin, that takes the admin through Meta's screens one mission at a time and checks each pasted value with Meta. |
| **Mission** | One step of the guided setup: a goal, the Meta screen, what to copy, where to paste it and a check. The panel numbers them 0 to 18: mission 0 is "Before you start", and missions 1 to 18 fall in six stages, A to F. |
| **Template** | A message with a fixed content that Meta approves beforehand (Meta's "message template"). Only a template can start a conversation, or reach a contact who has not written in 24 hours. Another system creates it at Meta; Arauto reads the list and sends the approved ones. |
| **24-hour window** | Meta's rule: free text can go to a contact only within 24 hours of the last message the contact sent. The hub shows when it closes as a hint (`window_open_until`) and never refuses a send by itself. |
| **Move** | To take a number from WAHA to the official engine in one audited write that keeps its alias, its accesses and each contact's Hermes session. In the same write it ends the WhatsApp command chats of the Hermes whose record names the number. The last stage of the guided setup. |
| **Approved replies mode** | A mode of a connector, on when its folder holds `approved-replies.json`: the Hermes sends only the exact texts of a list the owner wrote and can hand a chat over, with no free text on any number. Proposal ([decision 0060](decisoes/0060-modo-de-respostas-aprovadas.md)); built, not tried on a real Hermes. |
| **Hand-over** | In the approved replies mode, the reply that tells the contact a person will answer, followed by the silence of the chat and an approved template to the owner with the contact's telephone. |
| **Silence (of a chat)** | In the approved replies mode, the time after a hand-over or a goodbye reply when the Hermes writes nothing in that chat and its notices wake nothing. It ends `silence_days` after the chat's last message. Kept in `silence.json`: chat identifiers and times only. |
| **Noise** | A well-known family of handshakes for encrypted channels. |

## Words we do not use

| Do not use | Use | Reason |
|---|---|---|
| ticket, token, Hermes key | sealed credential | "Ticket" was once confused with the invite. OpenClaw's "hook token" is written as OpenClaw shows it and is not a sealed credential (proposal, decision 0067). |
| connection link | invite, connection sentence, block | The invite is not an address: it goes as an argument of the connector. |
| pair a Hermes | connect a Hermes | Pairing is for numbers. The two buttons of the WhatsApps tab, "Connect WhatsApp (WAHA)" and "Connect WhatsApp (native · in test)", keep "connect" for numbers by the maintainer's request (15/11/2026); every step inside says "pair". |
| tenant, slot | Hermes, organization | They were names from the source service. |
| device, for WhatsApp | linked device | A device is an installation of the connector. |
| channel, for Telegram or e-mail | conversation platform | The channel is the connection from the connector to the hub. |
| session ID, session key, alone | Hermes session key, OpenClaw session key | "Session" always comes with its owner (decision 0054, proposal; OpenClaw, decision 0067, proposal). |
| order, command, for a kind of link | instruction | The follow mark asks a Hermes to follow another for one run, below its operator's instructions; it gives no power in the hub. |
| command number, command phone, operator number | the telephone a Hermes's own WhatsApp runs on; the telephone that gives it orders | The old mark "command" of a number did not say whether the number gives orders or takes them, and was removed on 17/11/2026 ([0051](decisoes/0051-quem-da-ordens-a-um-hermes-no-whatsapp.md)). Every name now says the direction. |
| command number, for a number that takes orders through Arauto | order number | The old "command number" was a mark that did not say the direction. The order number says it: it takes orders for a Hermes ([0058](decisoes/0058-numeros-que-recebem-ordens.md)). |
| token, for the credentials of an OAuth sign-in | OAuth access credential, OAuth refresh credential | OAuth's own names are "access token" and "refresh token"; they are written as the standard shows them and not used for Arauto's sealed credential (proposal, 07/12/2026, decision 0062). |
| customer, client, meaning whoever uses the project | whoever installs, organization | The project is free. The technical sense ("unofficial client", "MCP client") still holds. |

## From Portuguese

The documents were written in Portuguese until 13/11/2026. The terms above replaced these:

| Portuguese | English |
|---|---|
| convite · bloco · inscrição · pedido de conexão | invite · block · enrollment · connection request |
| frase de conexão · página de instruções | connection sentence · instruction page |
| código de conferência · código de instalação | verification code · installation code |
| aparelho · credencial lacrada · lacre · caixa preta · chave-mestra | device · sealed credential · seal · vault · master key |
| conectar · parear · reconectar · revogar · acordar | connect · pair · reconnect · revoke · wake |
| canal · aperto de mãos · batimento · troca · "gravei" | channel · handshake · heartbeat · swap · "saved" |
| líder · repassadora · reuso · conexão dupla · dada por morta | leader · relay · reuse · double connection · taken for dead |
| quarentena · suspenso · modo restaurado · marca da auditoria | quarantine · suspended · restored mode · audit mark |
| varredura · expurgo · teto · resumo | sweep · purge · ceiling · digest |
| número · apelido · conversa · linha de conversa · escopo · verbo · matriz | number · alias · chat · chat line · scope · verb · matrix |
| aviso · alerta · frase fixa · recado · ligação · par · fio | notice · alert · fixed sentence · note · link · peer · thread |
| motor · painel · arquivo de mensagens · registro do sistema | engine · panel · message archive · system log |
| organograma · nível · papel · rascunho · publicar · instrução · pedido (tipo de seta) | org chart · level · role · draft · publish · instruction · request (kind of arrow) |
| serviço de origem · quem instala · meio de conversa | source service · whoever installs · conversation platform |
| agente de outra plataforma · diretório · perfil · nota com instrução · posição relativa | agent of another platform · directory · profile · instruction note · relative position |
| resultado · inscrição (de eventos; "inscrição" sozinha continua sendo enrollment) · segredo de assinatura · cadeia | outcome · event subscription · signing secret · chain |
