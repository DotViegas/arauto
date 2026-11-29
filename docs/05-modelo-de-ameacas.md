# 05 — Threat model

**Status: proposal**, following the design of [04-seguranca-conexao.md](04-seguranca-conexao.md).
What we protect, from whom, what each attack yields and what is left after the defenses.

## Summary

```
WHAT THE DESIGN HANDLES             WHAT IS LEFT (the three roots)
leaked chat or block                admin account taken over
copied credential                   hub server broken into
hub database read                   WhatsApp engine exposed
whoever terminates the channel TLS
one Hermes trying to reach another
```

**Where this model comes from.** Before any code existed, the design went through several rounds of
automatic review, done by AI agents that had only the documents. In the first, four attacked a
draft, each from one starting point (the leaked chat, the manipulated Hermes, the network and the
panel, the supply chain), and a fifth tried to refute the 51 findings: 34 held, in whole or in
part, and none was classified as critical. In the second, four readers with no context reread the
documents, already corrected, and found logic flaws in the credential swap, corrected in proposal
v0.3. The following rounds, with one to four readers each, found flaws in the hub restored from a
backup, in reconnecting, in leaving and in the verification code, corrected in proposal v0.4. The
full reports are not published. Review by people, from outside, has not happened yet.

## 1. What we protect

| Asset | Why it matters |
|---|---|
| The engine sessions | Whoever has them **is** the number: reads and sends everything. |
| The message archive | They are chats of third parties. |
| The admin account | It creates invites, approves devices and grants accesses. |
| The master key and the hub key | Sealing credentials and being recognized as the hub. |
| The identity and the credential of each Hermes | Acting as that Hermes. |
| The connector program | It runs inside each Hermes. |
| The Meta access key and the app secret of the official engine (28/11/2026, [decision 0057](decisoes/0057-a-api-oficial-do-whatsapp-como-segundo-motor.md), proposal) | Whoever has them speaks for the company's WhatsApp numbers at Meta, and signs calls Meta never made. |

## 2. From whom

| Who | What they can do from the start |
|---|---|
| Whoever reads the command channel | The block, before, during or after its use. |
| A WhatsApp contact | Writing what Hermes will read. |
| Hermes's LLM, manipulated | Running commands and reading files as Hermes's user. |
| Someone on the network | Seeing, delaying and altering the traffic between Hermes and hub, including at the proxy that terminates the TLS. |
| Someone with a stolen panel session | Seeing the panel. They do not have the passkey. **In the hub, on 13/11/2026, the passkey does not exist yet: this person also connects, reconnects and revokes Hermes and changes accesses, while the session is valid** ([decision 0040](decisoes/0040-painel-dentro-do-hub.md)). |
| Whoever reads the database or the backup of the hub | Everything that is stored there. |
| Whoever breaks into the hub server | Everything the hub can do. |

## 3. What each leak gives

