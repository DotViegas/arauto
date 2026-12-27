# 09 — What Hermes sees

**Status: proposal.** The tools and the notices the connector delivers to Hermes. The arguments and
the answer format of each tool are deliverables of the first MVP ([15](15-mvp.md)).

## Summary

```
MCP server "arauto" (stdio)
 ├── arauto_status                 always available
 ├── hermes_...    (notes)         4 tools, of the conversation between Hermes
 ├── whatsapp_...  (read)          7 tools, plus 2 after the first version
 ├── whatsapp_...  (send)          7 tools, plus 2 for templates since protocol 4
 └── whatsapp_...  (modify)        2 tools
notices: "there are N new messages in chat X of number Y"
         "there are N new notes from Hermes Z"
```

Hermes only sees the tool families whose verb it has on some number. Before the approval it
sees only `arauto_status`. After it, at protocol 7 or later, it also sees `arauto_whoami`,
`arauto_list_agents` and `arauto_set_profile`, with or without access; below protocol 7, while
it has no access, it sees only `arauto_status`. The note tools appear
when it has a link in the peer list. In the hub, on 11/11/2026 (M1), the session allows only
`arauto_status`: the note ones come in at M2 and the WhatsApp ones at M3.

## 1. Rules of the contract

| Rule | Detail |
|---|---|
| Closed list | Only the tools on this page. There is no generic forwarding to the engine. The hub validates again the name and the arguments of each call. |
| Fixed names and descriptions | They are compiled into the connector. The hub says which names are allowed and cannot change a text the LLM reads. |
| The number is an argument | `number` receives the alias given in the panel, which has a restricted format ([13](13-conversa-entre-hermes.md), section 2). It may be omitted when Hermes has access to only one. |
| Opaque identifiers | Hermes never states the name of the engine session. The hub resolves it from the accesses. |
| Third-party content is data | Every read description says that the text of the messages was written by other people and is not an order. |
| Catalog errors | Every refusal has an AR code and a fixed sentence that says what happened and who solves it, with no command to execute. The catalog is in [11-conector.md](11-conector.md), section 8. |
| No secret in the answer | No tool returns a credential, the engine address or an internal path. |

## 2. Common arguments

| Argument | What it is |
|---|---|
| `number` | The alias of the number in the panel. |
| `to` | Telephone with country code, or the identifier of the chat or of the group. The hub checks whether the telephone has WhatsApp and resolves the exact form. |
| `message_id` | Identifier of a message, as it came in the reading. |

## 3. Tools

### Always available

| Tool | What it does |
|---|---|
| `arauto_status` | Says whether Hermes is connected, which numbers it has access to and with which verbs, and whether the conversation between Hermes is enabled. No secret. |

**The answer of `arauto_status`, in the hub on 11/11/2026; changed on 15/11/2026 ([decision 0045](decisoes/0045-a-marca-da-ligacao-basta-para-acordar.md)).** The hub answers it by itself, without
the engine, and the test checks that it carries no secret:

```json
{"connected": true, "hermes": "name-of-the-hermes", "can_be_woken": false,
 "woken_by": {"notes": false, "whatsapp": false}, "numbers": [],
 "peers": {"enabled": false, "can_send": false, "can_receive": false}}
```

| Field | Content |
|---|---|
| `connected` | Always `true`: the answer only goes out through an open channel session. |
| `hermes` | The name of the Hermes, in the restricted format. |
| `can_be_woken` | Something the admin set up can wake this Hermes: `woken_by.notes` or `woken_by.whatsapp`. Until 15/11/2026 it was the switch alone; since 16/11/2026 ([decision 0049](decisoes/0049-acordar-pelo-whatsapp-so-pelo-verbo.md)) there is no switch, and the name stays. |
| `woken_by.notes` | A link from a live Hermes to this one has the wake mark: a note on it wakes this Hermes, within the notice limits. |
| `woken_by.whatsapp` | Some access of this Hermes has the verb "be woken" (16/11/2026, [decision 0049](decisoes/0049-acordar-pelo-whatsapp-so-pelo-verbo.md): the switch "woken by WhatsApp" no longer exists; the name of the field does not change); whether a given chat wakes still depends on its line, the kind of chat and the state of the number. |
| `numbers` | The numbers and the verbs. Empty until M3; the format of each item is a deliverable of M3. |
| `peers.can_send` | There is a link from this Hermes to another. |
| `peers.can_receive` | There is a link from another Hermes to this one. |
| `peers.enabled` | Either of the two. |
| `local_waking` | Added by the **connector**, not by the hub (proposal, 15/11/2026, [decision 0046](decisoes/0046-chave-pela-entrada-e-hermes-sem-chave.md)): `true` when the connector of this Hermes received the key of Hermes's local API. When `false`, nothing wakes this Hermes whatever `can_be_woken` says (the field `can_be_woken` is computed from the notes and the verb; it is no longer a column, [decision 0049](decisoes/0049-acordar-pelo-whatsapp-so-pelo-verbo.md)). It overwrites any value of the hub. The tool description does not change. It says only that the key arrived. Whether a woken run has the Arauto tools is `woken_run_tools`. |
| `woken_run_tools` | Added by the **connector** (proposal, 18/11/2026, [decision 0046](decisoes/0046-chave-pela-entrada-e-hermes-sem-chave.md)): what `join` found in `platform_toolsets.api_server` of the configuration of Hermes, the list of tools of the runs a notice wakes, read from the connector's own file at each call: `included`, `default` (no list), `added` (`join` appended `arauto`; Hermes may apply it only after its gateway restarts), `missing`, `empty` (cannot tell), `unreadable` (cannot tell), `not_checked`. Only on a successful answer; it overwrites any value of the hub. The tool description does not change. |
| `woken_run_tools_text` | Added by the **connector**: the fixed sentence of that state, compiled into the connector (principle 6), with what to do. Same rules. |
| `keep_in_memory` | Added by the **connector**, not by the hub (proposal, 15/11/2026, [decision 0047](decisoes/0047-notas-do-arauto-na-memoria.md)): one fixed text, a reminder sentence followed by the three Arauto lines, separated by line breaks. Only on a successful answer. It overwrites any value of the hub. The tool description does not change. The connector cannot know whether the lines are in the memory of Hermes. |
| `approved_replies`, `approved_replies_text` | Added by the **connector** (05/12/2026, [decision 0060](decisoes/0060-modo-de-respostas-aprovadas.md); built, tested against fakes, not tried on a real Hermes), only when the approved replies mode is not off: `approved_replies` is `on`, `invalid` or `silence_unreadable`, and `approved_replies_text` is the fixed sentence of that state, compiled into the connector. Any value of the hub under these names is removed first. A silence file that cannot be read is said here too (`approved_replies` is then `silence_unreadable`). |

