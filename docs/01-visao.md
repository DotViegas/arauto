# 01 — Vision

**Status: planning.** This document describes what will be built; there is no code yet.

## Summary

```
HERMES'S OWN WHATSAPP CHANNEL              ARAUTO'S NUMBERS
is for talking TO the agent                are for the agent to WORK
whoever writes there gives orders          what arrives there is information, never an order
                                           read, send, modify and be woken, per chat
                                           the chats are archived in your hub
                                           one screen for all the agents
```

Arauto gives each Hermes agent controlled access to WhatsApp numbers, with a screen to connect
agents, pair numbers and say which agent accesses which number. It is free, and the code will be
open.

## Change of 07/12/2026 (draft)

*Draft of 07/12/2026: asked by the maintainer; not approved word for word; no code; nothing tried. Everything in this section is a proposal.*

The purpose of Arauto grows, in the maintainer's terms ([decisions 0062 to 0066](decisoes/README.md)):

- **One person, one agent.** "Cada pessoa da empresa (diretoria, gerentes) fala com um único agente, pelo seu canal." When a person needs something from another team, the agent finds who is responsible through Arauto's **directory**, asks that agent, and returns the result: **yes, no, done or not done**.
- **The agent a person already uses.** Arauto is also meant to connect an agent that a person already uses on another platform, without giving it up, to the other agents, to exchange tasks and knowledge. An agent on ChatGPT is the first case ([0062](decisoes/0062-agentes-de-outra-plataforma.md)). Such an agent is on the network like a Hermes: it appears in the directory, it has links, and it receives tasks as well as asks. The product does not limit who serves clients: such an agent may be linked to a Hermes that serves clients, or serve clients itself, and then clients' data can go to that platform.
- **Isolation as it is.** A request from another agent runs with all the tools and the whole context of the agent. The barriers are three and in layers: the agent that serves the customer, the agent of the managers, and a person's approval where needed. The first two are the model's judgement, not a lock; Arauto records the chain of who asked what, without the text ([0066](decisoes/0066-cadeia-de-pedidos-na-auditoria.md)).

## The problem

Hermes Agent already knows how to talk over WhatsApp: it is one of the platforms through which it
receives orders. That channel is for talking **to** the agent. It was not made for the agent to
**operate** WhatsApp numbers as a working tool, which asks for other things:

- separating order from information: what a contact writes cannot count as an order;
- permission per chat, including "read only";
- the chats kept in a place of your own, which the agent consults later;
- several numbers shared among several agents.

Whoever tries to solve this on their own ends up with a manual arrangement: a third-party WhatsApp
program, a fixed key pasted into the configuration of each agent, the pairing through the command
line, and all of it again for each new agent. With one agent, it is bearable. With dozens, it is not.

## The idea

**One screen.** The panel lists the connected Hermes and the WhatsApp numbers, and shows in a matrix
what each Hermes may do on each number.

**Connecting is copy and send.** You click "Connect Hermes", copy a short message and send it, as a
new message, in the command channel of your Hermes. The message points to an instruction page of the
hub. Hermes installs a small program, the connector, and answers with a verification code. You type
the code in the panel. (A command block stays as the fallback. This path was not tried on a real
Hermes yet.)

**The chats are archived.** Hermes does not need to answer every message that arrives. The chats of
the numbers are kept in your hub, as in a WhatsApp Web of its own: when someone asks for something
that depends on WhatsApp, it opens, reads what is there and acts. Waking Hermes when a message
arrives is one more permission, given per number and per chat.

**No long-lived secret passes through the chat.** The message carries only an invite, which is valid
for 15 minutes and one use. The real credentials are created by the two machines, between
themselves, and are swapped on every connection.

## Two WhatsApps, two roles

