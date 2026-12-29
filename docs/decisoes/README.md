# Decisions

**Status: MVP under construction.** One decision per file. Each one is **decided**, is a **proposal** to be validated in the
prototype, or is **pending**.

| No. | Decision | Status |
|---|---|---|
| 0001 | [Free and open source](0001-gratuito-e-de-codigo-aberto.md) | decided |
| 0002 | [Rust in both programs](0002-rust-nos-dois-programas.md) | decided |
| 0003 | [Hub and engine are separate processes](0003-hub-e-motor-separados.md) | decided |
| 0004 | [The hub only isolates](0004-o-hub-so-isola.md) | decided |
| 0005 | [Command and data are separate](0005-comando-e-dado-sao-separados.md) | decided |
| 0006 | [Installed on each one's own server](0006-instalado-no-servidor-de-cada-um.md) | decided |
| 0007 | [Single-use invite, run by Hermes's LLM](0007-convite-de-uso-unico.md) | decided |
| 0008 | [The admin types the verification code](0008-codigo-digitado.md) | decided |
| 0009 | [Vault in the hub and sealed credential](0009-caixa-preta-e-credencial-lacrada.md) | decided |
| 0010 | [Identity created on the device](0010-identidade-criada-no-aparelho.md) | decided |
| 0011 | [Connector over stdio and outbound channel](0011-conector-por-stdio-e-canal-de-saida.md) | proposal |
| 0012 | [Channel encrypted inside the websocket](0012-canal-cifrado-por-dentro.md) | proposal |
| 0013 | [One leader per Hermes](0013-um-lider-por-hermes.md) | proposal |
| 0014 | [Bring your own engine](0014-traga-o-seu-motor.md) | proposal |
| 0015 | [License of the project](0015-licenca.md) | decided |
| 0016 | [Language of the project](0016-idioma.md) | decided |
| 0017 | [Block with no script from the internet](0017-bloco-sem-script-da-internet.md) | decided |
| 0018 | [The notice is a pointer, with a fixed sentence in the connector](0018-aviso-e-ponteiro.md) | decided |
| 0019 | [Panel with passkey on every action that changes something](0019-painel-com-passkey.md) | decided |
| 0020 | [Technical send ceiling](0020-teto-de-envio.md) | decided |
| 0021 | [Inactivity deadline](0021-prazo-de-inatividade.md) | decided |
| 0022 | [Engine with no public port, watched by the hub](0022-motor-sem-porta-publica.md) | decided |
| 0023 | [How the connector gets the key of Hermes's local API](0023-chave-da-api-local.md) | decided |
| 0024 | [Sending a file by address](0024-envio-de-arquivo-por-endereco.md) | decided |
| 0025 | [Warning the admin outside the panel](0025-aviso-por-fora-do-painel.md) | pending |
| 0026 | [Name of the project](0026-nome-do-projeto.md) | decided |
| 0027 | [Channel for reporting a flaw](0027-canal-de-relato-de-falha.md) | decided |
| 0028 | [Panel closed by default; whoever installs chooses](0028-painel-fechado-por-padrao.md) | decided |
| 0029 | [Hub restored from a backup: everyone reconnects](0029-hub-restaurado-todos-reconectam.md) | decided |
| 0030 | [Outdated connector: the hub checks the credential before refusing](0030-conector-desatualizado.md) | decided |
| 0031 | [Database: PostgreSQL](0031-banco-postgresql.md) | decided |
| 0032 | [Conversation between Hermes in the first MVP: notes with a list](0032-conversa-entre-hermes-no-mvp.md) | decided |
| 0033 | [Scope of the first MVP: conversation and WhatsApp together](0033-escopo-do-mvp.md) | decided |
| 0034 | [Names in English in the commands, files, modules and tools](0034-nomes-em-ingles.md) | proposal |
| 0035 | [Websocket stack and message format](0035-pilha-do-websocket.md) | proposal |
| 0036 | [Windows only for development; Linux in production](0036-windows-so-para-desenvolvimento.md) | proposal |
| 0038 | [The engine and the numbers in the first MVP](0038-motor-e-numeros-no-mvp.md) | proposal |
| 0039 | [The access matrix and the WhatsApp tools in the first MVP](0039-matriz-e-ferramentas-de-whatsapp-no-mvp.md) | proposal |
| 0040 | [The panel inside the hub: its own port, entry by passkey and the first screens](0040-painel-dentro-do-hub.md) | proposal |
| 0041 | [The password of the database, drawn by the hub](0041-senha-do-banco-sorteada-pelo-hub.md) | proposal |
| 0042 | [The connection sentence and the instruction page](0042-frase-de-conexao-e-pagina-de-instrucoes.md) | proposal |
| 0043 | [The org chart of the Hermes: levels, places and links on a map (stage A)](0043-organograma-e-niveis.md) | proposal |
| 0044 | [Numbers in the panel, on the engine, with a placeholder for a native one](0044-numeros-no-painel-sobre-o-motor.md) | proposal |
| 0045 | [The wake mark of a link is enough to wake by a note](0045-a-marca-da-ligacao-basta-para-acordar.md) | decided |
| 0046 | [The key through the entry, and a Hermes without a key](0046-chave-pela-entrada-e-hermes-sem-chave.md) | proposal |
| 0047 | [The Arauto notes in the main memory of a Hermes](0047-notas-do-arauto-na-memoria.md) | proposal (the step and the three lines were approved on 15/11/2026) |
| 0048 | [An answer in the conversation that asked](0048-resposta-na-conversa-que-perguntou.md) | proposal (the sentence, the field and two outputs were approved on 15/11/2026) |
| 0049 | [Waking by WhatsApp is decided by the verb "be woken" alone](0049-acordar-pelo-whatsapp-so-pelo-verbo.md) | decided |
| 0050 | [Org chart stage B: the follow mark of a link](0050-etapa-b-marca-de-seguir.md) | proposal (the follow sentence, item 21 of docs/04 and the changes of 0005 and 0018 were approved on 16/11/2026; the connector side is built) |
| 0051 | [The chat where a Hermes takes orders on WhatsApp is refused for writing](0051-quem-da-ordens-a-um-hermes-no-whatsapp.md) | proposal (built and tested against a fake engine on 17/11/2026; the texts were not approved word for word; not tried on a real Hermes or WhatsApp) |
| 0052 | [The installation brings the engine](0052-a-instalacao-traz-o-motor.md) | proposal (the direction, the form and the rule in CLAUDE.md were approved on 17/11/2026; nothing built) |
| 0053 | [The reconnect says why](0053-a-reconexao-diz-o-motivo.md) | proposal (asked and approved by the maintainer on 19/11/2026, texts included; built and tested without a real Hermes) |
| 0054 | [One Hermes session per contact, which never starts over](0054-uma-sessao-do-hermes-por-contato.md) | proposal, being built (asked on 24/11/2026; choices and wording by the assistant, not reviewed by the maintainer) |
| 0055 | [Files by address, both ways](0055-arquivos-por-endereco-nos-dois-sentidos.md) | proposal, being built (asked on 24/11/2026; choices and wording by the assistant, not reviewed by the maintainer; notes of 01/12/2026) |
| 0057 | [The official WhatsApp API as a second engine](0057-a-api-oficial-do-whatsapp-como-segundo-motor.md) | proposal, built in two parts, 28/11/2026 and 29/11/2026 (asked on 28/11/2026; the requirements, the plan, the guide and the two texts of docs/04 and principle 2 were approved by the maintainer; the rest of the design and the wording are the assistant's; not tried on a real Meta account) |
| 0058 | [A number of the hub can take orders for one Hermes](0058-numeros-que-recebem-ordens.md) | proposal, built on 01/12/2026 (asked on 30/11/2026; the requirements, the design, the fixed sentences S1 to S3, R1 and R2, the changes of 0005, 0018 and 0049 and the two texts of docs/04 were approved by the maintainer word for word on 30/11/2026; tested against a fake engine and a fake Hermes; changed for both uses, approved by the maintainer; orders alone tried on 01/12/2026 on one real Hermes and a real WhatsApp, both uses only against a fake engine) |
| 0059 | [The steps of an order run are shown in the chat of the person who gave the order](0059-passos-nas-conversas-de-ordens.md) | proposal, built (asked on 01/12/2026; the changes of 0004, 0020 and 0049, the texts of docs/04 and principle 8 were approved by the maintainer word for word; tested against fakes, not tried on a real Hermes or WhatsApp) |
| 0060 | [Approved replies mode of the connector](0060-modo-de-respostas-aprovadas.md) | proposal, built on 05/12/2026 (asked by the maintainer; the requirements and the plan were approved by him; the wording is the assistant's; tested against a fake hub and a fake Hermes; not tried on a real Hermes, number or Meta) |
| 0061 | [More than one official account in the same organization](0061-mais-de-uma-conta-oficial.md) | proposal, built on 05/12/2026 (asked by the maintainer; the requirements, the plan and the panel prototype were approved by him; the wording is the assistant's; tested against a fake Meta; not tried on a real Meta account) |
| 0062 | [Agents of other platforms: a line like a Hermes, OAuth sign-in and the hub's MCP endpoint](0062-agentes-de-outra-plataforma.md) | proposal (asked by the maintainer on 07/12/2026; requirements, plan and the texts of 04 and CLAUDE.md approved by him on 07/12/2026; no code; nothing tried) |
| 0063 | [Waking an agent of another platform with MCP Events](0063-acordar-por-mcp-events.md) | proposal (asked by the maintainer on 07/12/2026; requirements, plan and the texts of 04 approved by him on 07/12/2026; no code; nothing tried) |
| 0064 | [The directory and each agent's own profile](0064-diretorio-e-perfil-do-agente.md) | proposal (asked by the maintainer on 07/12/2026; requirements, plan and the texts of 04 approved by him on 07/12/2026; no code; nothing tried) |
| 0065 | [A note may carry an instruction, judged by the hierarchy](0065-nota-com-instrucao.md) | proposal (asked by the maintainer on 07/12/2026; requirements, plan and the texts of 04 approved by him on 07/12/2026; no code; nothing tried) |
| 0066 | [The chain of requests in the audit](0066-cadeia-de-pedidos-na-auditoria.md) | proposal (asked by the maintainer on 07/12/2026; requirements, plan and the texts of 04 approved by him on 07/12/2026; no code; nothing tried) |
| 0067 | [OpenClaw agents through the connector](0067-openclaw-pelo-conector.md) | proposal (asked by the maintainer on 07/12/2026; requirements, plan and the texts of 04 approved by him on 07/12/2026 and 08/12/2026; no code; nothing tried with a real OpenClaw) |
| 0068 | [OpenBot on the Arauto network](0068-openbot-na-rede.md) | proposal, built on 10/12/2026 (asked by the maintainer; requirements, plan and the texts of 04 and principle 2 of CLAUDE.md approved by him on 10/12/2026; tested against fakes; nothing tried with a real OpenBot) |
| 0069 | [The alert of a number or of the engine that is down](0069-aviso-de-numero-fora-do-ar.md) | proposal, built on 17/12/2026 (asked by the maintainer; requirements, plan and texts approved by him on 17/12/2026; tested against a fake engine; not tried on a real number) |
| 0070 | [The messages the engine leaves out of its list are read by their identifiers](0070-mensagens-fora-da-lista-do-motor.md) | proposal, built on 22/12/2026 (asked by the maintainer, who approved the fix; the wording is the assistant's; tested against a fake engine; not tried on a real number) |
| 0071 | [The door of the agents takes the documents the platforms really publish](0071-a-porta-dos-agentes-aceita-os-documentos-reais.md) | proposal, built on 27/12/2026, item 9 on 28/12/2026 (the maintainer asked for the study and the batch; the choices and the wording are the assistant's, except the sentence of 04 about the 30 minutes, approved by the maintainer; tested against fakes and copies of the public documents; not tried on a real platform) |