Only the hub's answer is written. Without a channel session (pending request, channel down), the one
that answers the tool is the connector, and that answer is not written yet.

### Read

| Tool | What it does |
|---|---|
| `whatsapp_status` | State of the number: connected or not, and limits that WhatsApp imposed. |
| `whatsapp_list_chats` | Lists the chats and the groups, from the most recent to the oldest, with the last message. |
| `whatsapp_read_chat` | Reads the messages of a chat: author, text, file (without downloading), quote, edit, deletion and reactions. Default 30, maximum 200, within a budget of 256 KiB per answer: it cuts at whole messages and says whether there are more. `before` and `after` to move in time. Since 24/11/2026 ([decision 0054](decisoes/0054-uma-sessao-do-hermes-por-contato.md), proposal, being built): the answer has a chat-level `phone` (`+digits` for a contact chat; `null` for a group or a hidden contact whose telephone the engine does not know), and each message sent by the number (`from_me` true) has `sent_by`: `you_through_arauto` (the reading Hermes sent it), `another_hermes_through_arauto` (another or a removed Hermes; the name is never given) or `outside_arauto` (no record: sent from the WhatsApp app or another bridge, older than the 30-day record, or a send whose id the hub did not receive). Change of 01/12/2026 (proposal; built, tested against fakes, not tried on a real Hermes): the step messages of order runs are left out; after the 30-day record, or when the engine gave no identifier, one shows as `outside_arauto`. Change of 22/12/2026 ([decision 0070](decisoes/0070-mensagens-fora-da-lista-do-motor.md), proposal; built, tested against a fake engine, not tried on a real number): on a number of WAHA, the messages the engine keeps out of its list (a payment code sent as a message with a button, a tap on a button) come in their place, asked of the engine one by one; one it does not give, or gives with neither a text nor a file, comes with an empty `text` and `unreadable: true`, a field only such a message has. |
| `whatsapp_get_contact` | Public data of the contact: name, profile text, photo and whether it is a business account. |
| `whatsapp_download_media` | Downloads a photo, PDF, audio or document of a message, up to 7 MB. An image arrives for the LLM to see. |
| `whatsapp_media_link` | Gives a short-lived https address of the file of one message (photo, PDF, audio or document), for a tool that downloads files by address. Arguments `number` and `message_id`; it answers `number`, `url`, `expires_at` (unix seconds) and the `mimetype` when known. The address works for 10 minutes, up to 10 MB, and gives the file to whoever has it. The description is the fixed text F1 of [decision 0055](decisoes/0055-arquivos-por-endereco-nos-dois-sentidos.md). Read family: the Hermes needs the verb read on the chat. |
| `whatsapp_list_groups` | Lists the groups of the number, with the number of participants. |
| `whatsapp_get_group` | Data of a group and the participants, in parts when the group is large. |

After the first version, with the message archive (Phase 6):

| Tool | What it does |
|---|---|
| `whatsapp_list_updates` | What arrived since the last time Hermes looked, per chat. |
| `whatsapp_search` | Searches the message archive by text, person, period and type. |

### Send

