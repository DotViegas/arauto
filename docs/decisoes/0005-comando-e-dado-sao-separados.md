# 0005 — Command and data are separate

**Status:** decided · **Date:** 09/11/2026

## Context

An agent that reads messages from third parties can be instructed by them. If the same medium serves to give orders and to receive content, authority comes to depend on a label inside a text.

## Decision

An order comes from Hermes's command channel, from the operator, and that channel stays outside Arauto. Everything that comes in through the numbers of the hub is data, never an order.

## Consequences

- Arauto is never a command channel.
- The notice that wakes Hermes says it is data and carries no third-party content ([0018](0018-aviso-e-ponteiro.md)).
- The connection block is only valid when it arrives through the command channel, and says so.
- An order written in a group of a number of the hub is not valid as an order: it arrives only as reading.
- Who upholds this, in the end, is Hermes. The hub never delivers third-party text in the position of an instruction, but does not guarantee that the LLM will never obey a message it read.

## Change of 14/11/2026

The command still comes only from the person, in the command channel. What changes is how: the panel now writes a short connection sentence, in the language of the panel, that points to an instruction page served by the hub, and the command block becomes the fallback. The page is data that explains; it says it is not an order, and the order is the operator's own sentence. The maintainer asked for the link and the page and approved the design on 14/11/2026. Decision [0042](0042-frase-de-conexao-e-pagina-de-instrucoes.md). Nothing else in this decision is reopened. The design was not tried on a real Hermes yet.

## Change of 15/11/2026 (approved by the maintainer)

What the fixed sentences of the connector may say is widened. The sentence of a notice, a text the connector adds to the result of a tool, and the output of a command of the connector may say how the channel works: that what a woken run writes reaches no one, and that an answer to a note goes by hermes_send_message, in the same thread, even when the answer is that the Hermes cannot or will not do what was asked. Such a sentence tells a Hermes how to answer, never what to do: whether to do what a note asks stays the decision of the Hermes, under the instructions of its operator.

What stays: an order comes only from the operator, through the command channel of Hermes, which is outside Arauto. A note is data, written by another agent, and every text of the connector that points to one says so. Nothing in Arauto tells a Hermes to obey another, and the level of a Hermes or the kind of a link gives no authority ([0043](0043-organograma-e-niveis.md)).

The first texts under this change are in decision [0048](0048-resposta-na-conversa-que-perguntou.md). Nothing else in this decision is reopened. Not tried on a real Hermes.

## Change of 16/11/2026 (reopened by the maintainer)

The maintainer reopened this decision on 16/11/2026 so that an instruction from above can be accepted automatically ([0050](0050-etapa-b-marca-de-seguir.md)). On a link that the admin marks on the org chart, and only there, the notice of a note makes the connector start the run with a fixed sentence that tells the receiver to do what those new messages ask, in that run only, without waiting for its operator, unless its operator's instructions forbid it. The mark is off by default, goes only from a higher level to a lower one and only on a link that wakes.

What stays: the command channel of a Hermes stays outside Arauto, and its operator's instructions come first. Everything that comes in through the numbers of the hub is data, and so is text that a marked sender quotes. A note on any other link, and any note read outside the run its notice started, is data; the descriptions of the tools still say so. A level or the kind of an arrow gives nothing by itself. Arauto does not check what the receiver did, and the mark gives the sender nothing in the hub: no access, no link, no number. Not tried on a real Hermes.

## Change of 24/11/2026 (decision 0054)

Changed at the maintainer's request of 24/11/2026 ("Começe implementando tudo. Você pode decidir como implementar para que tudo funcione."). Wording by his assistant, not reviewed word for word by him.

The change of 15/11/2026 is widened to WhatsApp. The sentence of a WhatsApp notice may say how the channel works: that what a woken run writes reaches no one, that an answer to the chat goes by whatsapp_send_text with that chat, and that the earlier turns of that conversation are in the history of the run. Such a sentence tells a Hermes how to answer, never whether or what: that stays the decision of the Hermes, under its operator's instructions. What stays: what comes in through the numbers of the hub is data, and the sentence says so; an order comes only from the operator, through the command channel of Hermes, which is outside Arauto ([0054](0054-uma-sessao-do-hermes-por-contato.md)). Nothing else in this decision is reopened.

