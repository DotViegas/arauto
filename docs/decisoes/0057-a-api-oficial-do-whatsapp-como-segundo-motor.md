# 0057 — The official WhatsApp API as a second engine

**Status:** proposal, built in two parts · **Date:** 28/11/2026, second part 29/11/2026. The maintainer asked for a number that runs on Meta's WhatsApp Cloud API, set up through a guide inside the panel. The design is the assistant's and the team's: the maintainer approved the requirements and the plan (two parts, the guide first), the prototype of the guide, and the two texts that change `docs/04` and `CLAUDE.md` principle 2, and chose the write-only panel field for the keys. **Both parts are built (the guide and the webhook on 28/11/2026, the sending engine on 29/11/2026) and covered by automatic tests against a fake Meta; none of it was tried on a real Meta account.**

## Why it exists

WAHA, the engine of today, is an unofficial WhatsApp client: WhatsApp may restrict a number that uses it, and the project says so everywhere ([waha-fatos](../../referencia/waha-fatos.md)). The maintainer wants a number on Meta's official API, for sending approved templates to many people from another system and for ordinary conversations with a Hermes. Putting the number on the phone app and the Cloud API at the same time (coexistence) is out of this decision.

## What the maintainer asked

- An official number through the Cloud API, next to WAHA, with the same panel and the same accesses.
- Everything about Meta is a guide in the panel, in small missions for someone who has never used Meta's developer screens: the exact screen, what to copy, where to paste it, a check with Meta and a plain fix. The guide must exist before the admin starts on Meta, so the work is in two parts, the guide first. Every action in the panel has a command twin.
- The keys Meta issues are pasted in a write-only panel field **and** by a command that reads them from the terminal.
- Own use of the API needs no review of the app by Meta. Another system of the same company creates the message templates, with its own key that can only manage templates; Arauto lists the approved ones and sends them.
- A number already running on WAHA moves to the official engine later, as the last mission of the guide.

## What exists today

**Fact, code of 28/11/2026, covered by tests against a fake Meta, not tried on a real Meta account.**

- **Engine kinds.** Migration 0027: the table `engine` accepts the kind `meta_cloud`; one engine per organization and kind; the WAHA columns are required only for WAHA, and every query of WAHA names its kind. Details in [06](../06-modelo-de-dados.md), section 4.
- **Ids, secrets, handle.** `engine_meta` keeps the four ids Meta gives (business portfolio, app, Messaging account, phone number), which are not secrets; the Meta access key and the app secret sealed with the master key; the webhook handle sealed and as a SHA-256; the verify value only as a SHA-256 with its deadline.
- **Graph client.** One fixed host (`graph.facebook.com`, port 443, `https` only, public addresses only), the Graph version of the build (`v27.0`), the key only in the `Authorization` header, answers capped at 256 KiB and 15 seconds, and every Meta error reduced to its status, code and subcode, then to a fixed sentence. Meta's own text is never shown, logged or stored.
- **Checks of the guide.** Read-only calls the admin asks for with a button, never on opening a page: the key judged with the app secret (`debug_token`), the Messaging account and the portfolio that owns it, the phone number in that account, the apps subscribed to the account, the display-name status and the business verification. One write: subscribing the app to the Messaging account, behind its own confirmation.
- **The fourth listener** (`GET` and `POST /v1/meta/<handle>`, off unless `ARAUTO_LISTEN_WEBHOOK` and `ARAUTO_WEBHOOK_URL` are both set; port 8446 in the Easypanel compose), described in [03](../03-arquitetura.md), section 4, and its handling in [05](../05-modelo-de-ameacas.md), row 22.
- **The guide** (missions 0 to 12, with 8 as a notice) and its command `arauto-hub admin whatsapp official guide|set|set-key|set-app-secret|check|webhook|subscribe-app|tick`: [07](../07-telas.md), T10. The steps and their states: [10](../10-maquinas-de-estado.md), section 8.
- **Audit.** Seven actions, four of them security events ([06](../06-modelo-de-dados.md), section 8).
- **The second part, 29/11/2026** (fact, code, same tests): migration 0028 ([06](../06-modelo-de-dados.md), section 4): official numbers (`phone_number_id` instead of a session name), the archive `message_archive` (30 days), the template cache `meta_template`, four new states. **Sending** of text, files, templates and reactions, with a header image or a file uploaded to Meta after the hub fetched it by the rules of [0055](0055-arquivos-por-endereco-nos-dois-sentidos.md). **Reading** from the archive, with `window_open_until`, `delivery` and `error` on what was sent, `reply_to`, and received files by Meta's media id. A **supervision** every 5 minutes. **The states and four alerts** for Meta's refusals ([10](../10-maquinas-de-estado.md), section 9). **Protocol 4 and connector 0.3.0:** two tools and AR-716 to AR-722 ([09](../09-contrato-mcp.md), section 4.2; [14](../14-protocolo-do-canal.md), section 5.1). The panel's missions 8 and 13 to 18 and the Actions window of an official number ([07](../07-telas.md), T10). The commands `arauto-hub admin whatsapp official number add|request-code|verify-code|register|move`.
- **Meta's side, read in its documentation and screens on 28/11/2026, not tried on an account:** [meta-cloud-fatos](../../referencia/meta-cloud-fatos.md).