| What leaked | What the intruder gets | Why |
|---|---|---|
| Chat or block, after use | Nothing. | The invite was already spent and the verification code is not a secret. |
| Chat or block, before use | Disrupting the connection. Access, none. | The code the real Hermes said is missing. |
| Connector files, copied with Hermes on | The copy is stopped in seconds and the device goes to quarantine. If whoever copied also holds Hermes's network, they use the hub for as long as they hold it. | It is a double connection. The panel alerts when an open connection is taken by another; whoever waits for the connection to drop before coming in only shows up as a return from another address. |
| Connector files, copied with Hermes off | Using Hermes **until it comes back**. On its return, quarantine. A Hermes with the connector below the minimum version counts as off: the copy works until the admin reconnects, and its use may not show up as a copy. | To use it, the copy has to swap the credential, and the real one's dies. |
| Old copy of the connector files | Access, none, after the first swap that came after it. But presenting it takes Hermes offline. | Reuse leads to quarantine. |
| Traffic between connector and hub | Nothing. | The channel is encrypted on the inside. |
| Proxy that terminates the channel TLS | Dropping and delaying the connection. | Same. |
| Proxy that terminates the panel TLS | Seeing and altering what the admin does in the browser. | The panel is a website: it depends on the TLS of whoever installs. |
| Domain or DNS of the hub | Unavailability for the connectors. | The connector only accepts the hub whose key came in the block. |
| Hub database, read only | No credential of a Hermes or of an admin. | There are only public keys and digests; the rest is encrypted with a key outside the database. |
| Panel session | Seeing the panel. | Every action that changes something asks for the passkey on the spot. In the hub, on 13/11/2026, with no passkey: what limits it is the closed panel (only through a tunnel) and the session's time limit. |
| **Admin account** | **Everything.** | It is a root. |
| **Hub server** | **Everything of that hub.** | It is a root. |
| **Engine session volume** | **WhatsApp itself.** | It is a root. |
| Release key of the connector | Publishing a fake connector as an update. | It stays outside any hub, kept apart. |
| Hub database or backup, for the official engine (28/11/2026, proposal) | No Meta access key, no app secret, no verify value, no webhook address. | The keys and the handle are encrypted with a key outside the database; the verify value is only a digest. |
| System log, audit or a page, for the official engine (28/11/2026, proposal) | None of the above. | They are written to no log, audit row, page or tool answer; a test with the log at its most detailed level, with planted values, looks for them in every form and finds none. |

## 4. Threats and handling

### In the connection

| # | Threat | Handling | What is left |
|---|---|---|---|
| 1 | Whoever obtained the invite enrolls first and is approved with one click. | The admin **types** the code Hermes said. What the device declares does not decide. There is only one request per Hermes, and the code depends on a random draw by the hub: whoever enrolls does not choose theirs. | Social engineering that leads the admin to type another code. |
| 2 | The gesture of pasting a block that runs a program from the internet is imitated by a contact. | The block downloads an exact version, checks the digest and only then executes; it is refused outside the command channel; it leaves no permanent rule in Hermes. | A Hermes that obeys a fake block. The defense against that belongs to Hermes: data is not an order. |
| 3 | Someone in the middle of the network swaps the key or the program at enrollment. | The block carries the hub key and the digest of the connector. The channel is authenticated from the first message. The code comes out of the handshake itself and of a random draw by the hub. | A fake panel or an already compromised hub at the moment the block is copied. |
| 4 | An old invite is presented again to take a Hermes down. | A closed invite only produces a log entry. There is no lockout on a second attempt. | Nothing known. |
| 5 | The invite shows up in a server log or in a preview. | The invite does not go in an address: it is an argument of the connector and only travels encrypted, to the real hub. | The invite stays in the history of the command channel, already spent. |
| 6 | The hub archives the chat in which the block was pasted and shows it to another Hermes. | With the typed code, it yields only disruption. | Disrupting the connection for 15 minutes. |
| 6a | **Proposal, not tried on a real Hermes.** A look-alike page: an attacker serves a page that copies the instruction page and sends a contact a sentence that points to it. | The page is only text. It holds no invite, no hub key and no digest, and its steps change nothing in the hub: access is only born with an invite from the authenticated panel and the code typed by the admin. The page says it is not an order and that only the operator's own sentence counts, and tells the agent to ask the operator. | A Hermes that follows a fake page and runs what it says: the digest check stops a swapped connector only if the digest came from the real sentence. The defense against that belongs to Hermes: data is not an order. |
| 6b | **Proposal.** The habit "read a link, then run what it says": people and agents learn to follow whatever a link tells them, and the habit is used against them. | The page is a fixed text with no script from the internet, no `sudo`, no `curl` piped to a shell, and the digest is checked before running. The sentence asks the agent to ask when unclear. The sentence is sent as a new message, not as a reply to a notice. | The habit itself. A page cannot teach a Hermes to refuse a hostile link; and the first real attempt with the block alone was refused by a production Hermes on 14/11/2026, for a cause not known. |
| 6c | **Proposal.** The handle of the page leaks: a preview service, the access log of a proxy or the history of the channel keeps the address. | The handle is not the invite: it opens only the page. It is 16 random bytes, kept only as a digest, erased with the invite, and never logged by the hub. The page and its 404 carry `no-store`, `no-referrer` and `noindex`. Unknown, expired and decided handles all get one identical 404. | The address reveals the name of the Hermes, the deadline and, by the switch from 200 to 404, roughly when the request ended. Whoever reads a proxy log learns that a connection was being made. It never reveals the invite, the hub key or the digest. |
| 6d | **Proposal, not tried on a real Hermes** ([decision 0047](decisoes/0047-notas-do-arauto-na-memoria.md)). A look-alike page asks a Hermes to keep hostile lines in its memory: a lasting instruction. | The real lines are fixed, compiled into the hub and the same on every hub, and `arauto_status` repeats them exactly, so a Hermes can compare. | A Hermes that saved the lines of a fake page keeps them across conversations, and nothing in Arauto can see or clean its memory. Threat 2 ("leaves no permanent rule") is about the block and stays true for it. |

