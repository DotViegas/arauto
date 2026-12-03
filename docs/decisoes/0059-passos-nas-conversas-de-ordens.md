# 0059 — The steps of an order run are shown in the chat of the person who gave the order

**Status:** proposal · **Date:** 01/12/2026. Asked by the maintainer on 01/12/2026 ("ela está respondendo. vamos colocar como mais uma atualização a de ver as execuções dela como acontece quando fazemos a pareação do hermes? Como podemos fazer essa implementação?"). The name of the tool alone and one message that grows were proposed by the team and accepted by him; the dated changes of 0004, 0020 and 0049, the texts of docs/04 and principle 8 were approved by him word for word on 01/12/2026. Built and covered by automatic tests against a fake engine, a fake Hermes and a fake local API (fact, code). **Not tried on a real Hermes or a real WhatsApp.**

## Why it exists

On the Hermes's own channel the person who gives an order sees the tools as they run. On a number of the hub that takes orders ([0058](0058-numeros-que-recebem-ordens.md)) nothing is seen before the answer.

## Decision (proposal)

1. **Off by default, per number.** "Show steps" exists only on a number that takes orders, alone or besides public service. The panel (role window) and `arauto-hub admin number steps ALIAS [on|off]` use one admin function. Setting the number to `public` turns it off in the same write. The change is a security event (`number.steps_changed`). A restored hub refuses it until the restore is resolved.
2. **What a step is.** The start of a tool, as `⚙️ {tool}`. The name matches `^[A-Za-z0-9_-]{1,64}$`, checked in both programs; any other is `⚙️` alone. The same tool twice in a row is one line. Nothing for the end, an error, reasoning, text, an approval or a question. The connector leaves out, by exact name, `tool_search`, `tool_describe`, `tool_call`, `clarify`, `mcp__arauto__whatsapp_send_text`, `mcp__arauto__whatsapp_set_typing` and `mcp__arauto__whatsapp_mark_read`.
3. **Where it comes from.** Only for the run of an order notice, on a channel that agreed protocol 6 or more, the connector reads the identifier of the run in the answer of the `POST` and follows `GET .../{run_id}/events` on the same loopback address, with the same key. It reads the event, the run, the sequence and the tool; every other field is never stored, logged, put in an error or sent. Following never delays or changes the wake, its confirmation or the run.
4. **The channel.** A new message of the connector, `step` {`id` of the notice, `seq`, `tool`}. No number, chat, telephone, text, argument or result.
5. **The hub decides.** The session remembers, in memory only, the order notices it sent; a step of any other is dropped. Before every message or edit the hub judges again, on the current state, that the notice would still be an order, that the option is on and that writing in that chat is not refused ([0058](0058-numeros-que-recebem-ordens.md)). The chat is that of the notice, and the hub composes the text.
6. **One message that grows.** The lines of a run edit one message. A new one opens when there is none, at 30 lines, after the Hermes sent something in that chat, when the engine gave no identifier, and when an edit failed. A new message takes one of the 20 places ([0020](0020-teto-de-envio.md)), at most 10 in any 60 seconds for steps; edits are limited to one each 3 seconds per message and 20 in any 60 seconds per Hermes and number. A line that cannot leave in 60 seconds, or that waited when an answer left, is dropped. Nothing is retried.
7. **No loop, no reading.** While the option is on, a message of that number to a listed telephone that is itself a number of the hub wakes nobody there ([0049](0049-acordar-pelo-whatsapp-so-pelo-verbo.md)). A step is recorded in `sent_message` as `step`, and `whatsapp_read_chat` omits it.
8. **Interruption.** A lost channel, or a restart of the hub, the connector or the gateway, ends the steps of the runs in progress: nothing is repeated, the message stays, the run goes on. A connector of protocol 5 takes orders without steps.

## What is not guaranteed

- A step may be missing, and its absence says nothing about the run. A subagent or a background task has none.
- An Arauto server installed in the Hermes under another name is not recognized: its tools show as steps, by name, never by text.
- The names of tools are an open set. A compromised or misled Hermes can put 64 characters of that format in the chat of whoever gave it an order.
- The stream gives the connector arguments and text, where a secret may appear in clear. An intact connector takes only the name.
- Step messages stay in the person's WhatsApp. After the retention of `sent_message`, or when the engine gave no identifier, a reading shows one as sent outside Arauto.
- Steps and answers share the 20 places: answers always keep 10, and the 11th may meet AR-704.
- The stream was observed on Hermes v0.22.5 in a throwaway container with a scripted model; v0.23.0 was only read. Approvals, a gateway restart in the middle of a run, edits on the real engine and the look on a real WhatsApp were not tried.

## Alternatives considered

- **A detail of what the tool does.** It exists only in `preview`, where a made-up secret was seen in clear, and which for the sending tool is the answer itself. The name alone was proposed by the team and accepted by the maintainer.
- **One message per step,** inside or outside the ceiling. The chat fills, or the number may pass 20 sends a minute. The growing message was proposed by the team and accepted by the maintainer.
- **A fixed table of verbs and emoji.** The set of tools is open and follows the version of Hermes; the table would go stale.
- **The Hermes writes its own steps.** It spends its turns and depends on the model.
- **The connector names the chat.** A compromised connector would choose who reads.

## Consequences

Dated changes of [0004](0004-o-hub-so-isola.md), [0020](0020-teto-de-envio.md) and [0049](0049-acordar-pelo-whatsapp-so-pelo-verbo.md) (decided), principle 8 of the `CLAUDE.md`, a note on [0054](0054-uma-sessao-do-hermes-por-contato.md), docs [04](../04-seguranca-conexao.md) (C8 and section 6 item 25), 01, 03, 05, 06, 07, 08, 09, 10, 11, 14, 15 and the glossary. Migration 0030, protocol 6 and connector 0.5.0. [0018](0018-aviso-e-ponteiro.md) is not touched by the steps: the notice does not change.
