# 08 — Permissions

**Status: proposal.** What a Hermes may do on each number.

## Summary

```
R  READ           see chats and messages, search, download a file
S  SEND           write, react, mark as read and whatever else creates new activity
M  MODIFY         edit and delete what already exists
W  BE WOKEN       the hub notifies Hermes when a message arrives
```

Three rules always apply:

1. **Connecting is not permitting.** Every Hermes is born with access to no number.
2. **Absence is denial.** What was not marked does not exist for Hermes.
3. **The hub is the one that decides**, on every call and on every notice. The connector decides
   nothing.

## 1. The four verbs

| Verb | Allows | Does not allow |
|---|---|---|
| **Read** | Listing chats, reading messages, searching, downloading a file, seeing group participants, seeing the public data of the contact, seeing the state of the number. | Marking as read. |
| **Send** | Text, file, reply, reaction, "typing", marking as read, forwarding and checking whether a telephone has WhatsApp. | Starting a chat with someone who never talked to the number, except with the option "may start chats". |
| **Modify** | Editing and deleting a message. | Profile, privacy and blocks of the account. |
| **Be woken** | The hub notifies Hermes when a message arrives in a chat of the scope. | The content of the message inside the notice. |

- Checking whether a telephone has WhatsApp stays in **send** because it asks WhatsApp about someone
  from outside the chats, and only makes sense for whoever is going to write.
- **Be woken** requires **read** on the same line. It is the only setting that decides whether a
  WhatsApp message may wake the Hermes; there is no switch of the Hermes besides it (16/11/2026,
  [decision 0049](decisoes/0049-acordar-pelo-whatsapp-so-pelo-verbo.md)).
- **May start chats** requires **send** and scope "all".
- There is no verb that lets a Hermes create, pair, restart, disconnect or remove a number. That
  belongs only to the admin, in the panel.

## 2. Scope and chat line

| Scope | Meaning |
|---|---|
| **All chats** | The verbs apply to every chat of the number, including the ones that come up. |
| **Only chosen chats** | Only the listed chats exist for that Hermes. |

A **chat line**, when it exists, replaces entirely the verbs of the number in that chat.
A chat line with the four verbs off is equivalent to blocking.

To really isolate, prefer "only chosen chats". An allow list fails closed:
what is not in it does not exist. A restrictive chat line under "all" fails open if the
identifier of the chat changes in the engine.

## 3. Decision rule

Applied in the hub, in this order:

1. The device of the Hermes is not active (pending, approved, suspended, in quarantine, expired,
   revoked) or the connector is incompatible: **deny**.
2. There is no access between the Hermes and the number: **deny**.
3. There is a line for the chat: its verbs apply, and only they.
4. There is no line for the chat: with scope "all", the verbs of the number apply; with scope "list",
   **deny**.
5. Sending to a chat that does not exist yet: requires scope "all", **send** and "may start
   chats".
6. The call depends on the engine (send, modify, check a telephone, download a file that is not
   stored) and the number is unavailable or the engine is down: **error**. Reading what is already
   in the message archive does not depend on the engine.
7. The call writes (send or modify) in the chat where a Hermes takes orders on WhatsApp, as the
   admin recorded it: **deny**, for every Hermes, the one that takes the orders included. It comes
   after the scope and line check of rules 3 and 4, so a chat outside the scope keeps its answer.
   (17/11/2026, [decision 0051](decisoes/0051-quem-da-ordens-a-um-hermes-no-whatsapp.md), proposal, built and tested against a fake engine; not tried on a real
   Hermes.) What is protected is a chat: the one between the telephone a Hermes's own WhatsApp runs
   on and a telephone that gives it orders or, in `self-chat` mode, the chat of that account with
   itself. It applies when one end is a number of the hub, on the number of either end. Refused:
   `send_text`, `send_file` and `forward` into it (by hub identifier or by telephone, in both
   Brazilian forms, existing or not; for a telephone before the send-limit place is spent),
   `mark_read`, `set_typing`, and `react`, `edit_message`, `delete_message` on a message of it. Not
   refused: reading, `check_number`, `forward` from it, being woken, every other chat of the number.
   A chat the engine names only by a hidden identifier (`@lid`), on a number that has a recorded
   counterpart: the hub asks the engine for the telephone of that identifier and matches it; if the
   engine does not answer, the write in that chat alone is refused. No access line is created and
   nothing is granted or refused at grant time. Only what the admin recorded is refused; see
   the cautions in section 6.
   Change of 01/12/2026 (proposal; built, tested against fakes, not tried on a real Hermes): "being woken" is no longer in that list for the Hermes of the
   record, which Arauto does not wake in that chat (section 4); other Hermes are not affected. The
   same refusal of writing also holds, for every Hermes, in the chat between a number of the hub
   that is on the list of a number that takes orders and that number; between two numbers that take
   orders and list each other, on both sides ([decision 0058](decisoes/0058-numeros-que-recebem-ordens.md)).