## The decision (proposal)

### 1. A second kind of engine

The Cloud API is a second adapter behind `WhatsappEngine`, as [0014](0014-traga-o-seu-motor.md) foresaw. Nothing outside `engine/` knows which kind a number has, except the read path. WAHA numbers keep their exact behaviour. The engine of this kind is a remote service: the hub checks its settings but cannot correct them, unlike the engine session of WAHA ([0003](0003-hub-e-motor-separados.md) and [0022](0022-motor-sem-porta-publica.md) are not reopened; each has a dated note).

### 2. A public path of the hub, on its own listener (built)

Meta delivers messages and statuses only by webhook, so the hub gets a public inbound path. It is a **fourth listener**, on its own domain, that serves only `/v1/meta/<handle>`. The order of its checks is fixed: the size and the type of the body and the time it takes to arrive (3 seconds), then the HMAC-SHA-256 of the raw bytes with the app secret in constant time, and only then anything of the organization. The event's own date is judged after the signature, never before it. A duplicate is one event; a batch whose every item is older than Meta's seven days of retries is answered 200 and not stored, while a batch with one item in time is stored whole; one more than five minutes ahead is refused; the answer for everything unknown is the same empty 404. The verify call of Meta is answered only with a verify value the hub drew, which is spent by the first correct use. The body of every call that passed is stored sealed, 14 days.

### 3. Secrets born at Meta (built; approved)

The access key and the app secret are long-lived secrets that Meta creates, so a person has to carry them once. The admin pastes each one into a write-only field of the panel or reads it to the command from the terminal; the hub seals it in the same request and never shows it again. From then on the secret follows principle 2 of `CLAUDE.md`, whose second exception the maintainer approved, and `docs/04` ([04](../04-seguranca-conexao.md), sections 4, 5 and 6). The webhook verify value is a short-lived secret and is shown once.

### 4. The guided setup (built)

Missions 0 to 18 in seven circles, in the panel and in the command, with progress that survives stopping and another admin continuing. A step is **observed** (the hub saw it in a check) or **ticked** (only for what the hub cannot see, and shown as "you said this is done"). Meta's screens are named by their address path and their label as Meta shows it, with the date they were walked, and kept in one dated table. In the first part missions 13 to 18 were shown as left and not reachable; since 29/11/2026 they work (section 6).

### 5. What changed from the first design

- **The hub does not subscribe the webhook.** The first design had the hub call `POST /<app>/subscriptions` so that the verify value would never pass through a person. Meta's reference for that call says WhatsApp webhooks are not supported there and must be set in the App Dashboard. So the admin pastes the address and a verify value in Meta's webhook screen (mission 7), and "verified" means the listener saw the verify call succeed. The hub cannot read an app's webhook address, so it cannot refuse an app that already serves another system: the guide says to create a new app for Arauto, and subscribing warns when another app is on the account.
- **Mission 4 turns green when the key is saved,** not by what Meta says, because Meta judges a key only together with the app secret (mission 5).

### 6. The second part (built, 29/11/2026)

