# 0060 — Approved replies mode of the connector

**Status:** proposal, built · **Date:** 05/12/2026. Asked by the maintainer: a Hermes that serves the public on an official number, says it is a virtual assistant, sends only replies he approved and hands the chat to him when the contact asks. The design was proposed by his assistant and approved by him as part of the plan; the wording of this file was not reviewed by him word for word. **Built on 05/12/2026 and covered by automatic tests against a fake hub and a fake Hermes; not tried on a real Hermes, a real number or Meta.** No connector version is claimed for it.

## Why it exists

A Hermes that answers the public writes free text. Instructions alone do not stop a model from changing a word, or a message from the public from talking it into writing something else. The maintainer wants, on one Hermes, that only texts he approved leave, and a way to pass the chat to a person.

[0004](0004-o-hub-so-isola.md) keeps conduct out of the hub: the hub does not filter, answer on its own or approve a send. So the rule lives on the side of the Hermes, in the connector, which belongs to whoever installs that Hermes. Nothing in the hub or in the channel protocol changes: the connector calls only tools the hub already knows.

## Decision

1. **Off by default, per Hermes.** The mode exists only when the connector's folder holds the file `approved-replies.json`, written by whoever installs the Hermes. The hub never sends it, reads it or knows it exists. Without the file, nothing changes. The file is read once, when the connector starts: an edit applies after the connector restarts, and until every copy of it restarted, what the leader read decides.
2. **The file.** Strict JSON, read with a ceiling of 64 KiB, with these fields:
   - `version`: 1.
   - `number`: the alias of the one number the Hermes answers on.
   - `replies`: 1 to 100 items, each with an `id` (`R` plus 1 to 3 digits, unique) and a `text` (1 to 1,000 characters, and one the hub accepts in a send).
   - `hand_over_reply` and `goodbye_reply`: identifiers from `replies`.
   - `owner`: `chat`, the identifier (a UUID) of the owner's chat on that number, as a listing gives it; `template`, the name of the owner's notice template; and `language`, its language.
   - `silence_days`: 1 to 30, default 7.

   A file that cannot be read, is above the ceiling or is out of format is **not valid**: the mode fails closed (item 4). Nothing of the file's content goes to a log, an error or the hub, other than the text inside the send itself.
3. **What the Hermes sees.** With the file valid, the connector lists three tools of its own, compiled into it with fixed descriptions: `whatsapp_list_approved_replies` (the list, and which identifiers are the hand-over reply and the goodbye reply), `whatsapp_send_approved_reply` (`chat`, `reply`: the connector sends the exact text of that identifier through `whatsapp_send_text`) and `whatsapp_hand_over` (`chat`). Sending the reply that the file names as the hand-over reply through `whatsapp_send_approved_reply` runs the hand-over, the same as `whatsapp_hand_over`. The three names never reach the hub. With the mode off or the file not valid, a call to one of them is refused. They are listed only once the hub released `whatsapp_send_text`; before that a call is refused with AR-701.
4. **What the Hermes does not get.** The mode covers the whole Hermes, on every number it has, which is stricter than "the file's number". It hides from the list, and refuses at call time, even if the Hermes kept an older list:
   - every free WhatsApp send and modify tool: `whatsapp_send_text`, `whatsapp_send_file`, `whatsapp_send_template`, `whatsapp_forward`, `whatsapp_react`, `whatsapp_edit_message`, `whatsapp_delete_message`, `whatsapp_download_media` and `whatsapp_media_link`;
   - `hermes_send_message`, and any tool of the catalog that would make another Hermes, or the hub, deliver text this Hermes wrote; today `hermes_send_message` is the only one. The text would leave through a door the mode does not govern. The tools that only list and read notes stay.

   Such a call is refused with AR-701. Reading, `whatsapp_mark_read`, `whatsapp_set_typing`, `whatsapp_check_number` and `whatsapp_list_templates` stay. With a file that is not valid, every tool of the send and modify families goes too (marking as read and typing included), and the three tools of the mode are not listed. `arauto_status` says which of the two cases it is, with a fixed sentence and no content (the sentences are in [11](../11-conector.md), section 8).

   The Hermes of the assistant serves only its own number: approved replies and the hand-over go only through the file's number, and a chat of another number gets AR-705, as a chat outside the scope.