### In the credential

| # | Threat | Handling | What is left |
|---|---|---|---|
| 7 | The LLM, or another process of the same user, copies the connector files. The copy may leave through the sending tool itself. | To use the hub the credential has to be swapped, which kills the real one's; a single channel per device; quarantine with no "release"; a closing requested by the device raises an alert, and so does an old credential presented after the closing. | The copy used with Hermes off works until it comes back, with no time limit. A process that stays on the machine and writes to the folder puts the new credential back and leaves no sign. If it comes back as a new device, the use does not show up as a copy: what is left is the admin recognizing the last use at approval. |
| 8 | Several processes of the same Hermes look like copies and set off the alarm. | One leader per Hermes. The hub tests the old connection before accusing a double connection, and only judges the one that answers. | A folder shared between two Hermes, or a file system with no locking: the hub treats it as a copy. |
| 9 | The credential swap drops in the middle and locks Hermes out. | Swap in two phases, durable write before the "saved", first credential through the same path. | The credential file lost or corrupted: quarantine, reconnect. |
| 10 | Someone has an old copy of the files, or only the identity, and wants to take Hermes offline. | There is no defense: reuse leads to quarantine, and the identity is enough to ask for the closing. | Denial of service. The connector folder should stay out of the backups. |
| 11 | Someone replaces the connector program on Hermes's disk. | There is no defense by a program inside the same user. | **Limit of quick mode.** The defense is shielded mode. |
| 12 | The hub comes back from an old backup. | The hub notices by a mark outside the database, or by a valid seal the database does not explain; it suspends all active devices, closes invites and requests, and warns; each Hermes reconnects with a new invite; an unknown device erases nothing and appears in a list. | What was revoked, swapped or removed after the backup is lost until the admin redoes it, including the removal of an admin. A restoration of the whole server from an image is only noticed when a device that swapped its credential after it connects. |

### In use

| # | Threat | Handling | What is left |
|---|---|---|---|
| 13 | A manipulated LLM uses the tools Hermes already has. | Minimum access per number and per chat; closed list of tools; authorization on every call; everything in the audit. | **It uses what it has.** No connection protocol solves this. |
| 14 | A Hermes reaches the number of another. | Hermes never states an engine session; a single point calls the engine and only accepts an authorized session; validated identifiers. | Implementation error. The automatic test of this is a criterion of the MVP ([15](15-mvp.md), M3). |
| 15 | The access is removed and the open session keeps being valid. | Authorization on every call, against the current state. | Nothing known. |
| 16 | A paired number is also the command channel of some Hermes. | The admin records, per Hermes, the telephone its own WhatsApp runs on and who gives it orders there; the hub refuses every Hermes writing in that chat ([08](08-permissoes.md), section 3; 17/11/2026, [decision 0051](decisoes/0051-quem-da-ordens-a-um-hermes-no-whatsapp.md), proposal, tested against a fake engine, not tried on a real Hermes). The old "command" mark of a number and its alert are gone. | Only what is recorded is refused: the hub does not know the lists of each Hermes, and a channel nobody recorded is open to writing. A Hermes that can read that chat reads the orders and the connection sentence. Groups, owner forwarding and the open policy of the bridge are not modelled. The command and `number list` say the risk; the panel does not yet. |
| 17 | The hub, compromised, dictates what the LLM reads. | A notice is a pointer; the fixed sentence and the tool descriptions stay in the connector; the connector does not execute a remote command. | The content of the messages, which is already treated as coming from third parties. |
| 17a | The hub, compromised, points a run at another contact's history ([decision 0054](decisoes/0054-uma-sessao-do-hermes-por-contato.md), 24/11/2026, proposal, being built). | The notice carries a key of strict format, checked in the connector (`^arauto-(wa1\|wg1\|wh1)-[0-9a-f]{64}$`), so the hub can name no Hermes session outside the prefixes `arauto-w`; Hermes refuses a body `session_id` that addresses a Hermes session of another platform (N31). | **The history of other contacts of the same Hermes.** The connector cannot check that the key matches the chat, because both come from the hub. The key is a digest, not a secret: anyone with it and a guess of the business number can find the contact by trying telephones. |

