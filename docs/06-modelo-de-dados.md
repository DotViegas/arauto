# 06 — Data model

**Status: proposal.** The tables of the hub and the rules that apply to all of them. The field lists
bring the main ones, not all.

## Summary

```
organizacao
 ├── admin ── passkey, sessao_painel
 ├── organograma: nivel, lugar               (org chart, proposal)
 ├── hermes ── aparelho ── conexao_canal
 │      │         └── convite
 │      └── acesso ── acesso_conversa
 ├── motor ── numero ── conversa
 │               └── mensagem ── midia        (message archive)
 │      └── engine_meta ── meta_setup_step, meta_event, meta_event_key, meta_template   (official engine, proposal)
 │               numero ── message_archive                          (archive of official numbers, 30 days)
 ├── aviso                                    (outbox)
 ├── evento_motor                             (inbox)
 ├── ligacao, fio ── recado                   (conversation between Hermes)
 ├── oauth_grant ── oauth_credential          (sign-in of an agent of another platform, proposal)
 │       └── event_subscription               (callback of an agent of another platform, or note alert of an OpenBot line, proposal)
 │  hermes ── agent_team                        (list of the agents of an OpenBot line, proposal)
 └── auditoria, chamada_ferramenta, alerta
instalacao, chave_hub, versao_conector        (of the installation, no organization)
```

## 1. General rules

| Rule | Detail |
|---|---|
| Separation by organization | Every business table belongs to an organization: it has `organizacao_id`, or is a child of a table that has it. Every query receives the organization as a mandatory parameter. |
| Identifiers | Randomly drawn, unordered and not guessable. Never a visible sequence. |
| Time | UTC in milliseconds, stored as an integer, always from the hub's clock. No column uses the database's time. |
| Secret that is only checked | The public key or the SHA-256 digest is kept. Never the value. |
| Secret that has to be read back | Only in a column ending in `_cifrado` or `_cifrada`, with XChaCha20-Poly1305. |
| Keys | The master key stays outside the database. It encrypts the hub key, the key of each organization and the secrets of the engine. The organization's key seals the credentials and encrypts the message archive. |
| Login | Only by passkey. There is no password. |
| One database | PostgreSQL ([decision 0031](decisoes/0031-banco-postgresql.md)). What has a retention period stays in tables with purge. |
| Access to the database | Only through a repository layer. In the database, the table names are in English ([15](15-mvp.md), section 2). |
| Migrations | Embedded in the program, forward only. On a database with data, whoever installs takes the backup first and confirms when applying. |

## 2. Who uses the panel

**organizacao**: `id`, `nome`, `estado` (active, suspended), `chave_cifrada` (the organization's key,
encrypted by the master key), `retencao_arquivo_dias`.

**admin**: `id`, `organizacao_id`, `nome`, `email`, `estado`, `criado_em`.

**passkey**: `id`, `admin_id`, `chave_publica`, `contador`, `rotulo`, `criada_em`, `usada_em`.

**sessao_painel**: `id`, `admin_id`, `identificador_sha256`, `expira_em`, `ip`, `encerrada_em`.

An admin who loses the passkey receives another from a second admin. With no second admin, a command
on the server issues a new installation code.

## 3. Hermes and devices

**hermes**: the line of the panel. `id`, `organizacao_id`, `nome` (unique in the organization), `modo`
(quick, shielded), `criado_em`, `excluido_em` (the line is not
erased). (16/11/2026, [decision 0049](decisoes/0049-acordar-pelo-whatsapp-so-pelo-verbo.md): the columns `pode_ser_acordado` and `motivo`, the switch of the Hermes and its reason, are removed. WhatsApp waking is read from the verb `acordar` of the accesses; a migration turns the verb off, on the accesses and on the chat lines, of every Hermes whose switch was off.) The name has a restricted format, does not change and is not reused
([13](13-conversa-entre-hermes.md), section 2).

**aparelho**: an installation of the connector. `id`, `hermes_id`, `identidade_publica`, `estado`
([10](10-maquinas-de-estado.md)), `vigente_geracao`, `vigente_resumo`, `pendente_geracao`,
`pendente_resumo`, `maior_geracao`, `codigo_de_conferencia` and `confirmar_ate` (erased on resolving),
`tentativas`, `inscricoes`, `dados_declarados` (untrusted text), `ip_inscricao`,
`versao_conector`, `criado_em`, `aprovado_por`, `aprovado_em`, `ultimo_contato_em`, `ultimo_ip`,
`encerrado_em`, `motivo`, `marcado_por_restauracao`.

- At most one device in use and one request in progress per Hermes: the column `posicao` (in use,
  request, or empty in a final state) has a unique index per Hermes. `primeira_confirmacao_em` says
  whether the device has already confirmed a credential.
- The hub does not keep the sealed credential: only the generation and the digest of the current one
  and of the pending one. They stay stored after the device is closed: it is by them that the hub
  recognizes a late reuse.
- **Proposal, 19/11/2026 (decision 0053):** in the code, `enrolled_connector` (what the connector
  that ran `join` declared at the enrollment, at most 128 characters, not verified, never shown as
  text) and `enrolled_proto` (the protocol agreed at that enrollment). Written once, by the
  enrollment; a swap overwrites `connector_version` and `proto` and leaves these two.
- A device in generation zero has `vigente_geracao` equal to zero and no current digest; the
  pending one may already exist.
- The line of a device is never erased, not even when the Hermes is deleted: it is by it that the hub
  recognizes a closed identity.

**aparelho_desconhecido**: an identity the database does not know, or that in it was a request closed
by the restoration, and that presented a valid seal
([04](04-seguranca-conexao.md), C11). `organizacao_id`, `identidade_publica`, `dados_declarados`,
`ip`, `visto_em`, `prova_pendente`. The pending proof says that this listing is still a proof of
restoration to be handled: the line is written before restored mode is turned on, and turning the
mode on clears all the pending ones in the same write ([14](14-protocolo-do-canal.md), section 6).

