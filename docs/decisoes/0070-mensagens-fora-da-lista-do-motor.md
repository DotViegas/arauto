# 0070 — The messages the engine leaves out of its list are read by their identifiers

**Status:** proposal · **Date:** 22/12/2026. Asked by the maintainer, who approved the fix on
22/12/2026. Built and tested against a fake engine; not tried on a real number.

## Context

A Hermes reads a chat before it answers. On a number of WAHA the reading came only from the list of
messages of the engine, and that list leaves out messages a person sees in WhatsApp: a payment code or
a line of digits sent through Meta's API, a tap on a button of a template
([waha-fatos](../../referencia/waha-fatos.md), 22/12/2026). The Hermes could say that a code was
missing, or send it again. The engine tells the hub of each of them when it arrives, and gives each
one when asked by its identifier.

## Decision (proposal)

**1. A pointer, never the text.** When a message of one of those kinds arrives, the hub keeps its
identifier, sealed, the chat, as keyed digests, and the time (`unlisted_message`,
[06](../06-modelo-de-dados.md)). The text stays only in the engine. A pointer lives 30 days, like the
record of the messages sent.

**2. The reading asks for them.** `whatsapp_read_chat` puts them among the listed ones by their time and
asks the engine for the ones of the page, eight at a time and for eight seconds at most. A message is
one by who wrote it and by the identifier WhatsApp gave it: an engine that starts listing them shows
nothing twice. `limit`, `before`, `after`, `more` and `next_before` mean what they meant.

**3. One that does not come does not stop the reading.** It keeps its place, its `from_me` and its
`message_id`, with an empty `text` and `unreadable: true`; in a group its author is not said. One the
engine gives with neither a text nor a file, as a sticker with sound, is marked the same way.

**4. Nothing else changes.** The access is judged first, as before, and only the pointers of that chat of
that number are looked at. Who is woken does not change: the pointer is written apart from the notice,
and a failure to write it costs neither the message nor the notice. No chat is created and no hidden
identifier is linked for it. A number of the official engine reads its archive, as before.

**5. Identifiers with a hyphen.** Some companies' messages have one, and the hub refused them whole. It
reads them now, listed or not; they still wake nobody, as before.

## Consequences

- Only messages that arrive with this version running: there is no backfill.
- The time of WhatsApp is in whole seconds. Inside one second, a message left out goes as the newer.
- One whose event never reached the hub (the engine gave up resending while the hub was down) stays out:
  the catch-up reads the same list.
- The engine names a person by a telephone and by a hidden identifier, and it is asked for the other one
  when the message arrives, for two seconds at most. When it does not say, a chat the hub knows only by
  that other one does not show the message, and nothing marks it: only the log says so.
- One the engine cannot give any more shows as unreadable until its pointer is purged. A message its
  writer deleted for everyone goes when the engine tells the hub, and everything of a number goes when
  the admin erases its history. In a group, one the number deletes of somebody else, or the other way
  around, stays as unreadable.
- The copy in high definition of a photo or a video, which the list leaves out too, is not shown: the
  photo itself is listed.
- The database of this version is refused by the version before it (`docs/15-mvp.md`, section 2).