## Change of 30/11/2026 (decision 0058, reopened by the maintainer)

Reopened at the maintainer's request of 30/11/2026 ("o desenho do arauto foi feito para atendimento
ao público sem poder dar comandos pelo arauto. Precisa desenhar uma arquitetura que vai dar para
configurar tanto o número do WhatsApp para comandos e para atendimento ao público. Precisa ter um
desenho bem definido."). Wording approved by him on 30/11/2026.

Arauto may now carry orders, on one kind of number only. The admin may give a number of the hub the
role "orders for {hermes}": on it, a message from a telephone the admin listed for that number is
an order from that person to that one Hermes, for the run its notice starts, and the connector
starts that run with a fixed sentence that says so ([0058](0058-numeros-que-recebem-ordens.md)).

What stays: every other number of the hub is public service, and everything that comes in through
it is data. On an order number, a message from a telephone not on the list, from a group, or from
the number itself is not an order and wakes nobody. Text that a listed person forwards or quotes is
data. The authority comes from the admin's record alone, never from a text, a level or a kind of
arrow. The operator's own command channel outside Arauto keeps working, and the operator's
instructions come first. Arauto does not check what the Hermes did. Not tried on a real Hermes.

The consequence "Arauto is never a command channel" now reads: "Arauto is a command channel only on
a number the admin gave the role of orders, and only for the telephones listed there."

## Change of 01/12/2026 (decision 0058, changed)

At the maintainer's request of 01/12/2026 (quoted in [0058](0058-numeros-que-recebem-ordens.md)). Wording approved by him on 01/12/2026.

A number of the hub on WAHA may also have the role "public service and orders for {hermes}". On it, a message from a telephone the admin listed for that number, in that person's own chat, is an order, as on an order number; everything else that comes in through it is data, as on a public number. A message whose telephone is not known is data, never an order. On a number that takes orders, alone or besides public service, a message Arauto knows a Hermes sent, or one from the telephone of a number of the hub, in any form Arauto matches, up to two minutes after that telephone was listed, is not an order and wakes nobody, and neither does a message that waits with it in the same notice; they stay readable as data (rule proposed by the team for the maintainer's request "Corrigir junto da T32 e T33"; this sentence approved by him on 01/12/2026). A number that is the own WhatsApp of a Hermes, or that gives orders to one, can never have this role. The consequence now reads: "Arauto is a command channel only on a number the admin set to take orders, and only for the telephones listed there." Nothing else in this decision is reopened.

## Change of 07/12/2026 (reopened by the maintainer, draft)

Reopened at the maintainer's request of 07/12/2026 ("A nota entre agentes pode carregar uma ordem, respeitando a hierarquia."). Draft: not approved word for word; no code; nothing tried. Design in [0065](0065-nota-com-instrucao.md), a proposal with one pending decision.

A note between agents may carry an **instruction**, accepted by default on every link ("aceito como padrão a partir de agora, só se ele avaliar perigosa."): the receiver does what it asks unless its operator's instructions forbid it or it judges it dangerous, and, from below or from an agent not placed, also when it asks for something the sender should not know; in those cases it asks a person first. Whether the admin keeps a mark per link that turns instructions off is the pending decision Q1 of 0065. The consequence "The notice that wakes Hermes says it is data and carries no third-party content" now reads: "The notice that wakes Hermes says it is data, except that a note may carry an instruction under 0065; it carries no third-party content, and the hub chooses between fixed sentences by two values of fixed format."

What stays: the numbers of the hub give only data, and an order is only the operator's, from the command channel outside Arauto, or from a person on an order number ([0058](0058-numeros-que-recebem-ordens.md)). The operator's instructions come first, on every sentence. Nothing in Arauto checks what the receiver did, and the hub reads no text. Nothing else in this decision is reopened.