- **One adapter, by the kind of the number.** The Cloud API code lives in the `meta` module and the tools in `whatsapp/` choose by the number's kind; the trait `WhatsappEngine` is unchanged, so WAHA keeps its exact behaviour. An operation Meta has no equivalent of (groups, the check of a telephone, forwarding, editing, deleting) answers AR-716. The plan named `engine/` for the adapter; this is the one place the build differs.
- **Registering and the move.** The panel types the PIN once (six digits, never kept) and the verification code once (never kept); the hub checks that the move is allowed, registers the number at Meta and only then moves the row, so a refusal by Meta moves nothing. The command `arauto-hub admin whatsapp official number move ALIAS --phone-number-id ID` does the same: it reads the PIN from the terminal, never from an argument, checks with Meta that the phone number ID is this number's telephone and that its display name is not declined, has Meta register it, and only then moves; a refusal by Meta moves nothing and removes nothing. A move of one number holds a lock from before the register to after the move write, so two moves at once register only once, and a phone number ID that another number has is refused. The move keeps the alias, the accesses and the chat lines, and each contact's Hermes session key (chats are `digits@c.us`, as WAHA's). It does **not** refuse for a record of [0051](0051-quem-da-ordens-a-um-hermes-no-whatsapp.md), by the maintainer's decision: the confirm window names each Hermes and how, and the confirmed move ends those WhatsApp command chats in the same write (a Hermes whose own WhatsApp runs on the number loses its whole record; a Hermes the number gave orders to loses only that telephone), with one audit line per Hermes; "Go back" removes nothing. The WAHA session is stopped, or logged out and erased when the admin chooses. Groups and chats known only by a hidden identifier stay as rows, inert.
- **A minimal archive** for official numbers, because Meta has no history API: sealed with the organization key, 30 days, purged; it starts empty when a number becomes official.
- **Sending.** Text, files, templates (a header of none, text or image, and no buttons), reactions. The hub does not refuse a send outside the 24-hour window; Meta answers and the hub maps the answer (AR-717). A send answers `accepted`; what Meta reports later shows in a reading as `delivery` and, on a failure, `error`, and the connector adds the sentence of that code beside it (`error_text`). The template cache is refreshed every 5 minutes, by the admin's button, and once when a send names a template it lacks.
- **Received files** by Meta's media id, with the host rule of the Arquiteto's ruling R9: the file's address is used only when it is exactly on `lookaside.fbsbx.com`, and the bytes are checked in size, SHA-256 and type ([05](../05-modelo-de-ameacas.md), row 27). A download that fails the rule answers **AR-703** (R9 said AR-713, whose phrase is about an unknown *sending* result; the Arquiteto ruled AR-703 on 29/11/2026: a download is a read, and its result is never "unknown").
- **The states and alerts of section 9 of [10](../10-maquinas-de-estado.md)**, applied on a tool's call, on a failed delivery and in the supervision; one alert on entering a state.
- **Choices made in the build, confirmed by the Arquiteto on 29/11/2026 (design review of the second part):** the code of a refused download (above); the closed list of received file types (the images, PDF, common audio and video, plain text and the six Office types, each with its byte signature; anything else is served as `application/octet-stream`, never refused), because 0055 has no list; the template tools are listed to every Hermes with send on some number, because the grants the connector gets carry no engine kind (on a WAHA number they answer AR-716); Meta code 131030 maps to AR-721.
- **Contacts known only by a username (R11).** A contact Meta names only by a business-scoped user id has a chat `<bsuid>@bsuid`, sealed and digested like `@lid`, a hidden contact with the key `arauto-wh1-` ([0054](0054-uma-sessao-do-hermes-por-contato.md)); it joins a telephone only from a signed event that carries both in the `contacts[]` entry whose `wa_id` is the message's `from`, and whose `user_id` is the message's `from_user_id` when the message has one (an entry found by its BSUID that carries another telephone joins nothing). A message with neither a valid telephone nor a valid id stays unhandled in `meta_event`. Brazilian ninth-digit forms are not reconciled for official chats (Meta's `wa_id` is taken as it comes).
- **Two more alerts:** the quality of an official number dropped, and a template paused or disabled by Meta ([10](../10-maquinas-de-estado.md), section 9). `arauto_status.numbers[].engine` says `waha` or `official` on every protocol version.
- **Not offered:** the move back to WAHA (undoing a move is pairing the telephone on WAHA again as a new number).

## Security

- The new public path is checked before anything is written (section 2). Secrets: write-only fields, sealed at once, never in a page, log, audit row or tool answer; a test with the log at its most detailed level and planted values finds none.
- Meta and its certificate chain are a third party the hub must trust for this kind. Whoever holds the app secret signs any event; whoever holds the Meta account controls the numbers.
- Another system's app: see section 5.
- **A second host of Meta**, `lookaside.fbsbx.com`, only to fetch a received file, behind the rule of section 6; the file's address is never stored, logged or shown.
- The PIN of a number and the verification code are typed once in the panel (or read from standard input by the command) and are never kept, logged or audited; the PIN is sent to Meta in the register call. The maintainer approved the texts that say so: the second exception of principle 2 in `CLAUDE.md` (the PIN is the admin's own, typed once, sent to the platform in its one call and kept nowhere; the verification code is short-lived), and `docs/04`, section 5 item 4 and section 6 item 23 ([04](../04-seguranca-conexao.md)), which also says that a taken-over panel session can ask for a code and register the number with a PIN it types.

## Pending for the maintainer

1. **The passkey on every action** ([0019](0019-painel-com-passkey.md), [0040](0040-painel-dentro-do-hub.md) pending decision 2). Until it exists, replacing the keys, drawing a verify value and subscribing the app rely on the panel session alone. The limit is written in [04](../04-seguranca-conexao.md), section 6, item 23. He was told this before approving.
2. **The wording of the second part.** The retention of the archive (30 days), the wording of AR-716 to AR-722 and of the panel's texts for the move were written by the assistant and built; the maintainer approved the requirements and the plan, not each word.

## What is not guaranteed

- Nothing was tried against a real Meta account or a real WhatsApp number. Every Meta fact was read in Meta's documentation or on its screens ([meta-cloud-fatos](../../referencia/meta-cloud-fatos.md)), and no contract test against Meta's real API, which would pin each call and its Graph version, exists yet.
- A field the hub reads may not exist as read: for the portfolio that owns a Messaging account, Meta's reference does not list the field; if Meta answers that the field is unknown, the step is "not shown by Meta" and is ticked.
- Meta changes its screens, its labels and its API. The Graph version is a constant of the build.
- The guide's missions 4 and 5 use keys that, if wrong, are refused by Meta only when checked.
- Whether a number restricted on WAHA stays restricted on the Cloud API, whether messages written during a move are lost, and whether the 24-hour window starts closed after a move are unknown (the move).
- Meta's real answers for a received file (the host, the encoding of the SHA-256, the expiry) and for a send were never seen: the contract test against Meta is to be done by hand.
- A secret that passed through a person's clipboard or browser while it was pasted is outside what Arauto can protect.

## Alternatives considered

- **Keys by command only.** The first recommendation (it keeps the rule that a long-lived secret never passes through a screen). The maintainer chose the write-only field as well, for a layperson; the command stays.
- **The hub subscribes the webhook by an API call.** Not possible: Meta does not support it for WhatsApp.
- **The webhook on the port of the connectors.** It would share their connection budget and change `docs/04`; a listener of its own does not.
- **One engine per organization.** It cannot hold WAHA and the official engine at once; the rule is one per organization and kind.
- **Waiting to build the guide with the sending engine.** The admin would have to start on Meta only after everything was built, and Meta's own reviews would start later; two parts let Meta's reviews run while the sending engine is built.

## Note of 05/12/2026 (decision 0061)

"One engine per organization and kind", in this decision, now holds only for WAHA. An organization may have one or more official accounts, each an engine of kind `meta_cloud` with a name (the first is named `main`), its own keys, webhook address, setup steps, templates and events, and Meta's ids unique across the whole hub ([decision 0061](0061-mais-de-uma-conta-oficial.md), proposal, built, tested against a fake Meta, not tried on a real Meta account). Wherever this decision speaks of "the" key or "the" account, it means the key or the account of that engine. Nothing else in this decision changes.
