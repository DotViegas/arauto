# 0057 — The official WhatsApp API as a second engine

**Status:** proposal, first part built · **Date:** 28/11/2026. The maintainer asked for a number that runs on Meta's WhatsApp Cloud API, set up through a guide inside the panel. The design is the assistant's and the team's: the maintainer approved the requirements and the plan (two parts, the guide first), the prototype of the guide, and the two texts that change `docs/04` and `CLAUDE.md` principle 2, and chose the write-only panel field for the keys. **The first part is built and covered by automatic tests against a fake Meta; it was never tried on a real Meta account. The second part is a proposal and is not built.**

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
- **Meta's side, read in its documentation and screens on 28/11/2026, not tried on an account:** [meta-cloud-fatos](../../referencia/meta-cloud-fatos.md).

## The decision (proposal)

### 1. A second kind of engine

The Cloud API is a second adapter behind `WhatsappEngine`, as [0014](0014-traga-o-seu-motor.md) foresaw. Nothing outside `engine/` knows which kind a number has, except the read path. WAHA numbers keep their exact behaviour. The engine of this kind is a remote service: the hub checks its settings but cannot correct them, unlike the engine session of WAHA ([0003](0003-hub-e-motor-separados.md) and [0022](0022-motor-sem-porta-publica.md) are not reopened; each has a dated note).

### 2. A public path of the hub, on its own listener (built)

Meta delivers messages and statuses only by webhook, so the hub gets a public inbound path. It is a **fourth listener**, on its own domain, that serves only `/v1/meta/<handle>`. The order of its checks is fixed: the size and the type of the body and the time it takes to arrive (3 seconds), then the HMAC-SHA-256 of the raw bytes with the app secret in constant time, and only then anything of the organization. The event's own date is judged after the signature, never before it. A duplicate is one event; a batch whose every item is older than Meta's seven days of retries is answered 200 and not stored, while a batch with one item in time is stored whole; one more than five minutes ahead is refused; the answer for everything unknown is the same empty 404. The verify call of Meta is answered only with a verify value the hub drew, which is spent by the first correct use. The body of every call that passed is stored sealed, 14 days.

### 3. Secrets born at Meta (built; approved)

The access key and the app secret are long-lived secrets that Meta creates, so a person has to carry them once. The admin pastes each one into a write-only field of the panel or reads it to the command from the terminal; the hub seals it in the same request and never shows it again. From then on the secret follows principle 2 of `CLAUDE.md`, whose second exception the maintainer approved, and `docs/04` ([04](../04-seguranca-conexao.md), sections 4, 5 and 6). The webhook verify value is a short-lived secret and is shown once.

### 4. The guided setup (built)

Missions 0 to 18 in seven circles, in the panel and in the command, with progress that survives stopping and another admin continuing. A step is **observed** (the hub saw it in a check) or **ticked** (only for what the hub cannot see, and shown as "you said this is done"). Meta's screens are named by their address path and their label as Meta shows it, with the date they were walked, and kept in one dated table. Missions 13 to 18 are shown as left, not reachable.

### 5. What changed from the first design

- **The hub does not subscribe the webhook.** The first design had the hub call `POST /<app>/subscriptions` so that the verify value would never pass through a person. Meta's reference for that call says WhatsApp webhooks are not supported there and must be set in the App Dashboard. So the admin pastes the address and a verify value in Meta's webhook screen (mission 7), and "verified" means the listener saw the verify call succeed. The hub cannot read an app's webhook address, so it cannot refuse an app that already serves another system: the guide says to create a new app for Arauto, and subscribing warns when another app is on the account.
- **Mission 4 turns green when the key is saved,** not by what Meta says, because Meta judges a key only together with the app secret (mission 5).

### 6. The second part (proposal, not built)

- An adapter with a set of capabilities per kind; an operation the kind lacks answers a typed error. Register the number (a six-digit PIN typed once, never kept) and its verification code from the panel; adding the number and its display name stays a mission in Meta's own screens.
- A minimal message archive for official numbers, encrypted with the organization key, with retention and purge (30 days proposed), because Meta has no history API and the chats exist only in the hub.
- Sending text, files and templates (`whatsapp_send_template`, `whatsapp_list_templates`), a template cache, delivery status and error on each sent message, new error codes, a protocol version bump and a connector build, so the Hermes that uses official numbers must run the new connector. The hub does not refuse a send outside the 24-hour window: Meta answers and the hub maps the error.
- The move of a WAHA number to the official engine, in one audited write that keeps its alias, accesses and chat lines; groups and chats known only by a hidden identifier have no counterpart and stay inert.
- Supervision every five minutes of the number, its quality and limit, and whether the app is still subscribed.

## Security

- The new public path is checked before anything is written (section 2). Secrets: write-only fields, sealed at once, never in a page, log, audit row or tool answer; a test with the log at its most detailed level and planted values finds none.
- Meta and its certificate chain are a third party the hub must trust for this kind. Whoever holds the app secret signs any event; whoever holds the Meta account controls the numbers.
- Another system's app: see section 5.

## Pending for the maintainer

1. **The passkey on every action** ([0019](0019-painel-com-passkey.md), [0040](0040-painel-dentro-do-hub.md) pending decision 2). Until it exists, replacing the keys, drawing a verify value and subscribing the app rely on the panel session alone. The limit is written in [04](../04-seguranca-conexao.md), section 6, item 23. He was told this before approving.
2. **The second part**: the retention of the archive (30 days proposed), the wording of the new error codes and the texts of the move are his to approve when that part is built.

## What is not guaranteed

- Nothing was tried against a real Meta account or a real WhatsApp number. Every Meta fact was read in Meta's documentation or on its screens ([meta-cloud-fatos](../../referencia/meta-cloud-fatos.md)), and no contract test against Meta's real API, which would pin each call and its Graph version, exists yet.
- A field the hub reads may not exist as read: for the portfolio that owns a Messaging account, Meta's reference does not list the field; if Meta answers that the field is unknown, the step is "not shown by Meta" and is ticked.
- Meta changes its screens, its labels and its API. The Graph version is a constant of the build.
- The guide's missions 4 and 5 use keys that, if wrong, are refused by Meta only when checked.
- Whether a number restricted on WAHA stays restricted on the Cloud API, whether messages written during a move are lost, and whether the 24-hour window starts closed after a move are unknown (second part).
- Webhook events of Meta are kept 14 days and nothing reads them yet; the part that reads them must replace the purge rule.
- A secret that passed through a person's clipboard or browser while it was pasted is outside what Arauto can protect.

## Alternatives considered

- **Keys by command only.** The first recommendation (it keeps the rule that a long-lived secret never passes through a screen). The maintainer chose the write-only field as well, for a layperson; the command stays.
- **The hub subscribes the webhook by an API call.** Not possible: Meta does not support it for WhatsApp.
- **The webhook on the port of the connectors.** It would share their connection budget and change `docs/04`; a listener of its own does not.
- **One engine per organization.** It cannot hold WAHA and the official engine at once; the rule is one per organization and kind.
- **Waiting to build the guide with the sending engine.** The admin would have to start on Meta only after everything was built, and Meta's own reviews would start later; two parts let Meta's reviews run while the sending engine is built.