**convite**: `id`, `hermes_id`, `resumo` (SHA-256 of the invite, unique; erased when it expires and,
in the hub, also when it is cancelled), `criado_por`, `expira_em`, `estado`, `usado_em`, `aparelho_id`.
In the code, `join_digest` (SHA-256 of the handle of the instruction page, unique, with a domain prefix; null
when there is no page): it is only set while the invite is `issued` or `used`, and erased when the
invite is cancelled, expires or is superseded, and when the request of its device is approved,
denied, expires or is closed ([decision 0042](decisoes/0042-frase-de-conexao-e-pagina-de-instrucoes.md)).
The handle itself is never kept.
**Proposal, 19/11/2026 (decision 0053):** in the code, the invite also keeps why it was issued:
`reason` (one of twelve fixed words, or empty for an invite issued before the migration),
`version_clause` (`numbers`, `older` or `other_build`), and `version_from` and `version_to` (three
numbers each, `X.Y.Z`, only with the clause `numbers`; the database refuses any other form). The hub
derives them inside the write that issues the invite, from the rows it locked before it closed the
request in progress; no text a device declared reaches them.

**conexao_canal**: `id`, `aparelho_id`, `ip`, `versao`, `aberta_em`, `troca_confirmada_em`,
`fechada_em`, `motivo`. A connection without `troca_confirmada_em` never got to be a channel session.
In the hub, it also keeps when it received a credential: it is the count for the alert of swaps
without "saved". The reason comes from a closed catalog: drop, silence, protocol error, attempt
replaced by another, taken for dead, "saved" past the deadline, "saved" refused, device closed,
presentation without swap, hub stopping and hub stopped. On start, the hub closes the ones the
previous run left open.

Every line that points to a device belongs to its organization: the database refuses a connection or
an invite of one organization that points to a device of another.

## 4. Engine, numbers and chats

**motor**: `id`, `organizacao_id`, `tipo` (waha), `endereco`, `credencial_cifrada`,
`segredo_de_eventos_cifrado`, `versao_vista`, `ultimo_ok_em`.

**numero**: `id`, `organizacao_id`, `motor_id`, `sessao_no_motor` (name randomly drawn by the hub,
never reused), `telefone`, `apelido` (unique in the organization), `estado`, `estado_desde`, `pareado_em`. The alias follows the same restricted format as the
name of the Hermes. (17/11/2026, [decision 0051](decisoes/0051-quem-da-ordens-a-um-hermes-no-whatsapp.md), proposal: the column `de_comando`, the marking by the admin, is dropped by migration 0020, with no carry-over.)

**conversa**: `id`, `numero_id`, `tipo` (contact, group), `identificadores_no_motor` (a chat
may appear with more than one), `nome_exibido` (untrusted text), `ultima_mensagem_em`.

