# 0066 — The chain of requests in the audit

**Status:** proposal · **Date:** 07/12/2026. Asked by the maintainer on 07/12/2026. Requirements and plan approved by the maintainer on 07/12/2026; the text this decision puts in [04](../04-seguranca-conexao.md) approved by him word for word on 07/12/2026. No code; nothing tried.

## Asked by the maintainer (07/12/2026)

With the isolation kept as it is, the requests of other agents run with all the tools and the whole context ([0062](0062-agentes-de-outra-plataforma.md)). He named the barriers: the agent that serves the customer, the agent of the managers, and human approval when needed, and he knows that "as duas primeiras barreiras são julgamento do modelo, não uma trava." In return he asked: "o Hub registra a cadeia de quem pediu o quê, sem o texto, como a auditoria atual, para dar para auditar depois."

## Context

The audit of the hub records ids, flags and counts, never message content. Today it can say that a note passed from one Hermes to another; it cannot say that the note was written because of another note, or because of an order a person gave. With instructions that travel down and up through the chart ([0065](0065-nota-com-instrucao.md)), the chain of causes is what an admin needs afterwards.

## Decision (proposal)

**1. What each note records**, with no text: the note id, the thread, the sender, the recipient, `instruction`, `position`, the `outcome` of an answer, and `caused_by`.

**2. `caused_by`** is the note, or the notice of an order ([0058](0058-numeros-que-recebem-ordens.md)), that led the agent to write this one. It comes from an **optional parameter of `send_note`**, which the agent fills in. The hub **checks that the sender received** that note or notice. If it does not match, or the parameter is absent, the hub **records the note without the link**, and says so in the record. The hub does not refuse the note for that.

**3. No text.** Ids, names of agents, flags, the four fixed words of `position`, the four values of `outcome`, counts and times. Never the note, the profile, a title or a telephone. For an order of a person, only the id of the notice: not the telephone.

**4. Reading it.** The admin follows the chain from a note back through its causes in the audit. The panel and the command that show it are not designed here.

## What stays

- The audit grows only and holds no content.
- The hub does not read a note to build the chain and chooses nothing from it.
- Nothing is blocked or approved by the chain: it is a record.

## What is not guaranteed

- **The chain depends on what the agent declares.** An agent that leaves out `caused_by`, or declares another cause the hub also received, breaks or bends the chain. The check proves only that the sender received what it names, not that it acted because of it.
- **A cause outside Arauto is not seen**: a person's order through the agent's own channel, or a conversation on the platform.
- **Several causes for one note** cannot be written: one parameter names one.
- **A forged note** by an invaded hub has any chain the forger wants.
- The record shows who asked whom, not what was asked or what was done.
- Not tried.

## Alternatives considered and discarded

- Recording the text of the notes: the audit holds no content.
- The hub infers the cause by time and sender: it would invent links.
- Refusing a note whose `caused_by` does not match: it would make the parameter a condition, and break the hub's role of only isolating.
- A required parameter: an agent starting a chain on its own has no cause.

## Tests owed

- A note with a `caused_by` that the sender received is recorded with the link.
- An unknown, foreign or absent `caused_by` is recorded without the link, and the note is delivered.
- A canary in the text of a note, in a profile and in a telephone never appears in the audit record of the chain.
- The record carries only the listed fields.
- An answer carries its `outcome`; no other value is accepted.
- A chain of three notes can be followed from the last to the first.

## Consequences

When the code is built, these change with a dated note: [05](../05-modelo-de-ameacas.md), [06](../06-modelo-de-dados.md) (the audit fields), [07](../07-telas.md), [09](../09-contrato-mcp.md) (the new parameter), [11](../11-conector.md), [13](../13-conversa-entre-hermes.md), [14](../14-protocolo-do-canal.md), [15](../15-mvp.md) and the [glossary](../glossario.md). [04](../04-seguranca-conexao.md) (section 6) carries its text, approved by the maintainer word for word on 07/12/2026.