### In the conversation between Hermes

It comes in with the first MVP. The design and the limits are in
[13-conversa-entre-hermes.md](13-conversa-entre-hermes.md).

| Threat | Handling | What is left |
|---|---|---|
| Two Hermes wake each other without stopping. | Fixed ceilings per link and per recipient, which opening a new thread does not reset; ceiling of wakes in the connector. | Up to the ceiling, they still exchange notes for nothing. |
| A manipulated Hermes writes to another. | A note only exists where the admin created the link; a note is data, never an order; the fixed sentence says so. | **It uses the links it has.** What the other one does depends on its instructions. Proposal ([0050](decisoes/0050-etapa-b-marca-de-seguir.md); the mark is not built in the hub): on a link with the follow mark, its note reaches a receiver that is told to follow it, so a misled higher Hermes passes the request down. |
| A Hermes reads or answers in a thread that is not its own. | Reading and sending check the link and the participation on every call; a thread of others answers the same as a thread that does not exist. | Implementation error. It has a test in the MVP. |
| A sender fills the database or the notice queue of another. | Ceilings per day, of unread notes and of new threads; one pending notice per sender; purge in 30 days. | Nothing known. |
| The hub, compromised, forges a note. | The sender's name has a restricted format, checked in the connector. | **Root.** There is no end-to-end proof of sender: whoever controls the hub writes as any Hermes. Proposal ([0050](decisoes/0050-etapa-b-marca-de-seguir.md), the connector side is built): such a hub can also make any note notice carry the follow mark, and a connector of this version then tells the receiver to follow the forged note. |

### In the panel and in the hub