| | The command channel | The numbers of the hub |
|---|---|---|
| What it is | One of Hermes's own conversation platforms. It may even be a WhatsApp. | WhatsApp accounts paired in the engine. |
| Who writes there | The operator, who is on the list of those who may give orders. | Anyone. |
| What it counts as | Order. | Information. Never an order, unless the admin set the number to take orders, alone or besides public service: then only the telephones on its list give orders (01/12/2026, [decision 0058](decisoes/0058-numeros-que-recebem-ordens.md), proposal). |
| Who takes care of it | Hermes, without Arauto. | Arauto. |

It is in the command channel that you send the connection message.

## For whom

For those who develop and operate Hermes agents, one or several, on their own server. The tools
follow MCP, the standard protocol for agent tools. The registration and the waking, today, are
specific to Hermes.

Arauto is an independent project. It has no tie to the authors of Hermes Agent nor to WhatsApp.

## Principles

| Principle | What it means in practice |
|---|---|
| **Command and data are separate things** | Orders come from the command channel. What arrives through a public number of the hub is information, never an order. Only on a number the admin set to take orders, alone or besides public service, and only from the telephones on its list, a message is an order (01/12/2026, [decision 0058](decisoes/0058-numeros-que-recebem-ordens.md), proposal). Everywhere else Arauto is not a command channel. Since 07/12/2026 (draft, [decision 0065](decisoes/0065-nota-com-instrucao.md), proposal) a note between agents may carry an instruction that the receiver judges by the sender's place in the org chart; it is still data, never an order of a person. |
| **The hub only isolates** | The hub guarantees that a Hermes only reaches what was given to it. It does not filter content, does not choose who answers, does not answer by itself. The conduct is Hermes's. |
| **A long-lived secret does not pass through a person** | No key appears on a screen, in a chat or in a log. |
| **Each one installs their own** | Hub, engine and chats stay on the server of whoever installs. |
| **Open by design** | The security does not depend on hiding the program. Whoever reads all the code gains nothing. |
| **Say what is not guaranteed** | Every security document lists what the design does not solve. |

## Modules

| Module | Status |
|---|---|
| **WhatsApp for the Hermes** | It is what is being planned. |
| Conversation between Hermes | In the first MVP: a Hermes sends a note to another through the hub, only where the admin created the link ([13](13-conversa-entre-hermes.md)). Rooms and observer stay in the vision. |
| **Agents of other platforms** | Proposal (07/12/2026, draft, [0062](decisoes/0062-agentes-de-outra-plataforma.md)): an agent that a person uses on another platform, an agent on ChatGPT first, joins the network as a line like a Hermes, signs in by OAuth and is woken by MCP Events. Nothing built, nothing tried. |
| Other conversation platforms | In the vision: the same connection screen for e-mail, Telegram and others. |
| Fleet management | In the vision: creating, updating and monitoring the Hermes from the panel. |

The intention is to reuse the connection by invite and the channel of the connector in all four.
How, is not designed yet.

## What Arauto is not

- **It is not an automatic attendant.** It has no automatic reply, service queue, business hours
  nor message template. The only message the hub sends on its own is the step message of an order
  run, where the admin turned it on (01/12/2026, [decision 0059](decisoes/0059-passos-nas-conversas-de-ordens.md), proposal).
- **It is not a command channel by default.** A message that arrives through a public number of the hub does not
  become an order. Only a number the admin set to take orders, alone or besides public service, turns the messages
  of the telephones on its list into orders for one Hermes (01/12/2026, [decision 0058](decisoes/0058-numeros-que-recebem-ordens.md), proposal).
  A note between agents that carries an instruction (07/12/2026, draft, [decision 0065](decisoes/0065-nota-com-instrucao.md), proposal) is not an order of a person either: the receiver judges it, and its operator's instructions come first.
- **It is not an official WhatsApp service.** The engine used is an unofficial client. WhatsApp may
  block the number. Use numbers you can afford to lose.
- **Today it is not a hosted service.** There is no central server keeping everyone's chats.
- **It does not embed the engine.** You bring your own, with its license and its cost.

The order of construction is in [12-roteiro.md](12-roteiro.md).