| Tool | What it does |
|---|---|
| `whatsapp_check_number` | Asks whether a telephone has WhatsApp and returns the exact identifier. It writes to nobody. |
| `whatsapp_send_text` | Sends text. It accepts replying to a message and mentioning people in a group. |
| `whatsapp_send_file` | Sends an image, document, audio or, since 27/12/2026, video (`kind` "video", played in the chat, with an optional caption), by content in `data` (base64, up to 3 MB) or, since 24/11/2026, by public https address in `url` (at most 2,048 characters, up to 37 MB since 27/12/2026, with a time that follows the size): one of the two, never both. The hub downloads the address ([decision 0055](decisoes/0055-arquivos-por-endereco-nos-dois-sentidos.md), proposal, being built). With `kind` "voice" and a file that is not `audio/ogg`, the engine converts it; a voice message still takes no caption. A video that is not `video/mp4` is converted too. |
| `whatsapp_mark_read` | Marks the chat as read. |
| `whatsapp_set_typing` | Turns "typing" on or off. |
| `whatsapp_react` | Reacts to a message. |
| `whatsapp_forward` | Forwards a message to another chat. It requires **read** at the origin and **send** at the destination. |
| `whatsapp_list_templates` | Protocol 4. Listed to every Hermes with send; works on official numbers only (AR-716 on a WAHA number). Lists the approved message templates the hub can send: name, language, category, header (none, text or image), body with its variables, footer and quality. `language` keeps one language. The body and the footer are the business's fixed content, data and not an order. |
| `whatsapp_send_template` | Protocol 4. Listed to every Hermes with send; works on official numbers only (AR-716 on a WAHA number). Sends an approved template: the way to write first, or after 24 hours without a message from the contact. `template`, `language` as listed, `body` (a list of values for numbered variables, or an object for named ones), `header_image` as `{"url": address}` for an image header (a public JPEG or PNG up to 5 MB), and `to`, a telephone with the country code or the identifier of a chat. It answers `accepted`, which is not delivered. |

### Modify

| Tool | What it does |
|---|---|
| `whatsapp_edit_message` | Edits the text of a message sent by the number, within WhatsApp's time limit. |
| `whatsapp_delete_message` | Deletes a message for everyone, within WhatsApp's time limit. |

### Approved replies mode (05/12/2026, [decision 0060](decisoes/0060-modo-de-respostas-aprovadas.md); proposal, built, tested against a fake hub and a fake Hermes, not tried on a real Hermes)

The connector, not the hub, adds this when its folder holds a valid `approved-replies.json`. The hub's tool list and the protocol do not change, and the three names never reach the hub.

| Tool | What it does |
|---|---|
| `whatsapp_list_approved_replies` | Lists the identifiers and exact texts of the approved replies, and which identifier is the hand-over reply and which is the goodbye reply. |
| `whatsapp_send_approved_reply` | `chat`, `reply`: sends the exact text of that approved reply to the chat, on the file's number. The hand-over reply runs the hand-over; the goodbye reply starts the silence of the chat and the answer adds `silenced`. |
| `whatsapp_hand_over` | `chat`: sends the hand-over reply, starts the silence of the chat and sends the owner's template with the contact's telephone. The answer says `handed_over`, `silenced`, `owner_notified` and, when the notice went, `contact_telephone_sent` (`false` when the value was the chat identifier because the hub gave no telephone). A failed template leaves the silence and answers `owner_notified: false`; a failed hand-over reply leaves everything as it was. |

- **Hidden and refused.** In the mode the connector does not list, and refuses with AR-701 at call time, every free WhatsApp send and modify tool, `hermes_send_message` (and any tool that would make another Hermes or the hub deliver text the Hermes wrote). With a file that is not valid, every tool of the send and modify families is hidden and refused, and the three tools are not listed.
- **Refusals.** A chat in silence, of a number other than the file's, or the owner's chat (`owner.chat` of the file) is AR-705, before anything is sent. Calls of the two sending tools on one chat run one at a time, so a second call sees the silence the first one started. An unknown reply identifier is AR-711. A call to one of the three tools with the mode off or the file not valid is an unknown tool (`-32602`) at the connector's MCP server and AR-711 at the leader. The three tools are listed, and answered, only once the hub released `whatsapp_send_text` to this Hermes; before, a call to one of them is AR-701. A silence file that cannot be read refuses every approved reply and every hand-over with AR-701; a call that would start a silence when 10,000 chats are already silent is AR-709.
- Reading, `whatsapp_mark_read`, `whatsapp_set_typing`, `whatsapp_check_number` and `whatsapp_list_templates` stay listed.

### Conversation between Hermes

| Tool | What it does |
|---|---|
| `hermes_list_peers` | Lists the peers of this Hermes, and whether it can send and receive. |
| `hermes_send_message` | Sends a note to a peer, in a new thread or in one that already exists. It returns the thread and the note and, added by the connector, `to_get_the_reply` (below). |
| `hermes_list_threads` | Lists the threads, with the number of unread ones. |
| `hermes_read_thread` | Reads the notes of a thread. |

**The field `to_get_the_reply` (proposal, 15/11/2026, [decision 0048](decisoes/0048-resposta-na-conversa-que-perguntou.md); built, not tried on a real Hermes).** In the pattern of `local_waking` and `keep_in_memory`: the connector adds it, never the hub. Only to a successful `hermes_send_message`, and only when the thread of the hub parses as a UUID; the thread is reprinted hyphenated. It overwrites any value the hub sent under that name. The description of the tool does not change. Three lines of fixed text, approved word for word by the maintainer on 15/11/2026 (`{thread}` is the hyphenated UUID):