**hermes_whatsapp_phone** (17/11/2026, [decision 0051](decisoes/0051-quem-da-ordens-a-um-hermes-no-whatsapp.md), proposal; migration 0021; the tables carry English names): the record of who gives a Hermes orders on WhatsApp. `id`, `organization_id`, `hermes_id`, `role` (`takes_orders`: the telephone the Hermes's own WhatsApp runs on, one per Hermes; `gives_orders`: a telephone that gives it orders, at most 16), `whatsapp_mode` (`bot` or `self_chat`, only on the `takes_orders` row), `phone_enc` (sealed under its own field, bound to the row), `created_at`. **hermes_whatsapp_phone_digest**: `organization_id`, `phone_id`, `role` and the keyed digest of each form of the telephone, made by the function that gives the digest of the telephone of a number, so the two compare without opening the seal. One Hermes per bridge telephone in the organization. The telephone of the bridge is never also a telephone that gives orders to the same Hermes (18/11/2026): that chat is the self-chat mode. A Hermes removed takes its record in the same write. The telephone is read back only by the admin command and by the window of the panel the admin has open (part B, built and tested against a fake engine, not tried in a browser: the window, the tags of the numbers and the state of each Hermes in the list read the record, and the panel writes it only through the same function as the command); no audit row, log or tool answer carries it, and no address of the panel does. Not guaranteed: only the Brazilian ninth digit is matched across forms; a restored database keeps what the backup had.

**hermes_orders_outside_whatsapp** (18/11/2026, [decision 0051](decisoes/0051-quem-da-ordens-a-um-hermes-no-whatsapp.md), proposal; migration 0023): `organization_id`, `hermes_id`, `created_at`. One row per Hermes: the admin recorded that its orders come from outside WhatsApp. The row exists only while the Hermes has no `hermes_whatsapp_phone` row: the single write (under the lock of the Hermes row) deletes both and writes one; on a hand edit that leaves both, the telephones win. It is removed with the Hermes. The gate never reads it. The hub cannot check the answer.

**sent_message** (24/11/2026, [decision 0054](decisoes/0054-uma-sessao-do-hermes-por-contato.md), proposal, being built; migration 0025; Changed at the maintainer's request of 24/11/2026 ("Começe implementando tudo. Você pode decidir como implementar para que tudo funcione."); wording by his assistant, not reviewed word for word by him.): the messages a Hermes sent through Arauto, so that `whatsapp_read_chat` can say who sent each message of the number. `organization_id`, `number_id`, `chat_id`, `hermes_id` (nullable, `ON DELETE SET NULL`: a removed Hermes leaves the row as "another Hermes"), `id_digest` (the keyed digest of the engine message id, made like `chat_engine_id.id_digest`; the id is never kept in clear), `sent_at`, `purge_at`. It is written right after the engine returns an id (a send for which the engine returns no id leaves no row). **Retention:** a `retention` row of 30 days (open choice C9) and a purge target in `purge.rs`. No telephone, no text and no engine message id in clear in this table, the log or the audit. Change of 01/12/2026 (proposal; built, tested against fakes, not tried on a real Hermes), [decision 0059](decisoes/0059-passos-nas-conversas-de-ordens.md): the table gains `kind` (`tool`, the default, or `step`).

**unlisted_message** (22/12/2026, [decision 0070](decisoes/0070-mensagens-fora-da-lista-do-motor.md), proposal, built; migration 0035): a pointer to each message with buttons, tap on a button or sticker with sound, the messages a person sees that WAHA keeps and leaves out of its list, so that `whatsapp_read_chat` can ask the engine for it. `organization_id`, `number_id`, `chat_digest` (the keyed digest of the identifier of the chat as it arrived, made like `chat_engine_id.id_digest`), `other_chat_digest` (the same, of the other identifier the engine knows the person by, when it said it), `id_digest` (a keyed digest of who wrote it, the number or not, and of the id WhatsApp gave it; unique per number and chat), `id_enc` (the engine message id, sealed), `sent_at`, `received_at`, `purge_at`. Never the text, never a telephone in the clear. No row of `chat` is created for it. **Retention:** 30 days from the arrival, a `retention` row of its own. A row goes before that when the engine says its side deleted the message for everyone, and when the admin erases the history of the engine for the number.

**Hidden identifier linked to a telephone chat** (24/11/2026, [decision 0054](decisoes/0054-uma-sessao-do-hermes-por-contato.md), section 10, open choice C13, proposal): the hub keeps one chat for a person whose telephone chat it has. When the engine answers that a hidden identifier (`@lid`) belongs to a telephone the hub has a chat for, the hidden identifier is recorded as one more engine identifier of that chat (one more row of `chat_engine_id`), instead of a second chat. The same is done after a sending to a telephone, when the engine offers the hidden identifier of that telephone (WAHA `GET /api/{session}/lids/pn/{phone}`; a 404 or any refusal means "not offered" and changes nothing). A pairing is recorded only from an answer of the engine, never from the text of a message. Chats already kept apart are not merged. Not guaranteed: the hub trusts the engine's table, and a wrong pairing would put two people in one chat.

**The official engine** (28/11/2026, [decision 0057](decisoes/0057-a-api-oficial-do-whatsapp-como-segundo-motor.md), proposal; migration 0027; fact, code of 28/11/2026, covered by tests, not tried on a real Meta account). The table `engine` accepts a second kind, `meta_cloud` (`CHECK kind IN ('waha', 'meta_cloud')`), and its rule of one engine per organization becomes one per organization **and kind** (`UNIQUE (organization_id, kind)`; replaced by migration 0031, below, which keeps one only for WAHA). The columns of WAHA (`address`, `events_url`, `events_secret_enc`) are required only for WAHA and are empty for the official kind, whose secrets live in `engine_meta`; every query of WAHA names `kind = 'waha'`. Nothing in `number` changes in this part: no number uses the official engine yet.

**engine_meta** (one row per official engine): the ids Meta gives, which are not secrets (`business_id`, `app_id`, `messaging_account_id`, `phone_number_id`, digits only), the Graph version of the build (`api_version`), the two long-lived secrets born at Meta sealed with the master key (`access_key_enc`, `app_secret_enc`, each with the time it was set and the time Meta last accepted it), the webhook handle sealed (`webhook_handle_enc`, so the guide can show the address again) and as a SHA-256 (`webhook_handle_digest`, how a call finds its engine), the verify value only as a SHA-256 with its deadline (`verify_digest`, `verify_until`), and the times Meta verified the address and a signed event last arrived. A changed id, key or secret clears the proofs that depended on the old value.

**Several official accounts, migration 0031** (05/12/2026, [decision 0061](decisoes/0061-mais-de-uma-conta-oficial.md), proposal; fact, code, covered by tests against a fake Meta, not tried on a real Meta account).
- **engine**: the constraint `engine_one_per_kind` is dropped and a partial unique index keeps one WAHA engine per organization (`WHERE kind = 'waha'`). An organization may have several engines of the kind `meta_cloud`.
- **engine_meta** gains `account_name` (not null; the format of an alias, 1 to 32 lowercase letters, digits, hyphens and underscores, starting with a letter or a digit; unique in the organization; `main` for the row that existed before). Three partial unique indexes make `business_id`, `app_id` and `messaging_account_id` unique across the whole hub, over the rows where each is set (Meta's ids are global); the phone number id of Meta's test number is not under them.
- **Per account:** the setup steps, templates, events and event keys already belong to an engine, so each account has its own, and so has each verify value and webhook handle (columns of `engine_meta`).
- **Removal of an account** is allowed only when no row of `number`, a removed number included, names its engine. It deletes the setup steps, templates, event keys and events of the account, then its `engine_meta` and `engine` rows (its sealed keys with them), and records one security event (`engine.configured`, with the flag `removed`). Adding a number locks the account's `engine_meta` row for share and the removal locks it for update, so one waits for the other: a number added first is counted and the removal is refused; one added after finds no account. The foreign key from `number` to `engine` stays as the last guard.
- **Undo.** Migrations only go forward and an older build refuses a database that has 0031. Going back is restoring the backup taken before it, Restoring loses everything written after the backup, accounts added since included. Before upgrading, check that no Meta id is held by two organizations, or the unique indexes fail and the hub does not start ([03](03-arquitetura.md), section 8).

**meta_setup_step** (the progress of the guided setup, [07](07-telas.md) T10 and [10](10-maquinas-de-estado.md) section 8): one row per step ever checked or ticked: `engine_id`, `step` (a closed list of 14: portfolio, app, app_secret, access_key, account, phone_number, template_key, webhook, app_subscribed, signed_event, payment, display_name, app_live, business_verification), `state` (pending, observed_ok, observed_failed, ticked), `result_key` (the name of a fixed sentence of the program, never a text of Meta), `checked_at`, and who ticked it and when. No secret, verify value, PIN or code is ever written to it.

**meta_event** and **meta_event_key**: a call to Meta's webhook whose signature checked is stored as it came, sealed with the key of the organization (`body_enc`, `event_at`, `received_at`, `processed_at`) and kept 14 days from `received_at` in the first part, handled or not (rule replaced by migration 0028, below); its keyed digest (`key_digest`, of a message or of a status of a message) is kept 8 days from `seen_at`, longer than Meta retries, so a retry is one event. Both have purge rows in `retention` (14 and 8 days in migration 0027). Since migration 0028 an event is handled in the write that records it (`processed_at` is set; a message with neither a valid telephone nor a valid BSUID keeps the event unhandled, so nothing answered 200 is dropped), and `meta_event` is kept 2 days after it was handled and 14 days when it never was.

**Official numbers, migration 0028** (29/11/2026, [decision 0057](decisoes/0057-a-api-oficial-do-whatsapp-como-segundo-motor.md), proposal; fact, code; covered by tests against a fake Meta, **not tried on a real Meta account**).

- **number**: `session_name` may be empty, and `phone_number_id` (Meta's ID of the number, digits, unique among the numbers not removed) is new; a `CHECK` says that **exactly one of the two** is set, so a number is a WAHA number or an official one. New columns `quality_rating` (`GREEN`, `YELLOW`, `RED`, `NA`), `messaging_limit` (`TIER_250`, `TIER_2K`, `TIER_10K`, `TIER_100K`, `UNLIMITED`), `name_status`, `limits_seen_at` and `registered_at`. The states gain `restricted`, `keys_refused`, `payment_problem` and `not_registered` ([10](10-maquinas-de-estado.md), section 4). The code gives an official number a made-up session name that reaches no engine: every WAHA path is scoped to the WAHA engine.
- **chat**: `last_inbound_at`, the time of the last message the contact sent that the hub saw. It is only a hint of whether Meta's 24-hour window is open. A contact Meta names only by a business-scoped user id (BSUID) has the engine identifier `<bsuid>@bsuid`, accepted only from a signed Meta event, sealed and found by a keyed digest in the same way as `@lid` (no new column); the BSUID must match a fixed pattern and is never logged or audited.
- **message_archive** (the minimal archive of official numbers; Meta has no history API, so the chats exist only here): `id`, `organization_id`, `number_id`, `chat_id`, `id_digest` (a keyed digest of Meta's message id, unique per number), `meta_id_enc` (Meta's id, sealed), `direction` (`in`, `out`), `kind` (text, image, document, audio, video, sticker, location, contacts, reaction, template, other), `body_enc` (sealed with the organization key), `at`, `hermes_id` (who sent it, when a Hermes did), `delivery` (`accepted`, `sent`, `delivered`, `read`, `failed`; only for outgoing messages, and it only moves forward), `delivery_at`, `error_code` (an AR code, only when `failed`), `created_at` and `purge_at`. Kept 30 days (`retention`, purge target `message_archive`). The history of an official number starts when it became official: nothing of WAHA's history is copied.
- **meta_template** (the cache of the templates Meta has for the Messaging account): `engine_id`, `name`, `language`, `category`, `status`, `parameter_format` (positional or named), `header` (none, text, image, other), `usable` (whether this version can send it), `body` (at most 1,024 characters), `body_variables`, `variable_names`, `footer`, `quality` and `fetched_at`. Refreshed by the supervision every 5 minutes, by the admin's button, and once more when a send names a template the cache lacks (at most once per 30 seconds per engine, `engine_meta.templates_miss_at`; `templates_at` is the last read).
- **meta_setup_step** gains the step `test_message` (mission 8).
- **Undo.** The previous image refuses a database that has migration 0028 ("newer than this program"). Going back needs the backup taken before `migrate --i-have-a-backup`, and only before a number was moved: after a move, restoring the backup loses the messages received and the moved row. There is no command to move an official number back to WAHA: undoing a move is pairing the telephone on WAHA again as a new number.

Hermes never states the name of the engine session. It states the alias of the number, and the hub
resolves the engine session from the accesses of the Hermes of that device.

**Order numbers, migration 0029** (01/12/2026, [decision 0058](decisoes/0058-numeros-que-recebem-ordens.md), proposal; fact, code; covered by tests against a fake engine, **not tried on a real Hermes or a real WhatsApp**). Orders alone was tried on 01/12/2026, in real use, on one real Hermes and a real WhatsApp.

- **number** gains `role` (`public` or `orders`, not null, default `public`: every number that exists is public after the upgrade) and `order_hermes_id` (the Hermes that takes the orders; set to nothing when that Hermes is removed, so an order number without a Hermes orders nothing and stays `orders`, never `public`). A `CHECK` says that `order_hermes_id` is set only when the role is `orders`. The role `orders` is written only on a WAHA number: the one admin function refuses it on an official number, and the row is read again at every delivery. Orders alone was tried on 01/12/2026, in real use, on one real Hermes and a real WhatsApp; both uses and the steps were tested only against fakes. Change of 01/12/2026 (proposal; built, tested against fakes, not tried on a real Hermes): `role` has a third value, `both` (public service and orders); `order_hermes_id` is set only when the role is `orders` or `both`; `number` gains `show_steps` (not null, default false), which a `CHECK` allows only with a role that takes orders.
- **number_order_phone**: the list of telephones that give orders on an order number, at most 16 per number (counted by the admin function, not by the database). `id`, `organization_id`, `number_id`, `phone_enc` (the telephone sealed with the organization key, the field of `HermesWhatsappPhone` of [decision 0051](decisoes/0051-quem-da-ordens-a-um-hermes-no-whatsapp.md), bound to the row) and `created_at`. **number_order_phone_digest**: the keyed digest of each form of the telephone (as `phone_digest` of a number), unique per number, so one person is on a list once, in any of the forms. A telephone is never in a log, an audit row or a tool answer. Change of 01/12/2026 (proposal; built, tested against fakes, not tried on a real Hermes): the list is that of any number that takes orders; it keeps one digest per telephone, that of its canonical form ([0054](decisoes/0054-uma-sessao-do-hermes-por-contato.md)), and the telephone found is opened and compared at delivery. A telephone that stays on the list in a save keeps its `created_at`.
- The rows of a number's list are deleted in the same write that sets it back to `public`, and when the number is removed. A number named in a record of 0051 cannot get the role, and the telephone of an order number cannot be put in such a record. Change of 01/12/2026 (proposal; built, tested against fakes, not tried on a real Hermes): the same holds for `both`, and the write to `public` also turns `show_steps` off.
- **Undo.** The previous image refuses a database that has migration 0029 ("newer than this program"); going back needs the backup taken before `migrate --i-have-a-backup`.

## 5. Accesses

**acesso**: one per pair (Hermes, number). `id`, `hermes_id`, `numero_id`, `escopo` (all, list),
`ler`, `enviar`, `modificar`, `acordar`, `iniciar_conversa`, `criado_por`, `alterado_em`.

**acesso_conversa**: the chat line. `acesso_id`, `conversa_id`, `ler`, `enviar`, `modificar`,
`acordar`. Unique per pair.

The rules are in [08-permissoes.md](08-permissoes.md). Every change produces an audit event with
the before and the after. (16/11/2026, [decision 0049](decisoes/0049-acordar-pelo-whatsapp-so-pelo-verbo.md): turning `acordar` off on an access in the editor also turns it off on the chat lines of that access, in the same write, each with its event. The migration of 0049 that turns the verb off may not leave one event per line; whether it can is open, and the list given to the admin before the upgrade is then the record.)

In the hub, on 12/11/2026 (proposal, [decision 0039](decisoes/0039-matriz-e-ferramentas-de-whatsapp-no-mvp.md)):
the tables are `access` (`scope`, `can_read`, `can_send`, `can_modify`, `can_wake`,
`can_start_chats`, `created_by`, `created_at`, `changed_at`) and `access_chat` (with `number_id`, so
that the database refuses a chat line of another number). The database also refuses "wake" without
"read" and "start chats" without "send" and scope "all". Removing the number or the Hermes erases
its accesses, each one with its event.

## 6. Queues

**evento_motor** (inbound): `motor_id` + `id_do_evento` (unique), `tipo`, `corpo_cifrado`,
`recebido_em`, `processado_em`. The event is written before the hub answers the engine, and only
leaves after it is handled.

**aviso** (outbound): `id`, `organizacao_id`, `hermes_id`, `tipo` (WhatsApp message or note),
`numero_id` and `conversa_id` (only in the WhatsApp type), `remetente_id` (only in the note type),
`quantidade`, `estado`, `tentativas`, `nao_antes_de`, `posse_ate`, `expira_em` and (24/11/2026, decision 0054, proposal) `falhas_do_motor` (`engine_failures` in the code: the engine errors in a row while the key of the Hermes session was built; after 5 the hidden key is used). There is only one
pending notice per Hermes, type and target: what arrives later adds to the quantity. Change of 01/12/2026 (proposal; built, tested against fakes, not tried on a real Hermes), migration
0030: `held` (an order that waits for a newer connector) and `sent_by_hub` (a message of the notice is
one the hub itself sent; once true it stays true), both false by default.

This design of queues in the database comes from the source service.

## 7. Message archive

**mensagem**: `id`, `organizacao_id`, `numero_id`, `conversa_id`,
`id_no_motor` (unique per number), `direcao`, `autor`, `tipo`, `corpo_cifrado`, `midia_id`,
`hora_no_motor`, `hermes_de_origem` (when it was a Hermes that sent it), `expurgar_em`.

**midia**: `id`, `organizacao_id`, `sha256`, `tipo`, `tamanho`, `caminho`, `expurgar_em`.

The message archive is what allows a Hermes to open and query its WhatsApp without depending on
the engine being up. Retention and purge are mandatory: they are chats of third parties. For an official number, section 4 (migration 0028) has the archive that exists today, `message_archive`; the design below is still the general one.

## 8. Audit

**auditoria**: append only (the database forbids changing and erasing). `seq`, `organizacao_id`,
`quando`, `ator_tipo` (admin, device, system), `ator_id`, `acao` (closed catalog), `alvo_tipo`,
`alvo_id`, `ip`, `resultado`, `codigo`, `seguranca`, `detalhes`. On the screen, the actor "device"
appears with the name of its Hermes. `seguranca` says whether the event changes who may do what: only
those advance the mark ([15](15-mvp.md), section 2, rule 10). The events of the installation and the
refusals of invites that nobody issued have no organization.

The audit **never** contains message content, invite, credential, QR, pairing code or
key.

The official engine adds seven actions (28/11/2026, [decision 0057](decisoes/0057-a-api-oficial-do-whatsapp-como-segundo-motor.md), proposal, built): `meta.access_key_changed`, `meta.app_secret_changed`, `meta.webhook_verified` and `meta.app_subscribed` are security events; `meta.verify_value_issued`, `meta.setup_checked` and `meta.setup_ticked` are ordinary ones. A change of an id is recorded with the names of the fields only. Since 29/11/2026 the move also writes one `hermes.whatsapp_orders_changed` line per Hermes whose order record it ends (reason `number_moved`); and three more security events: `meta.number_added`, `meta.number_registered` and `meta.number_moved`, which carry the alias and the identifiers and never the PIN or the code. None carries a key, a secret, a verify value, the webhook handle or a text of Meta; a check records the step and the fixed result.

Order numbers add three actions (01/12/2026, [decision 0058](decisoes/0058-numeros-que-recebem-ordens.md), proposal, built): `number.role_changed` (the role before and after, and the Hermes) and `number.order_list_changed` (counts only) are security events; `whatsapp.order_refused` is an ordinary one (the Hermes, the number and a reason: `not_listed`, `hidden`, `group`, `old_connector` or `official`), written at most once per Hermes, number and chat per hour, kept in the memory of the process. None carries a telephone, a message or a key. Change of 01/12/2026 (proposal; built, tested against fakes, not tried on a real Hermes): `number.steps_changed` (a security event: number, on or off); `whatsapp.order_refused` gains the reasons `record` and `hidden_data`; a new ordinary event, `whatsapp.order_chat_not_woken` (`matched`, `hidden_data`), has its own once-an-hour limit.

**chamada_ferramenta**: metadata of each call, with short retention. `aparelho_id`, `numero_id`,
`ferramenta`, `resultado` (ok, denied, error), `duracao_ms`, `quando`.

## 9. Of the installation

**instalacao**: `modo_restaurado`, `restaurado_em` (start of the mode), `copia_de` (date of the last
event of the restored database). The audit mark stays **outside** the database, beside the master
key: it is the number of the last security event written. A database behind the mark shows that it
came back from an old backup ([04](04-seguranca-conexao.md), C11).

**chave_hub**: `id`, `chave_publica`, `privada_cifrada` (encrypted by the master key), `criada_em`,
`estado`.

**versao_conector**: `versao`, `sequencia` (a number that only grows; it prevents going back to an
old version), `sha256`, `protocolo_minimo`, `protocolo_maximo`, `assinatura`, `revogada`. It is left
for after the first MVP.

## 10. Conversation between Hermes, alerts and retention

They come in with the first MVP ([15](15-mvp.md)). The rules are in
[13-conversa-entre-hermes.md](13-conversa-entre-hermes.md).

**ligacao** (the peer list): `organizacao_id`, `de_hermes_id`, `para_hermes_id`, `acordar`,
`criada_por`, `alterada_em`. Unique per ordered pair. Origin and destination are different and of the
same organization. Proposal, built ([decision 0050](decisoes/0050-etapa-b-marca-de-seguir.md), migration 0019): the column `peer_link.follow` (boolean, false by default, so false on every existing row), with a `CHECK` that it needs the wake mark. See section 11.

**fio**: `id`, `organizacao_id`, the two Hermes, `criado_em`, `ultimo_recado_em`.

**recado**: `id`, `organizacao_id`, `fio_id`, `de_hermes_id`, `para_hermes_id`, `enviado_em`,
`tamanho`, `texto_cifrado`, `lido_em`, `gerou_aviso`, `expurgar_em`.

**alerta**: what the panel would show the admin. `id`, `organizacao_id`, `tipo` (closed catalog),
`hermes_id`, `aparelho_id`, `quando`, `detalhes`, `visto_em`.

The alert types in the hub, on 11/11/2026:

| Type | When |
|---|---|
| `invite_misused` | The invite was used by another identity (C3). One per request. |
| `identity_copied` | Two waiting connections with the same identity (C6). |
| `quarantined` | A device went to quarantine. |
| `copy_suspected` | The admin did not recognize the last use of the old device, when approving a reconnect (C10). |
| `connection_taken` | A session that was serving was taken for dead and another connection came in its place (C9). |
| `device_left` | The device itself asked for the closing (C10). |
| `reuse_after_closing` | An older seal presented by a closed device (C7). At most one per device every 24 hours, like the log entry of a seal with no explanation. |
| `unconfirmed_swaps` | Three connections without "saved" in 24 hours (C7). |
| `mark_not_advanced` | A security event was written, but the audit mark did not follow. Without it, a restoration that lost exactly that event would go unnoticed. |
| `engine_version_untested` | The engine version changed to one that is not in the list of tested ones ([waha-fatos](../referencia/waha-fatos.md)). One per version change. |
| `engine_session_corrected` | The supervision found an engine session with a configuration different from the hub's (for example, another destination for the events) and corrected it ([10](10-maquinas-de-estado.md), section 4). |
| `number_swapped` | The phone that paired a number is not the telephone the admin added: the accesses stay stopped until `admin number confirm` or `unpair` ([10](10-maquinas-de-estado.md), section 4). |
| `number_down` | (17/12/2026, [decision 0069](decisoes/0069-aviso-de-numero-fora-do-ar.md), proposal) A number stayed down for 10 minutes. Once per incident; details: the number, the situation and since when. |
| `number_back` | A number whose incident was alerted works again for two minutes; details: when and how long it was down. |
| `engine_silent` | The WhatsApp Web engine did not answer the supervision for 10 minutes; details: the engine, the count of its numbers and since when. |
| `engine_back` | An engine whose silence was alerted answers again for two minutes. |

**The marks of down and the incidents** (17/12/2026, decision 0069, proposal; migration 0034). `number.down_since` (kept by a trigger for the down states, [10](10-maquinas-de-estado.md), section 4), `number.admin_disconnected` (the admin asked for the disconnection), `number.engine_stopped_since` (the supervision reads the session of a connected number as stopped) and `engine.silent_since` (the engine does not answer). **down_incident**: `id`, `organization_id`, `number_id` or `engine_id` (one of the two), `started_at`, `alerted_at`, `alert_id`, `up_since`, `ended_at`; at most one open per number and per engine. **hermes.hub_line**: the line through which the hub sends its notes, at most one per organization; triggers refuse it everything but sending (see the decision).

**retencao**: the retention period of each table that has purge.

**media_link** (24/11/2026, [decision 0055](decisoes/0055-arquivos-por-endereco-nos-dois-sentidos.md), proposal, being built; migration 0026; Changed at the maintainer's request of 24/11/2026 ("Começe implementando tudo. Você pode decidir como implementar para que tudo funcione."); wording by his assistant, not reviewed word for word by him.): the media addresses a Hermes asked for with `whatsapp_media_link`. `organization_id`, `number_id`, `chat_id`, `hermes_id`, `message_enc` (the engine id of the message, sealed: it has to be read back to fetch the file), `token_digest` (SHA-256 of the token, unique: the token itself is never kept), `created_at`, `expires_at` (10 minutes after creation). Opening an address writes no row. **Retention:** a `retention` row of 1 day after `expires_at` and a purge target in `purge.rs`. An expired row already gives the same 404 as an unknown token; the purge only removes it. No token, no telephone and no clear engine message id in this table, the log or the audit.

## 11. The org chart (proposal, stage A, 14/11/2026)

Decision [0043](decisoes/0043-organograma-e-niveis.md). Built in the hub; tried only in a desktop Chrome without a window (15/11/2026). Migration 0017 only adds the two tables and writes no row: on a database with data, every live Hermes is "not placed yet" and there is no level.

**org_level**: `id`, `organization_id`, `position` (0 is the top, 0 to 11, no gap, unique per organization), `name` (the format and the reserved words of a Hermes name, unique per organization), `created_at`, `changed_at`.

**org_member**: `hermes_id` (primary key: a Hermes is in one level only), `organization_id`, `level_id`, `map_x` (left edge of the card, 0 to 4000), `role` (for the admin's own reading; null or 1 to 280 characters, no control or direction character), `changed_at`. Two composite foreign keys keep a member from pointing to a level or a Hermes of another organization.

| Limit | Value |
|---|---|
| Levels | 12 |
| Role text | 280 characters |
| Place on the map | 0 to 4000 |
| Body of a publish | 1 MiB |

The program's checks are the authority; the `CHECK`s repeat them as a second line (the control-character check beyond ASCII depends on the database locale).

**Life cycle.** A new Hermes is not placed until the next publish. Removing a Hermes deletes its row (and its role text) in the same write that removes its links; the level stays, empty. The last Hermes leaving a level does not remove it: only a publish does. A publish needs at least one level and every live Hermes placed.

**The follow mark (proposal, [0050](decisoes/0050-etapa-b-marca-de-seguir.md), built and covered by automatic tests; nothing tried on a real Hermes).** Migration 0019 adds `peer_link.follow`, false by default, with a `CHECK` that a marked link also has the wake mark (the database refuses a mark without wake). The invariant that a marked link goes from a higher level to a lower one is **not** in the database, because the levels live in other tables: it is kept by the publish, which refuses a mark on a link that goes sideways or up, including a marked link that a moved card or level no longer makes go down. The mark is not the level and not the kind of an arrow: the kind is still not stored. The link events carry the flags `follow` and `follow_before`, never a level name or a role text. Removing a Hermes removes its marked links in both directions, with the others.

**Change of 10/12/2026 (proposal; built, tested against fakes, not tried on a real platform agent): the follow mark no longer exists.** Migration 0032 drops `peer_link.follow` and its `CHECK`; a note marked as an instruction replaces it ([0065](decisoes/0065-nota-com-instrucao.md), section 12). The link events no longer carry the flags `follow` and `follow_before`. The paragraph above stays as the history of migration 0019.

**Not stored:** the kind of an arrow (instruction, request, note), the connection state and the number chips; they are computed when the page is read. **Read by no part of the channel:** only the panel, the admin commands and the Hermes removal touch these tables; no notice, tool answer or log carries a level name or a role text, and the audit holds neither.

## 12. Agents of other platforms, instruction notes, directory and profile

**Change of 10/12/2026 (proposal; built, tested against fakes, not tried on a real platform agent).** Decisions [0062](decisoes/0062-agentes-de-outra-plataforma.md) to [0067](decisoes/0067-openclaw-pelo-conector.md). Migration 0032 (`0032_agents_network.sql`, forward only) adds the tables and columns below. Times are milliseconds in `BIGINT` and every new row carries `organization_id`. The names are the ones in the database (English), not the Portuguese names the older sections of this file use. The live tests of 08/12/2026, with a ChatGPT agent and a Claude agent, ran against a throwaway test plugin, not against this code.

**hermes** (a line of the network) gains:

| Column | What it holds |
|---|---|
| `kind` | `hermes` (the default, so every existing row stays one), `openclaw`, `dot`, `grok`, `duet` or `openbot`. Set when the line is created; a trigger refuses any change. `dot`, `grok`, `duet` and `openbot` are the kinds that sign in by OAuth. |
| `title`, `specialty` | Optional short texts, one line each: 1 to 60 and 1 to 120 characters. Written by the admin when the line is created; no screen edits them afterwards. |
| `profile`, `profile_set_at` | The text the agent wrote about itself, 1 to 2,000 characters, one line, and when. Both set or both empty. Plain text, not sealed: every agent of the organization can read it ([0064](decisoes/0064-diretorio-e-perfil-do-agente.md)). The admin can delete it. |
| `approver_hermes_id` | The Hermes that asks a person for the agent. Only an OAuth kind may have one, never itself, in the same organization (foreign key). It counts only while the named line is a Hermes, is not removed and has a link with the agent in each direction; otherwise the hub treats it as none. |
| `signin_open_at` | When the admin opened the sign-in of the line; only an OAuth kind. Cleared by the approval, by a revoke and by the removal of the line. The sign-in counts as open for 30 minutes from this time; nothing clears the column when they end. |

The three texts refuse control characters, line and paragraph separators, direction marks and tag characters (the class of the role text of the org chart, section 11). The program's checks are the authority; the `CHECK`s repeat them.

**oauth_grant**: one sign-in of an agent, approved by an admin. `id`, `organization_id`, `hermes_id`, `client_id`, `redirect_uri`, `code_challenge` (PKCE S256, 43 characters), `state` (`coded`, `active` or `ended`), `code_digest` (unique), `code_until`, `code_used_at`, `approved_by` (the admin), `approved_at`, `ended_at` and `end_reason`. The reason is one of `replaced`, `revoked`, `removed`, `code_refused`, `code_reused`, `code_expired`, `refresh_reused` and `refresh_expired`, and an ended grant always has one. A unique index allows **one live grant (coded or active) per line**: a new approval ends the earlier one.

**oauth_credential**: the access and refresh credentials of a grant. `digest` (SHA-256 of the whole text; the primary key), `grant_id`, `kind` (`access` or `refresh`), `state` (`live`, `used` or `revoked`; only a refresh credential can be `used`), `expires_at`, `created_at` and `used_at`. Only digests are kept. The text of a credential, the code, the `client_id` and the redirect address are never written to the audit.

**event_subscription**: a callback of an agent for the event `note.received`. `id`, `hermes_id`, `grant_id`, `callback_url` (`https://`, at most 2,048 characters, unique per line), `secret_enc` (the signing secret, sealed with a key derived from the key of the organization; never shown, logged, audited or returned), `created_at`, `refreshed_at` and `expires_at`. The program allows at most 4 per line. Ending a grant deletes its subscriptions.

**notice** gains `instruction` (boolean, false by default), `thread_id` and `event_done` (the subscriptions already served for that notice). A `CHECK` allows `instruction` and `thread_id` only on a peer notice. **The position is not stored on the notice:** it is computed at delivery from the org chart as it is then. A notice for an agent of another platform is a row of the same kind (`peer`) as one for a Hermes; the events loop leases it instead of a connector.

**peer_message** gains `instruction` (boolean) and `outcome` (`yes`, `no`, `done`, `not_done` or empty).

**peer_link** loses `follow` (section 11).

**audit**: `actor_kind` also accepts `agent`, an agent of another platform acting through its sign-in. New target kinds: `oauth_grant` and `event_subscription`. New actions: `oauth.approved`, `oauth.revoked`, `oauth.refresh_reused` and `hermes.approver_changed` are security events; `oauth.refused`, `event.subscribed`, `event.unsubscribed`, `profile.changed`, `profile.deleted`, `note.sent` and `hermes.signin_opened` are ordinary ones. `note.sent` is written for every note, by a Hermes or an agent, with ids, `instruction`, the position at send time, the `outcome` and `caused_by` when it names a note the sender received or a WhatsApp notice that woke it (otherwise a flag says it did not match); never the text ([0066](decisoes/0066-cadeia-de-pedidos-na-auditoria.md)). `profile.changed` carries the length only. Two partial indexes serve the list of instructions received and the chain.

**Alert.** One new type, `oauth_refresh_reused`: a refresh credential was presented twice and the hub ended the sign-in.

**OpenBot, 10/12/2026** ([decision 0068](decisoes/0068-openbot-na-rede.md), proposal; built, tested against fakes, not tried with a real OpenBot). Migration 0033 (`0033_openbot_agent.sql`, forward only) only adds.

**hermes** accepts the kind `openbot` (the checks `hermes_kind_known`, `hermes_approver_only_oauth` and `hermes_signin_only_oauth` are rebuilt with it) and gains, all for an `openbot` line only (a `CHECK` keeps them empty for any other kind):

| Column | What it holds |
|---|---|
| `team_sender_id`, `team_received_at` | The identifier of the OpenBot agent that sent the list, and when it arrived. Both set or both empty. |
| `team_orchestrator_id` | The agent the admin chose to receive the notes; empty means the sender. It needs a list (`CHECK`). |
| `team_lost_name` | The name of the chosen agent when a new list no longer holds it; the notes then go to the sender and the panel shows an amber notice. Empty otherwise. |
| `alert_off_at` | When the admin turned the note alert off; the panel remembers it. |

The identifiers accept only `A-Z a-z 0-9 _ -`, 1 to 64 characters; the name takes the same text class as the other texts of this section.

**agent_team**: the list of the agents of an OpenBot line. `organization_id`, `hermes_id`, `agent_id`, `name` (1 to 80 characters), `title` (up to 120), `description` (up to 300) and `position` (0 to 199, the order of the list). The key is (`hermes_id`, `agent_id`) and the position is unique per line, so the list has at most 200 agents and no repeat. The three texts are hostile: one line, the same refused characters as above, shown only in the panel and always escaped. A new list replaces the old one whole; removing the line deletes it.

**event_subscription** gains:

| Column | What it holds |
|---|---|
| `origin` | `mcp` (the default: the platform subscribed through `events/subscribe`) or `panel` (the note alert the admin set). The plan foresaw a `format` column; it was not made, because the signature is always Standard Webhooks. |
| `stopped_reason`, `stopped_at` | `deleted` (the routine answered 404 or 410) or `refused` (401), and when. Both set or both empty; only for `panel`. A stopped alert is never posted to and does not count as a subscription for a notice. |

`grant_id` may now be empty: a `panel` alert belongs to the line, not to a sign-in, and an `mcp` one always has a grant (`CHECK`). The address of a `panel` alert must be `https://signal.openbot.run/v1/webhooks/<id>`, with the identifier of 1 to 128 characters of `A-Z a-z 0-9 _ -` (`CHECK`). A partial unique index allows one `panel` alert per line; it counts among the 4 subscriptions of the line, and `expires_at` holds the largest number (no end). The alert is deleted when the sign-in ends for any reason except being replaced by a newly approved one (revoked, code or refresh credential refused, reused or expired), and when the line is removed.

**audit**: new actions `note_alert.set` and `note_alert.off` are security events (they decide where a signed message goes); `note_alert.stopped` (with the reason, written by the system), `agent_team.received` (the count, never the text), `agent_team.orchestrator_chosen` and `agent_team.requested` (with the outcome word) are ordinary ones. None carries the address, the secret or the text of the list.

**Retention.** The events loop sweeps every 60 seconds: a grant whose code was not used ends a minute after the code stopped being good (`code_expired`; the code itself is good for 60 seconds); an active grant whose newest refresh credential expired ends (`refresh_expired`); expired subscriptions are deleted; credentials that ended or expired more than a day ago are deleted. A peer notice that nobody took within 24 hours expires, for an agent of another platform as for a Hermes.

**Not guaranteed.** The profile is data written by the agent; the hub reads it for nothing. Nothing in this section was tried against a real platform.