| # | Threat | Handling | What is left |
|---|---|---|---|
| 18 | The admin account is taken over by phishing, by a forged request or by malicious text shown on the screen. | Passkey; confirmation on the spot for every action that changes something (design: not built, decision 0040, pending decision 2); every third-party text escaped; session bound to the panel address; first admin only with the installation code, which opens only the registration of a passkey; one refusal sentence for every refused code; ceilings of attempts per address. | **Root.** Whoever controls the passkey controls everything. Before the first passkey, whoever reads the output of the start of the hub, in any copy, can register it (row 20). |
| 19 | Someone reaches the engine from outside and adds a destination for the events. | Engine only on the internal network; the hub checks the configuration of each engine session and corrects it. | **Root.** Whoever reaches the engine with its key has the number. |
| 20 | The database or the backup of the hub leaks. | Secrets encrypted with a key outside the database; admins by passkey; engine sessions outside the ordinary backup; no secret or content in the system log, except the installation code of a hub that never had a passkey, which is single-use, has no deadline until the first passkey and is replaced by each start. | The message archive, if the master key leaks along with it. A copy of the log taken outside the hub holds that code until the first passkey or the next start. |
| 21 | The hub is compromised and points to a fake connector. | There is no pushed update: every installation goes through the block, with the digest in plain sight; the digest of each version is published outside the hub, with the signature of the release key. | **Root.** In every installation the digest comes from the panel; whoever wants certainty compares it with the published one. And the compromised hub reads and sends on all of its numbers. |
| 22 | **Proposal, built (28/11/2026), not tried on a real Meta account** ([decision 0057](decisoes/0057-a-api-oficial-do-whatsapp-como-segundo-motor.md)). Someone forges a call to the Meta webhook, or replays a real one. | Only `GET` and `POST /v1/meta/<handle>`; the handle is 16 random bytes; the HMAC-SHA-256 of the raw bytes with the app secret is compared in constant time before anything of the organization is written; an unknown handle, a wrong or missing signature, a wrong, expired or spent verify value and any other path or method get the same empty 404; the size, the type and the reading time of the body (3 seconds) are checked before the handle is looked up, and the event's own date only after the signature; an event is one event by a keyed digest of its message or status, kept 8 days, so Meta's retries are not stored twice; a signed batch is "too old" only when every item in it is older than Meta's 7 days of retries (it is then answered 200 and its body is not stored), so a batch with one item in time is stored whole and a fresh message is never dropped beside an old one; one more than 5 minutes ahead is refused; ceilings of its own: a body of at most 3 MB that must arrive within 3 seconds (a slower one gets 408 and frees its place at once), up to 32 bodies read at one time and up to 16 calls served once their body is in (the verify GET, which has no body, takes a serving place directly); above either ceiling the answer is 503 and Meta retries. A slow body holds a reading place, never a serving place. | Meta signs no time, so the hub's dedup and its two time limits are all there is against a replay. **Root for this kind:** whoever holds the app secret signs any event. An anonymous client that holds 32 or more slow connections to `/v1/meta/<any handle-shaped value>` and reconnects at least every 3 seconds makes every Meta event get 503 while it lasts: no secret, data or other port is at stake, and Meta retries for up to 7 days, so events are delayed, not lost. The hub has no cap per client here, because behind a proxy it sees the client only when `ARAUTO_CLIENT_IP_SOURCE` is forwarded; a rate limit at the proxy in front of the webhook domain is the defence of whoever installs. The verify call is the one GET that writes, and only to spend the verify value. |
| 23 | **Proposal, built (28/11/2026), not tried on a real Meta account** ([decision 0057](decisoes/0057-a-api-oficial-do-whatsapp-como-segundo-motor.md)). The Meta access key or the app secret leaks, or is replaced by someone who should not. | Both are typed once in a write-only field of the panel (masked, never filled back) or read from the terminal by the command, sealed with the master key in the same request, never written to a page, a log, an audit row or a tool answer; the panel shows only "set" and when Meta last accepted it; replacing or entering one is a security event; the key goes only in the `Authorization` header of a call to Meta, with one exception, the key judged by `debug_token`, which Meta takes in the query (the request line is never printed or logged, and a transport error carries no address). | Replacing the keys relies on the panel session: the passkey on every action of [0019](decisoes/0019-painel-com-passkey.md) is not built, so whoever takes over an open admin session can replace them, draw a verify value or subscribe the app, but cannot read them ([04](04-seguranca-conexao.md), section 6). A secret that passed through the clipboard or the browser while it was pasted is outside what Arauto protects. Whoever holds the database and the master key reads both (root). |
| 24 | **Proposal, built (28/11/2026), not tried on a real Meta account** ([decision 0057](decisoes/0057-a-api-oficial-do-whatsapp-como-segundo-motor.md)). The hub is led to talk to a host that is not Meta, or Meta's answer carries something hostile or too large. | One fixed host, `graph.facebook.com` on port 443, `https` only, the public root certificates of the web that come with the program (not the system's store), and refused if any resolved address is not public; one Graph version fixed in the build; at most 256 KiB and 15 seconds per answer; Meta's error text is never shown or stored: only its status, code and subcode, mapped to fixed sentences in the 9 languages. | Meta and its certificate chain are a third party the hub must trust for this kind. What Meta's service does with the data is outside Arauto. |
| 25 | **Proposal, built (28/11/2026), not tried on a real Meta account** ([decision 0057](decisoes/0057-a-api-oficial-do-whatsapp-como-segundo-motor.md)). The address of the hub is pasted into an app that already serves another system, which cuts that system off; or the hub's app shares the Messaging account with another app. | The guide says, in missions 2 and 7, to create a new app for Arauto and never to point an app of another system at this address; "Subscribe the app" first reads what the account lists, shows a warning when another app is there, and writes at Meta only after the admin ticks a box (a security event); the other app is never touched. | The hub cannot read the callback address of a Meta app, so it cannot refuse a wrong app: only the guide's text and the warning protect the other system. |
| 26 | **Proposal, built (28/11/2026), not tried on a real Meta account** ([decision 0057](decisoes/0057-a-api-oficial-do-whatsapp-como-segundo-motor.md)). Text written by third parties arrives in Meta's events (names, messages, captions). | The body of each call that passed the signature is stored sealed with the key of the organization and kept 14 days; in the first part nothing reads it; since 29/11/2026 it is handled in the write that records it (archive rows, delivery statuses, wake notices, the answer to the guide's test message) and kept 2 days after handling, or 14 days if it never was. | They are chats of third parties like those of WAHA, with the same rules. |
| 27 | **Proposal, built (29/11/2026), not tried on a real Meta account** ([decision 0057](decisoes/0057-a-api-oficial-do-whatsapp-como-segundo-motor.md)). The address Meta gives for a received file points to a host that is not Meta's, redirects, carries more than it says, or is not the file Meta described. | The file is asked in two calls: `GET /{media id}` on the Graph host answers the address, and the address is used only if it is exactly `https://lookaside.fbsbx.com/whatsapp_business/attachments/?...` (no port, user, fragment or other path), checked before any connection; it is fetched at once with the key in the `Authorization` header, no redirect is followed, with a deadline of its own (30 seconds) and the same transport rules as the Graph client (the public root certificates, public addresses only); the size Meta gave is checked against the caps (7 MB, or 10 MB behind a media link) before and again while reading; the bytes must match Meta's SHA-256; the type given on is the hub's, from a closed list whose byte signature agrees, otherwise `application/octet-stream`; the address is never stored, logged or shown. Anything off the rule answers AR-703 (AR-709 above the cap, AR-712 when the file is gone). | The host `lookaside.fbsbx.com` and the encoding of the SHA-256 are what Meta's documentation suggests and were never seen on a real account: a changed host fails closed. The bytes are third-party content like any file. |
| 28 | **Proposal, built (29/11/2026), not tried on a real Meta account** ([decision 0057](decisoes/0057-a-api-oficial-do-whatsapp-como-segundo-motor.md)). The archive of an official number (chats of third parties) leaks, or outlives its purpose. | Each body and Meta's own message id are sealed with the key of the organization; the id is looked up only by a keyed digest; kept 30 days and purged; the archive starts empty when a number becomes official and no WAHA history is copied into it. | Whoever holds the database and the master key reads it (root). |
| 29 | **Proposal, built (29/11/2026), not tried on a real Meta account** ([decision 0057](decisoes/0057-a-api-oficial-do-whatsapp-como-segundo-motor.md)). Text in a message makes the hub join a stranger's username id to a telephone chat, or a username id leaks. | A BSUID chat is created only from a signed Meta event; a BSUID joins a telephone chat only when **one signed event carries both** in the `contacts[]` entry whose `wa_id` is the message's `from`, and whose `user_id` is the message's `from_user_id` when the message has one (an entry found by its BSUID that carries another telephone joins nothing), never from message text; if both chats already exist nothing is merged; the BSUID must match a fixed pattern, is sealed and found by a keyed digest, and is never logged, audited or given to a Hermes. A message with neither a valid telephone nor a valid BSUID keeps its event unhandled. | Whoever holds the app secret signs any pairing. Meta's real form of the id was not seen: if it differs, only the pattern changes. |