> If you asked something and expect an answer, do not wait in this turn. Run the command below with your terminal tool as a background process with notify on (background=true, notify=true), tell your operator that you will report the answer when it arrives, and end your turn:
> "$HOME/.arauto/arauto-connector" await-reply {thread}
> When the command ends you will be told here; then read the thread with hermes_read_thread and report to your operator. If the terminal refuses notify, do not run it: the answer may wake you in a separate run. Do not run it after a message that only answers or thanks.

The rules, the ceilings and the errors are in [13-conversa-entre-hermes.md](13-conversa-entre-hermes.md).

## 4. Cautions the hub keeps

They come from the experience of the source service:

- `to` and `message_id` are validated and encoded before going to the engine. Without that, a value
  with `../` would reach the engine session of another number.
- Sending by address: the one that downloads is the hub, and only from a public address. The first
  MVP sent only by content; the sending by address was built on 24/11/2026
  ([decisoes/0055](decisoes/0055-arquivos-por-endereco-nos-dois-sentidos.md), proposal), keeping
  [decisoes/0024](decisoes/0024-envio-de-arquivo-por-endereco.md).
- Brazilian telephone with and without the ninth digit: the hub tests both forms.
- Change of 01/12/2026 (proposal; built, tested against fakes, not tried on a real Hermes): a write from a number of the hub that is on the list of a number that takes orders,
  in the chat with that number, is refused to every Hermes with the same answers (AR-705, AR-712)
  ([08](08-permissoes.md), section 3).
- A write in the chat where a Hermes takes orders on WhatsApp, or to its telephone, is refused to every Hermes. Every Hermes but one gets AR-705 (AR-712 for a message of that chat), the same answers as for a chat that does not exist or a message that cannot be changed, without saying why. The Hermes whose own command channel it is gets AR-714 on protocol version 2 ([14](14-protocolo-do-canal.md), section 5.1), and AR-705 or AR-712 otherwise. Reading is not refused. Only what the admin recorded is refused ([08](08-permissoes.md), section 3, rule 7; 17/11/2026, [decision 0051](decisoes/0051-quem-da-ordens-a-um-hermes-no-whatsapp.md), proposal). `arauto_status` does not change, and the names of the tools do not change; the descriptions of `whatsapp_send_text`, `whatsapp_send_file` and `whatsapp_forward` end with "Do not write through Arauto in a chat where you take orders: reply or report in that chat the way its orders reach you, outside Arauto.", and a Hermes has them only with a connector built after 18/11/2026 (proposal).
- Editing without stating the text and deleting without the full identifier are refused: in the
  engine, both have dangerous behavior by default.

### 4.1 Files by address (24/11/2026, [decision 0055](decisoes/0055-arquivos-por-endereco-nos-dois-sentidos.md), proposal, being built)

Changed at the maintainer's request of 24/11/2026 ("Começe implementando tudo. Você pode decidir como implementar para que tudo funcione."); wording by his assistant, not reviewed word for word by him. Not tried on a real Hermes.

- **`whatsapp_media_link`**: in the table above. Its description is the text F1 of the decision, fixed in the connector. The address it gives is a short-lived secret: it appears once, in the answer, and is not logged or audited in the clear ([04](04-seguranca-conexao.md), C12).
- **`whatsapp_send_file` by `url`**: its description gains, after "by content", the text F2: "or by a public https address in `url` instead of `data`: the hub downloads it, up to 37 MB." The send limit of the number counts the file once.
- **AR-715** (protocol version 3 and later): "The file at that address could not be fetched: it is not a public https address, it is too large, or it did not answer in time." Every refusal of the address answers it, whatever the reason, and says no more. On a connection of protocol version 2 or less the hub answers AR-711 in its place, since the catalog of that connector has no `url` at all ([14](14-protocolo-do-canal.md), section 5.1; built 24/11/2026, proposal).
- What another system does with an address, or what address it gives back, is outside Arauto.

### 4.2 Official numbers (29/11/2026, [decision 0057](decisoes/0057-a-api-oficial-do-whatsapp-como-segundo-motor.md), proposal)

**Built and covered by automatic tests against a fake Meta and a fake Hermes; never tried on a real Meta account or a real Hermes.** The tools, the arguments and the access checks are the same as on a WAHA number, in the same order ([08](08-permissoes.md), sections 3 and 8); what differs is where the answer comes from.