The change applies on the next call. A notice that is already in the queue is evaluated again on
delivery and discarded if the access was removed.

**An order number (01/12/2026, [decision 0058](decisoes/0058-numeros-que-recebem-ordens.md), proposal; built, covered by tests against a fake engine and a fake Hermes, not tried on a real Hermes).** A number whose role is `orders` belongs to one Hermes for its accesses. A grant on it is refused for every other Hermes ("This number takes orders for another Hermes: only that Hermes can have access to it. Set it to Public service first. Nothing was saved."); the role itself is refused while another Hermes has an access, or while the Hermes of the number lacks read, send or be woken there; and a call by any other Hermes on that number finds no access: it is rule 2, answered AR-701, as for a number it has nothing to do with. For the Hermes of the number, rules 3 to 7 apply as always. The accesses of a number are read, for a Hermes that is not the one of the number, as if they did not exist. Only an admin sets the role (panel or `arauto-hub admin number role`), `orders` only on a WAHA number, and the same refusals apply to both. Orders alone was tried on 01/12/2026, in real use, on one real Hermes and a real WhatsApp; both uses and the steps were tested only against fakes. Change of 01/12/2026 (proposal; built, tested against fakes, not tried on a real Hermes): the same holds for a number with both uses (`both`). A second access on a public number must be removed before it can take that role.

### What Hermes sees in each case

| Situation | Answer |
|---|---|
| Device in quarantine, revoked or suspended; incompatible connector | AR-501, AR-502, AR-506 or AR-401 |
| There is no access to the number, or the verb is missing on the number | AR-701 |
| The chat is outside the scope, or the line of the chat does not have the verb | AR-705, the same answer as for a chat that does not exist |
| A write in a chat, or to a telephone, where a Hermes takes orders on WhatsApp (rule 7) | AR-705; AR-712 for a message of that chat. Every Hermes but one is not told why: the answer is the one of a chat that does not exist or of a message that cannot be changed (17/11/2026, [decision 0051](decisoes/0051-quem-da-ordens-a-um-hermes-no-whatsapp.md)). The Hermes whose own command channel it is, as the admin recorded it, gets AR-714 on a connector of protocol version 2 (18/11/2026, proposal) |
| A call on a number that takes orders by a Hermes that is not the one the number takes orders for (01/12/2026, [decision 0058](decisoes/0058-numeros-que-recebem-ordens.md)) | AR-701, the same answer as for a number with no access |
| Number disconnected or in "number swapped", on a call that depends on the engine | AR-702 |
| An official number (section 8): a tool Meta has no equivalent of | AR-716 (protocol 4; AR-711 below it) |
| An official number: free text to a contact who has not written in 24 hours | AR-717 (protocol 4; AR-705 below it) |
| An official number: restricted by WhatsApp; keys refused, a payment problem or not registered | AR-722 (AR-702 below protocol 4); AR-702 |
| Engine down, on a call that depends on the engine | AR-703 |
| Send ceiling reached | AR-704 |
| In the conversation between Hermes: note ceiling reached; no peer with that name; thread not found | AR-706, AR-707, AR-708 ([13](13-conversa-entre-hermes.md)) |

Hermes gets to know that it does not have a verb on a number. It does not get to know that there is
a chat outside its scope.

## 4. Being woken

The notice is a pointer, with a fixed sentence ([03-arquitetura.md](03-arquitetura.md), section 7).
What Hermes does on waking is defined by the instructions of Hermes itself, not by the hub.