### Outside the protocol

| Threat | Handling |
|---|---|
| Several organizations in one hub, and one reaches another. | Today each installation has one organization. The database already separates by organization; with several, one engine for each. |
| An old connector used to get around the rules. | Minimum version required; the first message of the channel never changes format; a single cipher suite. |
| The hub is led to fetch an address chosen by someone else. | The hub only downloads from a public address; the engine address only changes by an admin, with the passkey. |
| **Proposal, built, not tried on a real Hermes** ([decision 0055](decisoes/0055-arquivos-por-endereco-nos-dois-sentidos.md)). The download by address of `whatsapp_send_file`: a Hermes induced by a text, or a contact, makes the hub fetch an internal address (SSRF), directly, by a name that resolves to a private IP, by a redirect, or by a name that answers differently on a second lookup. | Only `https://`; the name is resolved by the system's resolver and refused if any IP is not public; the hub connects to the IP it checked and never resolves again; at most 3 redirects, each checked again; 10 MB and 20 seconds; every refusal is AR-715 and says no more; no part of the address is logged. Tests: a private address, a redirect to a private address and a name resolving to a private address are refused. | Trust in the system's resolver and in the moment of the check. A public server can still receive a request from the hub's IP (it learns that address). The file fetched is hostile data and goes to WhatsApp as the Hermes asked. |
| **Proposal, built, not tried on a real Hermes** ([decision 0055](decisoes/0055-arquivos-por-endereco-nos-dois-sentidos.md)). A leaked media address (`whatsapp_media_link`): a preview service, a log of another tool, or a Hermes induced by a text passes it on. | 43 characters from the system's generator (unguessable); only the digest is kept; 10 minutes; one file; read-only (opening it spends nothing and writes nothing); malformed, unknown and expired tokens give one identical 404; never logged or audited in the clear; the permission is checked when it is made. | Whoever learns the address gets that one file for up to 10 minutes, up to 10 MB, and the address cannot be taken back sooner. What the other tool does with the file is not seen. |
| Wrong clock and too many requests on the open ports. | Every deadline uses only the hub's clock; an expired invite has its digest erased; limit of requests per origin. |
| Many addresses flood the entry of the panel. | Ceilings per address (an IPv6 /64 counts as one address) and a larger one for everyone, apart for codes and for passkey challenges; a forwarded address the client spoiled is counted under its proxy. Not guaranteed: enough addresses together still fill the ceiling for everyone, and while the flood lasts nobody types a code or signs in. |
| WhatsApp blocks the number; the engine's license changes; a new version of Hermes refuses the connector. | The project does not bundle the engine, states the risk everywhere and plans a contract test per version. |