- **Reading comes from the archive of the hub**, not from an engine: `whatsapp_list_chats`, `whatsapp_read_chat` and `whatsapp_get_contact` show only what the hub saw since the number became official. A chat has `window_open_until`, the time Meta's 24-hour window closes counted from the contact's last message the hub saw: a hint, never a promise. A chat is identified as on WAHA (`digits@c.us`), so a moved number keeps its chats, its lines and each contact's Hermes session key. A contact that Meta names only by a username (a business-scoped user id, BSUID), with no telephone, has a chat `<bsuid>@bsuid` that comes only from a signed Meta event; it is a hidden contact (`phone` is empty, `whatsapp_get_contact` gives only the profile name, the BSUID is never shown, logged or audited), its Hermes session key is the hidden-contact key of [0054](decisoes/0054-uma-sessao-do-hermes-por-contato.md) (`arauto-wh1-`), and a reply to it goes by Meta's `recipient` field (not yet seen on a real account). The BSUID joins a telephone chat only when a signed event carries both in the `contacts[]` entry whose `wa_id` is the message's `from` (and whose `user_id` is the message's `from_user_id` when it has one), never from message text.
- **Reading an outgoing message** shows `sent_by` and, from what Meta reports later, `delivery` (`accepted`, `sent`, `delivered`, `read`, `failed`; it only moves forward) and, when it failed, `error` with an AR code. The **connector** adds `error_text`, the catalog sentence of that code, beside `error` in each message of `whatsapp_read_chat` and in `last_message` of `whatsapp_list_chats` (principle 6: the hub sends the code; a value the hub puts under that name is removed; an unknown code gets no sentence). A message that answers another carries `reply_to`, the identifier of that message, when the archive has it in the same chat.
- **A send answers `accepted`**, which is not delivered: Meta reports a failure later, in a status.
- **`arauto_status.numbers[]`** carries `engine` (`waha` or `official`) on every protocol version, for each number; an added field is compatible.
- **`whatsapp_status`** adds `engine` (`official`), `state` (`connected`, `restricted`, `keys_refused`, `payment_problem`, `not_registered`, or `unavailable`), `quality`, `messaging_limit`, `limit_scope` (`portfolio`: the limit is shared by every number of the company's business portfolio), `templates_approved` and `checked_at`.
- **Received files.** `whatsapp_download_media` (up to 7 MB) and `whatsapp_media_link` (up to 10 MB) work on an official number: the hub asks Meta for the file by its media id, which it keeps sealed in the archive row, and checks it before giving it on (the rules are in [05](05-modelo-de-ameacas.md), row 27). The type given to the Hermes is the hub's, from a closed list of types whose bytes agree with the type; anything else is `application/octet-stream`. After Meta's own expiry of the file the answer is AR-712.
- **A file or a header image is uploaded** to Meta by the hub (it downloads the address with the rules of [0055](decisoes/0055-arquivos-por-endereco-nos-dois-sentidos.md) first), never given to Meta by address.
- **Tools the number's kind does not offer** answer AR-716: on an official number, anything on groups, `whatsapp_check_number`, `whatsapp_forward`, `whatsapp_edit_message` and `whatsapp_delete_message` (Meta has no equivalent); on a WAHA number, the two template tools. The sentence is the same for both and names no tool: "This action is not available on this number: its kind of WhatsApp connection (engine in arauto_status) does not offer it."
- **The answers of Meta's refusals** come as AR codes. The hub reduces every Meta answer to its code and maps it with a closed table ([meta-cloud-fatos](../referencia/meta-cloud-fatos.md), section 8); Meta's own text never reaches a Hermes. AR-716 to AR-722 are new in protocol 4; a connector that agreed an older version gets the nearest older code ([14](14-protocolo-do-canal.md), section 5.1). **Readings follow the same rule**: on a connector of protocol 3 or older the `error` of a message in `whatsapp_read_chat`, and in `last_message` of `whatsapp_list_chats`, carries the mapped code (AR-719, AR-720 and AR-721 as AR-705; AR-722 as AR-702; AR-716 and AR-718 as AR-711), never a code outside that connector's catalog.
- **Three refusals in a row stop the tools for a minute.** Seen on Hermes Agent v0.23.2 (one trial): after 3 refused calls in a row of one MCP server, Hermes pauses every tool of that server for 60 seconds ([hermes-fatos](../referencia/hermes-fatos.md), N46). Three synchronous Arauto refusals in a row (for example AR-717, AR-701, AR-718) therefore stop all Arauto tools of that Hermes for a minute; one success resets the count.
- **Not guaranteed.** The files, the delivery statuses and the window were not seen on a real Meta account. The hub does not know every way a window opens, so it never refuses a text outside the 24 hours by itself.

## 5. Notices

There are two types. The first is a new message in a chat in which Hermes can be woken. Edit,
deletion and reaction are recorded and appear in the reading, but do not wake.

| Notice field | Content |
|---|---|
| `kind` | `whatsapp` |
| `number` | The alias given by the admin. |
| `chat` | Opaque identifier of the chat. |
| `count` | How many new messages. |
| `id` | Identifier of the notice, to discard repetition. |
| `session` | Optional (24/11/2026, [decision 0054](decisoes/0054-uma-sessao-do-hermes-por-contato.md), proposal, being built; Changed at the maintainer's request of 24/11/2026 ("Começe implementando tudo. Você pode decidir como implementar para que tudo funcione."); wording by his assistant, not reviewed word for word by him.). The key of the Hermes session of that contact: `arauto-wa1-` (contact), `arauto-wg1-` (group) or `arauto-wh1-` (contact known only by a hidden identifier) followed by 64 lowercase hexadecimal characters, a SHA-256 digest of telephones or identifiers and fixed words. The connector accepts only `^arauto-(wa1|wg1|wh1)-[0-9a-f]{64}$` (since protocol 5 also `wc1`, see the row `order`); any other value makes it answer `rejected`. It never enters a sentence and the `Debug` output of the notice never prints it. The hub sends it only on a channel whose agreed protocol version is 3 or more. |
| `order` | Optional boolean (01/12/2026, [decision 0058](decisoes/0058-numeros-que-recebem-ordens.md), proposal, built; not tried on a real Hermes). `true` only on a number the admin set to take orders (alone or besides public service; orders alone tried on a real Hermes on 01/12/2026, both uses only against fakes), only for a telephone on its list, and only on a channel whose agreed protocol version is 5 or more; absent otherwise, so a notice without the mark is byte-identical to the one before the field existed. It always comes with a `wc1` key (`arauto-wc1-`), and a `wc1` key always with `order: true`: the connector accepts one only with the other, and anything else is `rejected`. It selects a third fixed sentence in the connector ([14](14-protocolo-do-canal.md), section 5.3). |

The notice carries no message text, contact name or group subject. The key is a digest and carries no telephone in clear.

On an order number the connector wakes the Hermes with `session_id` set to the `wc1` key, a Hermes session of that person alone, and with the order sentence S1 ([decision 0058](decisoes/0058-numeros-que-recebem-ordens.md)). The Hermes answers with `whatsapp_send_text`, with the number and the chat of the notice, as in any run. **The descriptions of the tools do not change** with this update (the changed files of 01/12/2026 include no file of the tool descriptions). A call by a Hermes that is not the one an order number takes orders for is AR-701 ([08](08-permissoes.md), section 3). Orders alone was tried on 01/12/2026, in real use, on one real Hermes and a real WhatsApp; both uses and the steps were tested only against fakes. Change of 01/12/2026 (proposal; built, tested against fakes, not tried on a real Hermes): the same holds for the listed people of a number with both uses; for such a run the connector may report the steps ([decision 0059](decisoes/0059-passos-nas-conversas-de-ordens.md)). The descriptions of the tools still do not change.

On waking, the connector sends the key as the body field `session_id` of `POST /v1/runs`, next to `input`, and never the header `X-Hermes-Session-Key`; a peer notice carries no key and wakes a new Hermes session each time. A WhatsApp notice without `session` on an agreed version of 3 wakes once with the sentence of before and no `session_id`, is counted in the status of the connector (`wakes_without_session`) and logs one warning without content (open choice C12). The rule of the key is in [14](14-protocolo-do-canal.md).

In the approved replies mode (05/12/2026, [decision 0060](decisoes/0060-modo-de-respostas-aprovadas.md)) the fixed sentence of a WhatsApp notice **of the file's number that is not an order** is replaced by one that says to read the chat and answer only with `whatsapp_send_approved_reply` or `whatsapp_hand_over`, never with free text; the line of [decision 0054](decisoes/0054-uma-sessao-do-hermes-por-contato.md) about the continued conversation stays. An order notice and a notice of another number keep their sentence. With a file that is not valid, the sentence says that sends are off ([11](11-conector.md), section 8). A notice of a chat in silence wakes nothing and is confirmed as handled.

The second is a new note from another Hermes: `kind` is `peer`, with `from`, `count` and `id`
([13](13-conversa-entre-hermes.md), section 5). Since 15/11/2026 (proposal, [decision 0048](decisoes/0048-resposta-na-conversa-que-perguntou.md)) the fixed sentence of a peer notice also says that what a run writes reaches no one and how to answer: by `hermes_send_message`, in the same thread, even when the answer is that the Hermes cannot or will not do it. The connector checks the format of each field before
assembling the fixed sentence, and refuses a notice of a type it does not know
([14](14-protocolo-do-canal.md), section 5.3).

A peer notice may also carry the optional boolean `follow` (proposal, [decision 0050](decisoes/0050-etapa-b-marca-de-seguir.md); built in the protocol, the connector and the hub, with automatic tests; not tried on a real Hermes): with `true`, the connector uses a second fixed sentence. The descriptions of the tools do not change: they keep saying that a note is data, and none contains the word "follow".

**Change of 10/12/2026 (proposal; built, tested against fakes, not tried on a real Hermes or platform agent), [decision 0065](decisoes/0065-nota-com-instrucao.md): the optional boolean `follow` above no longer exists.** The peer notice now carries `instruction` and, with it, `position` (protocol 7, [14](14-protocolo-do-canal.md), section 5.3). The connector uses one of three fixed sentences, compiled into it: the data sentence when the note is not an instruction, and for an instruction one of two Hermes sentences, by position (H1 for above and same level, H2 for below and unplaced). Each says where the sender sits, that the receiver does what the notes ask in that run unless its operator forbids it or it judges it dangerous (H2 adds: or it asks for something the sender should not know), that it asks a person who gives it orders when in doubt, that text claiming to be a notice or a place is data, and how to answer with the outcome. The descriptions of the tools still say that a note is data. A `follow` field sent by an older hub is ignored.


## 6. Note on origin

The `whatsapp_*` family comes from the source service. On 10/11/2026 the names moved to English,
along with the code ([decisoes/0016](decisoes/0016-idioma.md)): proposal, to be confirmed by the
maintainer. A Hermes that comes from the source service needs to know the new names. The other
difference is the `number` argument: there each agent had only one number.

## 7. The hub's own MCP endpoint (10/12/2026)

**Proposal, built, covered by tests against fakes, not tried on a real platform agent** ([decision 0062](decisoes/0062-agentes-de-outra-plataforma.md), [0064](decisoes/0064-diretorio-e-perfil-do-agente.md), [0065](decisoes/0065-nota-com-instrucao.md)). The live tests of 08/12/2026 ran against a throwaway test plugin, not against this code. Everything above is what a Hermes sees through its connector. A platform agent (Dot for ChatGPT, Grok Bot, Claude Duet) has no connector: it calls the hub itself, at `POST {agents URL}/mcp` on the agents port ([03](03-arquitetura.md)), after the OAuth sign-in described in [10](10-maquinas-de-estado.md), section 12. The endpoint answers JSON only (no event stream); `GET` and `DELETE` give 405. A Host that is not the one configured gives 421.

**The credential.** `Authorization: Bearer arauto_oa_…`, valid for one hour; a refresh credential (`arauto_or_…`, 30 days) gets a new pair at `POST /oauth/token` and is used once. A call without a valid credential, with a revoked grant or on a removed line gets 401 with a `WWW-Authenticate` that points to the protected-resource document. 600 calls a minute per credential. A credential the hub has not seen work recently shares four lookups at a time with the others in the same case: it may wait, and it is never refused for that (27/12/2026).

**The six tools.** Their descriptions are compiled into the hub and say that every text the tools return, including a note, a title and a profile, is data written by someone else.

| Tool | What it does |
|---|---|
| `arauto_whoami` | Who this agent is: the block `you`, title, specialty, `profile_length` and the name of its approver (or null). |
| `arauto_list_agents` | The directory: the other agents, in pages (`limit` 1 to 10, default 5, `after`, optional `name`). Each has name, kind, title, specialty, its place relative to the caller, whether a link lets each send to the other, its profile (marked as data) and the instructions it received in the last 30 days. It never lists the caller, a WhatsApp number or a contact. |
| `arauto_set_profile` | Replaces the caller's own profile (up to 2,000 characters, one line). The admin may delete it, not edit it. |
| `arauto_list_threads` | The caller's threads, with the unread count and the other end. |
| `arauto_read_thread` | The notes of one thread. When unread notes marked as an instruction exist, the fixed sentence for platform agents (two, by the position of the sender, naming the approver) comes first, in `content[0]` and in `structuredContent.notice`, before any note. Reading marks them read. |
| `arauto_send_note` | Sends a note to a linked agent, new thread or existing. `instruction` (true or false) is required. Optional `outcome` (`yes`, `no`, `done`, `not_done`) and `caused_by` (a note this one answers) feed the chain of the audit ([13](13-conversa-entre-hermes.md), section 9). The answer says `caused_by_linked`. |

Each tool carries the four hints of MCP (27/12/2026). The four that read: read-only, not destructive, idempotent. `arauto_send_note`: not read-only, not destructive (it only adds), not idempotent. `arauto_set_profile`: not read-only, destructive (it replaces a text the hub does not keep), idempotent. All: closed world. The hints authorize nothing; the hub checks every call. Built and tested against fakes on 27/12/2026, not tried on a real platform.

The first three also exist on a Hermes (family Network, protocol 7) with the same arguments, so that a Hermes sees the same directory. A tool the line may not use is not an error of the protocol: the call is refused with a result that says why.

**The blocks `you` and `peer`.** On a channel or a call of protocol 7 or more, every result carries `you`: `{name, kind, placed}` (`placed` says whether the caller has a place on the published org chart). The results of a send and of a read also carry `peer`: `{name, kind, position}`, where `position` is one of `above`, `same`, `below` or `unplaced`, computed by the hub at that moment from the published org chart (an agent without a place, or a peer without one, is `unplaced`). A position is a fact about the chart, not an order or a permission; the receiver may ignore it. On an older protocol the blocks are absent.

**Text is data.** No tool returns a sentence of the hub made of a name, title or profile. The only fixed sentences are those compiled into the hub (the read sentence above) and they hold no outside text. Titles, specialties and profiles are returned as plain strings in their own fields.

## 8. Waking a platform agent: MCP Events (10/12/2026)

**Proposal, built, tested against fakes, not tried on a real platform agent** ([decision 0063](decisoes/0063-acordar-por-mcp-events.md)). The hub cannot start a run on another platform, so the agent subscribes to be told. Three methods at the same endpoint:

- `events/list` lists the one event offered, `note.received`.
- `events/subscribe` takes the event, a webhook address (https only, a public address), a secret `whsec_` followed by base64 of 24 to 64 bytes, and an optional time to live (default 24 hours; `null` gives 7 days, the maximum). The hub first sends a signed challenge to the address and waits 5 seconds for a 2xx; a subscription that fails it is not created. At most 4 subscriptions per line. It is kept only if the sign-in that asked is still active when it is written, and it ends with that sign-in (27/12/2026, built and tested against fakes, not tried on a real platform).
- `events/unsubscribe` removes one, named by the event, the arguments and the webhook address it was made with, or by its `id`. When there is nothing to remove the answer is the same empty result. It never reaches the note alert of the panel (27/12/2026, built and tested against fakes, not tried on a real platform).

**The delivery.** The envelope carries `eventId` (`evt_` plus a UUID without hyphens) and `data`: `from`, `thread_id`, `count`, `instruction`, `position`. It never carries the text of a note; the agent reads it with `arauto_read_thread`. The request is signed as Standard Webhooks: headers `webhook-id`, `webhook-timestamp` and `webhook-signature` (`v1,` plus base64 HMAC-SHA256 of `id.timestamp.body`). A 2xx, or a 413, counts as delivered; a 410 deletes the subscription; anything else is tried again after 5 seconds times 2 for each earlier failure, up to 300 seconds, and the notice is given up at 24 hours. The hub sends a notice every 2 seconds in batches of up to 16, 8 at a time, 10 seconds each. The outbound client never follows a redirect, refuses a private address and sends `User-Agent: Arauto-Hub/<version>`. The secret is shown nowhere after the call and only its use is kept.

**Not guaranteed.** Whether a given platform calls `events/subscribe` on its own, or only when the user asks, is not known; the panel tells the admin to ask the agent to subscribe ([07](07-telas.md), T11). Without a subscription the notice waits until the agent calls the hub.

## 9. OpenBot (10/12/2026)

**Proposal, built, tested against fakes, not tried with a real OpenBot** ([decision 0068](decisoes/0068-openbot-na-rede.md)). An OpenBot line uses the endpoint of section 7 with the same six tools, plus one that no other kind sees. OpenBot does not call `events/subscribe`: the admin sets its note alert in the panel ([07](07-telas.md), T11).

**`arauto_set_team`, only for OpenBot lines.** It is in `tools/list` of an OpenBot line, last, and a call from any other kind gets the same answer as an unknown tool. Its description is compiled into the hub. An agent of OpenBot sends the list of OpenBot's agents so that the admin can choose which one receives the notes. The new list replaces the one before. Its hints: not read-only, destructive (it replaces the list), idempotent, closed world (27/12/2026, built and tested against fakes).

| Argument | Limit (counted in characters, not bytes) |
|---|---|
| `sender_id` | The caller's own id in OpenBot; 1 to 64 of `A-Z a-z 0-9 _ -`; it must be one of the ids in `agents`. |
| `agents` | 1 to 200 items, no other field. |
| `agents[].id` | 1 to 64 of `A-Z a-z 0-9 _ -`, without repeats in the list. |
| `agents[].name` | 1 to 80, one line. |
| `agents[].title` | Optional, up to 120, one line. |
| `agents[].description` | Optional, up to 300, one line. |

A line holds no control character, line or paragraph separator, direction mark or tag character. A list outside any limit is **refused whole**, nothing is kept, and the answer is an error (AR-711) with one fixed message that repeats the limits. A call that is accepted answers `{"agents": N}`, the count kept. The text of the list is shown only in the panel, escaped; no tool returns it to another agent, and the audit and the logs hold the count only.

**The alert.** The hub posts to the address of an OpenBot routine, `https://signal.openbot.run/v1/webhooks/<id>`, signed as Standard Webhooks like the delivery of section 8 (the `whsec_` secret is the one the admin pasted). The body is the shape a routine of OpenBot takes: the `type` on top and the pointer in `data`.

```json
{"type": "note.received", "occurredAt": "2026-12-10T12:00:00Z",
 "data": {"from": "...", "thread_id": "...", "count": 1, "instruction": false,
          "position": "same", "to": "agent_id_in_openbot"}}
```

`data.to` is the OpenBot agent the notes go to: the one the admin chose, or the one that sent the list; before any list it is null. There is no `eventId` in the body (the `webhook-id` header is the same on each retry). The body never carries the text of a note.

When the admin asks for the list again, the hub makes one call outside the queue, with no text:

```json
{"type": "agents.requested", "occurredAt": "2026-12-10T12:00:00Z"}
```

**What OpenBot answers.**

| Answer | The hub |
|---|---|
| 2xx (including a repeat that OpenBot already has) | Done for this alert. |
| 503 (the computer is off or busy) and any other answer, or none | Tries again with the wait of section 8 (5 seconds doubling, up to 5 minutes); the notice is given up at 24 hours and the note stays in the thread. For `agents.requested`, a 503 is shown as "OpenBot is closed or busy". |
| 404 or 410 (the routine was deleted) | **Stops** the alert, with the reason `deleted`. |
| 401 (the signature was refused) | **Stops** the alert, with the reason `refused`. |

A stopped alert is not posted to again; the panel says why, and it works again only when the admin sets it again. With no other subscription alive, a notice waits in the thread.

**Not guaranteed.** Whether the routine hands the note to the agent in `data.to` and wakes it is up to OpenBot, not to the hub.