| Delivery rule | Value |
|---|---|
| Guarantee | At least once, with confirmation from the connector. A repeated notice is discarded by the connector. |
| Queue while Hermes is away | 24 hours or 1,000 notices. Past 1,000, the oldest expires. |
| Grouping | One pending notice per chat: what arrives later adds to the quantity. After a delivered notice, the next one of the same chat only leaves in 10 seconds. |
| Connector ceiling | 30 wakes per minute and 300 per hour, adding up the types. Above that the connector refuses, and the hub tries again in 5 minutes. |
| Message from the number itself | It wakes nobody. It avoids a loop. |
| A line of kind OpenClaw (27/12/2026) | No message of WhatsApp wakes it, whatever its access says. Notes from other agents are not affected. Built and tested against fakes. |
| A message of a number that shows steps, on the listed number (01/12/2026, proposal) | While a number shows the steps, a message it sends to a listed telephone that is itself a number of the hub wakes nobody there. |

**On an order number (01/12/2026, [decision 0058](decisoes/0058-numeros-que-recebem-ordens.md), proposal, built; not tried on a real Hermes), the verb "be woken" alone does not wake.** The notice is created at intake only for the number's Hermes and for a contact chat. At delivery the hub judges again, against the current state: the number is of WAHA and its role is `orders`, the notice is for the number's Hermes, the telephone of the chat (or the one the engine gives for a hidden identifier) is on the list, the Hermes has read, send and be woken, and the channel agreed protocol 5 or more. A chat known only by a hidden identifier is asked once of the engine; with no answer the notice is discarded. Anything else is discarded and nobody is woken, with no automatic reply: a group, a telephone not on the list, a hidden chat the engine does not answer, and a Hermes on a connector below protocol 5 (that notice stays pending until the connector is newer or the notice expires, and the panel shows S3). Each refusal writes `whatsapp.order_refused` with a reason (`not_listed`, `hidden`, `group`, `old_connector`, `official`) and no telephone or content, at most once per Hermes, number and chat per hour. The audit of a group (`group`) is written at intake, under the same limit, and no notice is created for it (architect's ruling of 01/12/2026). The hidden identifier is asked of the engine once, with no retry (architect, 01/12/2026). Removing a telephone or changing the role applies to the next delivery; a run already started finishes. The message stays readable as data by the Hermes of the number, as the access allows. Orders alone was tried on 01/12/2026, in real use, on one real Hermes and a real WhatsApp; both uses and the steps were tested only against fakes.

Change of 01/12/2026 (proposal; built, tested against fakes, not tried on a real Hermes) ([decision 0049](decisoes/0049-acordar-pelo-whatsapp-so-pelo-verbo.md), change of 01/12/2026). The paragraph above holds for the role `orders`. All of it is judged on one reading of the current state, after the last answer of the engine.

| Where | Message | Result |
|---|---|---|
| A chat that the record of a Hermes makes its command channel | From the recorded person | That Hermes is not woken. Other Hermes wake as their access says. |
| The same | Telephone not told by WhatsApp | Wakes as data. |
| Both uses | From a listed telephone, in its own chat | An order. With a connector below protocol 5 it is held, never sent as data; without read, send or be woken it wakes nobody. |
| Both uses | Any other, a group included, or a telephone not known | Data, by the verb, as on a public number. |
| Both uses, its Hermes removed | Any | Nobody. |

If the engine fails, the notice is tried again five times and is then treated as of an unknown telephone. Two telephones are one person only when their canonical form ([0054](decisoes/0054-uma-sessao-do-hermes-por-contato.md)) is the same; when a chat has identifiers that may be of different people, its messages are not orders. An order comes from a person: a message Arauto knows a Hermes sent, or one from the telephone of a number of the hub, in any form Arauto matches, up to two minutes after that telephone was listed, wakes nobody on either role, and neither does a notice that also holds such a message (`not_listed`); the messages stay readable. In a chat where writing is refused for that reason (section 3, rule 7), no step is sent either.

Since 24/11/2026 ([decision 0054](decisoes/0054-uma-sessao-do-hermes-por-contato.md), proposal, being built), the wake of a WhatsApp chat names the Hermes session of that contact: the notice carries the key and the connector sends it as the body `session_id`, so each run continues the earlier turns of that contact. This changes no check of permission. For the Hermes that takes orders in a chat ([0051](decisoes/0051-quem-da-ordens-a-um-hermes-no-whatsapp.md)), the admin keeps "be woken" off there, with a line of the chat; the hub has no rule that does it (C7). Change of 01/12/2026 (proposal; built, tested against fakes, not tried on a real Hermes), decision 0049: the hub now has that rule; the admin no longer needs to turn "be woken" off there.

The notice of a note between Hermes follows the same rules, with the ceilings of
[13-conversa-entre-hermes.md](13-conversa-entre-hermes.md), section 6.

The wake mark of the link is enough ([decision 0045](decisoes/0045-a-marca-da-ligacao-basta-para-acordar.md), 15/11/2026). The follow mark (proposal, [decision 0050](decisoes/0050-etapa-b-marca-de-seguir.md), built, not tried on a real Hermes) is read when the notice leaves and only changes which fixed sentence the connector shows; the access checks on every call are unchanged. **Change of 10/12/2026 (proposal; built, tested against fakes, not tried on a real platform agent):** the follow mark is gone ([decision 0065](decisoes/0065-nota-com-instrucao.md)). The notice now says whether the note is marked as an instruction by its sender and where the sender sits on the org chart; this only picks one of the fixed sentences and checks no access.

A WhatsApp message wakes a Hermes when the verb "be woken" holds for the chat: on the access of the
number, or on the line of the chat when the chat has its own rule. Nothing else about the Hermes is
consulted; the other conditions stay (the kind of chat, the state of the number, an active device, the
notice limits). There is no switch of the Hermes and no command `arauto-hub admin wake`: to stop
waking by WhatsApp, turn "be woken" off on each access of the Hermes, or revoke it (16/11/2026,
[decision 0049](decisoes/0049-acordar-pelo-whatsapp-so-pelo-verbo.md); it replaces the switch "Woken by
WhatsApp" of decision 0045). In the access editor, turning the verb off also turns it off in the chats of
that access that have their own rule. A waiting WhatsApp notice is discarded when the verb or the access
is gone, or the number is not connected. Without the key of Hermes's local API
([11-conector.md](11-conector.md), section 6) no notice of either kind wakes it.

## 5. What the hub does not decide

- Filtering by content, word, time of day or type of contact.
- Choosing which Hermes answers.
- Answering by itself.
- Holding a message for approval.
- Giving any weight to the level of a Hermes or to the kind of a link: they decide nothing in the hub ([decision 0043](decisoes/0043-organograma-e-niveis.md), stage A, proposal). The level decides only where the admin may set the follow mark, at publish; at the time of a note the hub reads only the mark ([decision 0050](decisoes/0050-etapa-b-marca-de-seguir.md), proposal, built, not tried on a real Hermes). The mark gives the sender nothing in the hub: no access, no link, no number. Change of 10/12/2026: the mark was removed; the level and the place are now only shown to the receiver as a position (above, same level, below, unplaced), computed at delivery, and still give the sender nothing in the hub.

When two Hermes can send or be woken in the same chats, the panel **warns and does not
prevent**.

One exception, asked by the maintainer (17/11/2026, [decision 0051](decisoes/0051-quem-da-ordens-a-um-hermes-no-whatsapp.md), proposal; the text was not approved word for word):
the hub **prevents** every Hermes from writing in the chat where a Hermes takes orders on WhatsApp, when
one end of it is a number of the hub and the admin recorded it. It applies decision 0005: an order never
comes through Arauto. Reading that chat follows the accesses.

## 6. Two cautions that are not permission

**The tools appear on all of Hermes's conversation platforms.** Whoever manages to give orders to
Hermes, through any conversation platform of its own, manages to use the granted numbers. Restricting
tools by conversation platform is configuration of Hermes, not of the hub. The panel says so on the
card of each Hermes.

**A number that is also a command channel.** If a number paired in the engine is in the list of those
who give orders to some Hermes, a Hermes with **send** on that number manages to write in the command
channel of the other. The hub does not know these lists on its own.

(17/11/2026, [decision 0051](decisoes/0051-quem-da-ordens-a-um-hermes-no-whatsapp.md), proposal.) The "command" mark of a number and its alert are gone: the mark did
not say whether a number gives orders or takes them. The admin records, per Hermes, the telephone its
own WhatsApp runs on and who gives it orders there, with `arauto-hub admin hermes whatsapp NAME`;
the hub then refuses every Hermes writing in that chat (section 3, rule 7). Reading it follows the
accesses. **Not guaranteed:** a command channel nobody recorded is open to writing; the hub cannot
know it. While nothing is recorded for a Hermes, the command prints a warning, and `number list`
ends with a line while no Hermes protects any chat. The panel shows and sets it since part B (built and tested against a fake engine, **not tried in a browser**): the line action "Who gives it orders" of the Hermes tab opens a window with the same record, where the numbers of the hub are chosen by alias and only other telephones are typed (option B, 18/11/2026); the fixed risk sentence is always in it, and a save that leaves nothing protected or unprotects a chat asks first, names those chats, and saves nothing before the answer (screens T1 and T4, [07](07-telas.md)). The number tags and the "Orders" action of the numbers tab lead to the same window. What the panel writes is what the command writes, with the same audit. The telephone a Hermes's own WhatsApp runs on cannot also be in its list of telephones that give it orders, in the command and in the panel (18/11/2026): that chat is the self-chat mode. The risk window for a telephone a connector reported (part E) does not exist. (18/11/2026, proposal, R3.) The admin may record that a Hermes's orders come from outside WhatsApp (`--orders-outside-whatsapp`, or the panel option): it refuses nothing, and it silences the warning of the command, the closing line of `number list` and the risk window of the panel on a save from nothing. **Not guaranteed:** the hub cannot check it.

## 7. Send ceiling

The hub has a technical send ceiling per Hermes and per number, so that a loop of the LLM does not
lead to the blocking of the number ([decisoes/0020](decisoes/0020-teto-de-envio.md)). The value is
fixed in the first version: 20 sends per minute, as a starting point. Above it, the send is refused
with AR-704. It is isolation, like protecting one neighbor from another: the hub does not look at the
content or at the recipient.

Change of 01/12/2026 (proposal; built, tested against fakes, not tried on a real Hermes) ([decision 0020](decisoes/0020-teto-de-envio.md)): a new step message takes
one of the 20 places, and steps hold at most 10 of them in any 60 seconds; edits of a step message
have their own limit, one each 3 seconds per message and 20 in any 60 seconds per Hermes and number.
A step with no place is dropped.

## 8. Official numbers (29/11/2026)

**Proposal, built, covered by tests against a fake Meta, not tried on a real Meta account** ([decision 0057](decisoes/0057-a-api-oficial-do-whatsapp-como-segundo-motor.md)). What changes for a number of the official engine; every rule above applies to it in the same order.

- **Verbs.** Read, send and be woken apply. **Modify is not offered**: Meta has no edit or delete, and neither has the check of a telephone, forwarding or anything on groups, so those tools answer AR-716 on an official number. Templates need no new verb: `whatsapp_list_templates` and `whatsapp_send_template` belong to **send** ([09](09-contrato-mcp.md)). They are listed to any Hermes that has send on some number, because the grants the connector gets carry no engine kind; on a WAHA number they answer AR-716.
- **A chat that does not exist yet** (rule 5) is a telephone with no chat in the hub. Meta keeps no history that could say that the two ever talked, so a template or a text to such a telephone needs scope "all", **send** and "may start chats", as on WAHA.
- **Rules 6 and 7 hold.** Reading what is in the archive does not depend on Meta; a send does. The chat where a Hermes takes orders on WhatsApp ([0051](decisoes/0051-quem-da-ordens-a-um-hermes-no-whatsapp.md)) is refused for a template send as for any other write.
- **The 24-hour window is not decided by the hub.** It does not refuse a text outside the window, because it cannot see everything that opens one: Meta answers, and the hub maps the answer to AR-717. A chat shows `window_open_until` (the last message the contact sent, plus 24 hours), a hint and never a promise.
- **The send ceiling** ([0020](decisoes/0020-teto-de-envio.md)) is unchanged: 20 sends a minute per Hermes and number. It is isolation, not pacing. Meta's own limits (speed of the number, speed to one person) come back as AR-704 with a wait. The messaging limit of the business portfolio is shown to the admin and never enforced by the hub.
- **Who sees what.** Only the admin adds, moves, replaces the keys of, registers again or removes an official number, in the panel or by command, confirmed as for WAHA (the alias typed for a move and for a removal). A Hermes never sees a key, an ID of Meta or a telephone beyond what a chat already shows.
- **The move of a number from WAHA** keeps the alias, every access and chat line, and each contact's Hermes session key. The move does not refuse for an order record: the ready check and the confirm window name each Hermes that is affected and how ("its own WhatsApp runs on this number" or "this number gives it orders"), and the confirmed move, after Meta registered the number, ends those WhatsApp command chats **in the same write**: a Hermes whose own WhatsApp runs on the number loses its whole record, and a Hermes that the number gave orders to loses only that telephone, with one audit line per Hermes (`hermes.whatsapp_orders_changed`, reason `number_moved`). "Go back" removes nothing. This is the maintainer's decision for the move ([0051](decisoes/0051-quem-da-ordens-a-um-hermes-no-whatsapp.md)); it was built on 29/11/2026 and covered by tests against a fake Meta. Groups and chats known only by a hidden identifier (`@lid`) have no counterpart on Meta: their rows stay and their access lines do nothing.
- **A contact Meta names only by a username** (a business-scoped user id, BSUID) has a chat of its own, `<bsuid>@bsuid`, that the hub accepts only from a signed Meta event. For the accesses it is a hidden contact, like `@lid`; a Hermes never sees the BSUID (`phone` is empty and `whatsapp_get_contact` gives only the profile name); and a write in such a chat that has a recorded 0051 counterpart fails closed. A first message to a BSUID is impossible: only a reply to a chat that exists.
- **Audit.** Adding, registering and moving a number are security events; replacing the keys, subscribing the app and the webhook verification already were ([06](06-modelo-de-dados.md), section 8). A template send is an ordinary call with the template's name; a failed delivery keeps its AR code on the message. No event holds a message text, a key, a PIN or a code.
- **Not guaranteed.** Nothing here was tried on a real Meta account or a real Hermes. Whether the 24-hour window starts closed for every contact after a move, and whether a message written during the move is lost, are not known.

## 9. Agents of other platforms (10/12/2026)

**Proposal, built, covered by tests against fakes, not tried on a real platform agent** ([decision 0062](decisoes/0062-agentes-de-outra-plataforma.md), [0063](decisoes/0063-acordar-por-mcp-events.md), [0064](decisoes/0064-diretorio-e-perfil-do-agente.md), [0065](decisoes/0065-nota-com-instrucao.md)). The live tests of 08/12/2026 with a ChatGPT agent and a Claude agent ran against a throwaway test plugin, not this code. An agent of another platform (kind Dot, Grok Bot or Claude Duet) signs in by OAuth to the hub's own MCP endpoint ([09](09-contrato-mcp.md), section 7) and is a line of the same table as a Hermes. The rules above apply to it in the same order; what is different:

- **What it may do.** Only the six tools of the hub's endpoint: say who it is, list the other agents (name, kind, title, specialty and profile), write its own profile, list its threads, read a thread and send a note to a linked agent. The send needs the same link, in the direction of the note, as for a Hermes ([13](13-conversa-entre-hermes.md), section 2); the ceilings of notes ([13](13-conversa-entre-hermes.md), section 6) hold. A note must say whether it is an instruction (the argument is required), and that is a statement of the sender, not a permission.
- **No WhatsApp.** A platform agent has no access to a number, a chat or a contact: it has no connector line, so every WhatsApp tool is simply not offered, and a grant for it cannot be made (`NotAConnectorLine`). There is no "Accesses" window for it.
- **The wake.** It is not woken by the hub. A notice of a note waits, and goes out to a subscription the agent made with MCP Events ([09](09-contrato-mcp.md), section 8), with no text. The wake mark of the link is still the condition, as for a Hermes.
- **The approver rule.** A platform agent may have one approver: a Hermes line, not deleted, that has a link with the agent in each direction. It is the Hermes that asks a person when the agent needs a yes. A line that is not a Hermes, a Hermes without both links, or one that was deleted is no approver: the hub treats the agent as having none, and the agent asks whoever sent the request. Only the admin sets or clears it, in the panel, as a security event (`hermes.approver_changed`). The approver gets no access to the agent, no read of its threads and no right to speak for it; the field only names whom the agent asks.
- **What the admin holds.** Creating the line, the sign-in (the admin approves each on the panel with a passkey session), the approver, the revoke and the removal. The admin cannot write the agent's profile; the admin can delete it.
- **What the agent holds.** Its own profile (2,000 characters, one line, data), and the directory it reads is limited to the other agents of the hub, with what each one wrote. The position the hub gives a note ("above", "same level", "below" or "unplaced") comes from the org chart and decides nothing.
- **Ending it.** Revoking the sign-in ends the grant and deletes the subscriptions at once; the next call is refused. Reusing a refresh credential also ends it, with a security alert ([05](05-modelo-de-ameacas.md), row 34). Removing the line deletes its links, its grant and its profile.