5. **The hand-over, in this order.**
   1. The hand-over reply goes to the chat. If it fails, nothing else happens and no silence starts, so the Hermes may try again.
   2. The silence of the chat starts.
   3. The owner's template goes to the owner's chat with one value: the contact's telephone digits, as the hub's reading of the chat gives it (never the profile name). When the hub gives no telephone, the value is the chat identifier and the answer says `contact_telephone_sent: false`. The connector calls `whatsapp_send_text`, `whatsapp_read_chat` and `whatsapp_send_template`, which the hub already knows and judges as always (send verb, scope and the ceiling of [0020](0020-teto-de-envio.md)).

   If the template fails, the silence stays and the answer says `owner_notified: false`, with the sentence of the error: the contact was already told that a person will answer.
6. **Silence.** A chat handed over, or a chat where the Hermes sent the goodbye reply to a "no", is silent until `silence_days` after its last message. A notice of that chat of the file's number wakes nothing and is confirmed to the hub as handled, and each such notice moves the end of the silence to `silence_days` after it. A send to a silent chat is refused with AR-705, as for a chat outside the scope; so is a call whose chat is the owner's (`owner.chat`), before anything is sent. The calls that send to one chat run one at a time in the leader, so a second call sees the silence the first one started. A message that arrives during the silence never wakes the Hermes later. Nothing ends a silence early except editing the file by hand.
   - The record is `silence.json` in the connector's folder: only the opaque chat identifier and times, written durably, never a text. It is erased by `leave`.
   - It **fails closed**. If `silence.json` is corrupt, in another version, above its ceiling (2 MiB), holds an item out of format or cannot be read, every approved reply and every hand-over is refused with AR-701 before anything is sent, the file is left as it is, and `arauto_status` says so (`approved_replies` is `silence_unreadable`). A notice of the file's number is then not swallowed: it wakes the Hermes, whose sends are all refused.
   - **Cap of 10,000 chats**, after the chats whose silence ended are dropped. Above it, a call that would start a silence (the hand-over and the goodbye reply) is refused with AR-709 before anything is sent. Only a silence that ended is ever dropped.
7. **The sentence of the notice.** In the mode, the fixed sentence of a WhatsApp notice of the file's number that is not an order says to read the chat and answer with `whatsapp_send_approved_reply` or `whatsapp_hand_over`, never with free text. The line of [0054](0054-uma-sessao-do-hermes-por-contato.md) that says the run continues the conversation with that chat stays. An order notice ([0058](0058-numeros-que-recebem-ordens.md)) and a notice of another number keep their own sentence. With a file that is not valid, the wake sentence of a WhatsApp notice says that sends are off and that the Hermes must not try to answer. The sentences are in [11](../11-conector.md), section 8.
8. **Starting chats.** The mode does not grant or need "may start chats". The owner's chat exists because the owner wrote to the number once; the admin sets its line so that it does not wake the Hermes.

## What is not guaranteed

- The model still chooses which approved reply to send: a wrong but approved reply can go out.
- The file and the silence are as safe as the machine of the Hermes. Whoever can write in the connector's folder can change the texts or end a silence. A Hermes that has file or terminal tools and runs as the owner of that folder is one of those writers: the Hermes of the assistant must run without them.
- The owner's notice carries the contact's telephone to the owner's WhatsApp.
- A notice confirmed during the silence is lost for the Hermes; the owner reads that chat on WhatsApp.
- The step message of an order run ([0059](0059-passos-nas-conversas-de-ordens.md)) is text of the hub, not of the Hermes, and is outside what this mode governs.
- **Not tried live:** not on a real Hermes, a real number or Meta. The rehearsal on a real number is still to be done.

## Alternatives considered

- **Only instructions to the Hermes.** No code, but a model can change a word or be talked into free text.
- **The list in the hub, as a permission.** It would hold for any connector, but it is the approval of a send by the hub, which [0004](0004-o-hub-so-isola.md) refuses; reopening a decided decision needs the maintainer's request.
- **The hand-over through a screen of the panel.** Same number for the contact, but a new conversation screen, passkey session for each answer and more attack surface.
- **The mode only for the file's number.** The free tools are listed per Hermes, not per number, and a free door on another number would still let text through; the whole Hermes is the stricter and simpler rule.

## Consequences

Docs [03](../03-arquitetura.md), [05](../05-modelo-de-ameacas.md), [09](../09-contrato-mcp.md), [10](../10-maquinas-de-estado.md), [11](../11-conector.md) and [12](../12-roteiro.md); a note on [0004](0004-o-hub-so-isola.md) (the conduct stays on the Hermes side; nothing reopened). No migration, no protocol change and no change in the hub.