## 5. What this model does not cover

- The conduct of Hermes: what it does with what it reads.
- The security of Hermes's command channel, which exists outside Arauto. Except one thing: when that channel is a WhatsApp chat with one end on a number of the hub and the admin recorded it, the hub refuses every Hermes writing in it ([decision 0051](decisoes/0051-quem-da-ordens-a-um-hermes-no-whatsapp.md), proposal).
- Text a contact wrote now persists across wakes ([decision 0054](decisoes/0054-uma-sessao-do-hermes-por-contato.md), 24/11/2026, proposal): a Hermes session that never starts over keeps, in its history, text that tries to instruct the Hermes. Each run still reads it as a tool result marked as written by third parties, but a long conversation gives such text more chances.
- The campaign path of decision 0054, section 6: an outside sender that holds the key of the Hermes local API starts a run on the Hermes session of a contact, and its input carries the operator's authority. Arauto does not see that run and checks nothing in it.
- The machine of whoever administers: whoever administers Hermes's server reads the connector files.
- For the official engine (28/11/2026, proposal): the security of Meta's service and of the company's Meta account. Whoever controls that account controls the numbers, with or without Arauto.

## 6. How to test

Each line of section 4 that has a testable rule becomes at least one automatic test before the
corresponding phase is considered done ([12-roteiro.md](12-roteiro.md)). The lines marked as root or
as limit have no test: they have a warning. The security rule tests are checked by mutation: the
rule is taken out of the code, and the test has to fail.
