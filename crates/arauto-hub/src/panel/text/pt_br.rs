//! The sentences of the panel in this language, as `(English, translation)`.

pub(super) const PAIRS: &[(&str, &str)] = &[
    ("Panel", "Painel"),
    ("Language", "Idioma"),
    ("Change", "Trocar"),
    ("R", "L"),
    ("S", "E"),
    ("M", "M"),
    ("W", "A"),
    ("Waiting for the device…", "Aguardando o aparelho…"),
    ("Sign in with a passkey", "Entrar com chave de acesso"),
    ("Installation code", "Código de instalação"),
    ("Continue", "Continuar"),
    ("Sign out", "Sair"),
    ("Alerts", "Alertas"),
    ("Unknown devices", "Aparelhos desconhecidos"),
    (
        "{n} presented a valid credential the database does not explain. The way back for each one is a new invite. See them with {command}.",
        "Dispositivos que apresentaram uma credencial válida que o banco de dados não explica: {n}. O caminho de volta de cada um é um novo convite. Veja quais são com {command}.",
    ),
    (
        "More alerts: {n}. See them all with {command}.",
        "Mais alertas: {n}. Veja todos com {command}.",
    ),
    ("Accesses", "Acessos"),
    ("none", "nenhum"),
    (
        "Connected: {connected} · Waiting: {waiting} · On alert: {stopped}",
        "Conectados: {connected} · Aguardando: {waiting} · Em alerta: {stopped}",
    ),
    ("Connect Hermes", "Conectar Hermes"),
    ("State", "Estado"),
    ("Numbers", "Números"),
    ("Connector", "Conector"),
    ("Seen", "Visto"),
    ("Actions", "Ações"),
    ("yes", "sim"),
    ("no", "não"),
    ("Connect", "Conectar"),
    ("Reconnect", "Reconectar"),
    ("Revoke", "Revogar"),
    ("Engine", "Motor"),
    (
        "There is no engine yet. Set it with {command}.",
        "Ainda não há motor. Defina-o com {command}.",
    ),
    ("Alias", "Apelido"),
    ("Number", "Número"),
    ("Hermes with access", "Hermes com acesso"),
    ("Last message", "Última mensagem"),
    (
        "The last message is shown only by its time, never its content. The panel lists what goes through the hub: other linked devices of the same number only show on the phone.",
        "Da última mensagem aparece só o horário, nunca o conteúdo. O painel lista o que passa pelo hub: outros dispositivos conectados do mesmo número só aparecem no celular.",
    ),
    (
        "Hermes in the rows, numbers in the columns. Click a cell to change it.",
        "Hermes nas linhas, números nas colunas. Clique em uma célula para alterá-la.",
    ),
    ("Connect a Hermes first.", "Conecte um Hermes primeiro."),
    ("Add a WhatsApp first.", "Adicione um WhatsApp primeiro."),
    ("(accesses kept)", "(acessos mantidos)"),
    ("no access", "sem acesso"),
    (
        "{r} read · {s} send · {m} modify · {w} be woken.",
        "{r} ler · {s} enviar · {m} modificar · {w} ser acordado.",
    ),
    ("Saved: {what}", "Salvo: {what}"),
    (
        "Warnings that block nothing",
        "Avisos que não bloqueiam nada",
    ),
    ("Name", "Nome"),
    ("Code", "Código"),
    ("Done", "Pronto"),
    ("Invite issued", "Convite emitido"),
    ("A device used the invite", "Um aparelho usou o convite"),
    (
        "Code checked and request approved",
        "Código conferido e pedido aprovado",
    ),
    (
        "The connector confirmed its first credential",
        "O conector confirmou sua primeira credencial",
    ),
    (
        "A device used the invite, from {address}",
        "Um aparelho usou o convite, a partir de {address}",
    ),
    ("waiting…", "aguardando…"),
    (
        "Preparing a secure connection",
        "Preparando uma conexão segura",
    ),
    (
        "The hub drew the invite of {name}.",
        "O hub sorteou o convite de {name}.",
    ),
    (
        "Invite for {name} · valid for another {time} · until {deadline} · single use",
        "Convite para {name} · vale por mais {time} · até {deadline} · uso único",
    ),
    ("Copied", "Copiado"),
    (
        "Click the block to copy it.",
        "Clique no bloco para copiá-lo.",
    ),
    (
        "Select the whole text and copy it.",
        "Selecione o texto inteiro e copie.",
    ),
    (
        "It only appears here, once.",
        "Ela só aparece aqui, uma vez.",
    ),
    (
        "The invite issued before was cancelled.",
        "O convite emitido antes foi cancelado.",
    ),
    (
        "The request that was in progress was closed.",
        "O pedido que estava em andamento foi encerrado.",
    ),
    (
        "The device in use keeps working until the new one confirms its first credential.",
        "O aparelho em uso continua funcionando até o novo confirmar sua primeira credencial.",
    ),
    (
        "This hub has no connector to serve",
        "Este hub não tem conector para entregar",
    ),
    (
        "A device used the invite of {name}",
        "Um aparelho usou o convite de {name}",
    ),
    ("unknown", "desconhecido"),
    ("Seen by the hub", "Visto pelo hub"),
    ("address {address}, {when}", "endereço {address}, {when}"),
    ("Said by the device", "Dito pelo aparelho"),
    (
        "Last use of the current device: {when}, from {address}. Do you recognize it?",
        "Último uso do aparelho atual: {when}, a partir de {address}. Você o reconhece?",
    ),
    (
        "Last use of the current device: {when}. Do you recognize it?",
        "Último uso do aparelho atual: {when}. Você o reconhece?",
    ),
    ("I recognize it", "Reconheço"),
    ("I do not recognize it", "Não reconheço"),
    ("Verification code", "Código de conferência"),
    (
        "The request of {name} was denied",
        "O pedido de {name} foi negado",
    ),
    (
        "The code was typed wrong for the fifth time. To connect, issue another invite.",
        "O código foi digitado errado pela quinta vez. Para conectar, emita outro convite.",
    ),
    (
        "The request of {name} expired",
        "O pedido de {name} expirou",
    ),
    (
        "The 10 minutes to type the code passed. To connect, issue another invite.",
        "Os 10 minutos para digitar o código passaram. Para conectar, emita outro convite.",
    ),
    (
        "The identity of {name} was copied",
        "A identidade de {name} foi copiada",
    ),
    (
        "Two devices showed up with the same identity before the approval, and the request was stopped. To connect, issue another invite.",
        "Dois aparelhos apareceram com a mesma identidade antes da aprovação, e o pedido foi interrompido. Para conectar, emita outro convite.",
    ),
    (
        "{name} has no invite and no request waiting",
        "{name} não tem convite nem pedido aguardando",
    ),
    ("{name} is connected", "{name} está conectado"),
    ("{name} was approved", "{name} foi aprovado"),
    (
        "What it may do on each number is in the Accesses tab.",
        "O que ele pode fazer em cada número está na aba Acessos.",
    ),
    (
        "As soon as the connector confirms, it shows as connected. The accesses it already had apply to this device again.",
        "Assim que o conector confirmar, ele aparece como conectado. Os acessos que ele já tinha voltam a valer para este aparelho.",
    ),
    (
        "As soon as the connector confirms, it shows as connected. It has no access to any number yet.",
        "Assim que o conector confirmar, ele aparece como conectado. Ele ainda não tem acesso a nenhum número.",
    ),
    (
        "The hub did not do what was asked",
        "O hub não fez o que foi pedido",
    ),
    ("Issue invite", "Emitir convite"),
    ("Cancel", "Cancelar"),
    ("Next step", "Próximo passo"),
    (
        "The invite is valid for another {time}. This screen refreshes by itself.",
        "O convite vale por mais {time}. Esta tela se atualiza sozinha.",
    ),
    ("Approve", "Aprovar"),
    ("Deny", "Negar"),
    ("Confirm within {time}.", "Confirme em até {time}."),
    ("Issue another invite", "Emitir outro convite"),
    ("Close", "Fechar"),
    ("See accesses", "Ver acessos"),
    ("Finish", "Concluir"),
    (
        "Copied to the clipboard.",
        "Copiado para a área de transferência.",
    ),
    (
        "The text is selected. Copy it with Ctrl+C.",
        "O texto está selecionado. Copie com Ctrl+C.",
    ),
    ("Reconnect {name}", "Reconectar {name}"),
    ("Connect {name}", "Conectar {name}"),
    ("Steps", "Passos"),
    (
        "Being woken requires reading. Nothing was saved.",
        "Ser acordado exige ler. Nada foi salvo.",
    ),
    (
        "Starting chats requires sending and the scope \"every chat\". Nothing was saved.",
        "Iniciar conversas exige enviar e o escopo \"todas as conversas\". Nada foi salvo.",
    ),
    (
        "The wait before waking goes from 0 to 60 seconds. Nothing was saved.",
        "A espera antes de acordar vai de 0 a 60 segundos. Nada foi salvo.",
    ),
    (
        "Something failed in the hub. See the hub's log and check the access in the matrix.",
        "Algo falhou no hub. Veja o registro do hub e confira o acesso na matriz.",
    ),
    (
        "The database came back from an older backup and the hub has not handled it yet. Nothing was written. Restart the hub.",
        "O banco de dados voltou de uma cópia de segurança mais antiga e o hub ainda não tratou isso. Nada foi gravado. Reinicie o hub.",
    ),
    (
        "The Hermes {hermes} has no access to the number {number}.",
        "O Hermes {hermes} não tem acesso ao número {number}.",
    ),
    (
        "The Hermes {hermes} only reaches the chosen chats of the number {number}. Chats with a line: {lines}.",
        "O Hermes {hermes} só alcança as conversas escolhidas do número {number}. Conversas com linha: {lines}.",
    ),
    (
        "The Hermes {hermes} on the number {number}, in every chat:",
        "O Hermes {hermes} no número {number}, em todas as conversas:",
    ),
    ("reads", "lê"),
    ("does not read", "não lê"),
    ("sends", "envia"),
    ("does not send", "não envia"),
    ("modifies", "modifica"),
    ("does not modify", "não modifica"),
    (
        "is woken after {seconds} s of silence",
        "é acordado após {seconds} s de silêncio",
    ),
    ("is not woken", "não é acordado"),
    ("may start chats", "pode iniciar conversas"),
    (
        "chats with their own rule: {lines}",
        "conversas com regra própria: {lines}",
    ),
    (
        "{hermes} on the number {number}",
        "{hermes} no número {number}",
    ),
    ("Where it applies", "Onde vale"),
    (
        "Every chat, including the ones that come later",
        "Todas as conversas, inclusive as que vierem depois",
    ),
    ("Only chosen chats", "Só conversas escolhidas"),
    (
        "With \"only chosen chats\", only the chats that have a line of their own exist for the Hermes, and what it may do in each one comes from the line. The lines are still created with the {command} command. Today: {lines}.",
        "Com \"só conversas escolhidas\", só as conversas que têm linha própria existem para o Hermes, e o que ele pode fazer em cada uma vem da linha. As linhas ainda são criadas com o comando {command}. Hoje: {lines}.",
    ),
    ("What it may do", "O que ele pode fazer"),
    ("Read", "Ler"),
    (
        "see chats and messages, search, download files",
        "ver conversas e mensagens, buscar, baixar arquivos",
    ),
    ("Send", "Enviar"),
    (
        "write, react, mark as read",
        "escrever, reagir, marcar como lida",
    ),
    ("Modify", "Modificar"),
    (
        "edit and delete what already exists",
        "editar e apagar o que já existe",
    ),
    ("Be woken", "Ser acordado"),
    (
        "the hub gives notice when a message arrives (requires reading). Turning it off also turns it off in the chats of this access that have their own rule.",
        "o hub avisa quando chega uma mensagem (exige ler). Desligar também desliga nos chats deste acesso que têm regra própria.",
    ),
    ("Wait", "Espera"),
    (
        "seconds of silence before waking",
        "segundos de silêncio antes de acordar",
    ),
    (
        "May start a chat with someone who never talked to the number (requires sending and every chat)",
        "Pode iniciar uma conversa com quem nunca falou com o número (exige enviar e todas as conversas)",
    ),
    ("Today:", "Hoje:"),
    ("Save", "Salvar"),
    (
        "It applies from the next call, with nothing to restart. With no verb marked, the access is removed.",
        "Vale a partir da próxima chamada, sem nada para reiniciar. Sem nenhum verbo marcado, o acesso é removido.",
    ),
    ("Revoke {name}", "Revogar {name}"),
    (
        "Revoking closes the Hermes in the hub: the device in use, the request in progress and the issued invite. The channel drops within seconds.",
        "Revogar encerra o Hermes no hub: o aparelho em uso, o pedido em andamento e o convite emitido. O canal cai em segundos.",
    ),
    (
        "The accesses are kept and apply again when a new device is connected. The only way back is a new invite.",
        "Os acessos são mantidos e voltam a valer quando um novo aparelho for conectado. O único caminho de volta é um novo convite.",
    ),
    ("never", "nunca"),
    ("now", "agora"),
    ("{n} min ago", "há {n} min"),
    ("{n} h ago", "há {n} h"),
    ("{n} d ago", "há {n} d"),
    (
        "a credential that had already been swapped was presented",
        "foi apresentada uma credencial que já tinha sido trocada",
    ),
    (
        "two connections at the same time",
        "duas conexões ao mesmo tempo",
    ),
    (
        "the credential could not be read",
        "não foi possível ler a credencial",
    ),
    (
        "the last use was not recognized on the reconnect",
        "o último uso não foi reconhecido na reconexão",
    ),
    (
        "the identity was copied before the approval",
        "a identidade foi copiada antes da aprovação",
    ),
    (
        "the hub no longer trusts the credential",
        "o hub não confia mais na credencial",
    ),
    ("Waiting for your code", "Aguardando o seu código"),
    (
        "Approved, waiting for the connector",
        "Aprovado, aguardando o conector",
    ),
    ("Waiting for the Hermes", "Aguardando o Hermes"),
    ("Connected", "Conectado"),
    ("Disconnected", "Desconectado"),
    ("In quarantine", "Em quarentena"),
    ("Suspended", "Suspenso"),
    ("No device", "Sem aparelho"),
    ("a Hermes", "um Hermes"),
    ("Invite", "Convite"),
    (
        "another device tried to use the invite of {hermes}. The block ended up somewhere else. The first request still stands.",
        "outro aparelho tentou usar o convite de {hermes}. O bloco foi parar em outro lugar. O primeiro pedido continua valendo.",
    ),
    ("Identity copied", "Identidade copiada"),
    (
        "the identity of {hermes} was copied before the approval. The request was denied.",
        "a identidade de {hermes} foi copiada antes da aprovação. O pedido foi negado.",
    ),
    ("Hermes in quarantine", "Hermes em quarentena"),
    ("{hermes}. Reason: {reason}.", "{hermes}. Motivo: {reason}."),
    ("Suspected copy", "Suspeita de cópia"),
    (
        "the last use of {hermes} was not recognized on the reconnect.",
        "o último uso de {hermes} não foi reconhecido na reconexão.",
    ),
    ("Connection taken", "Conexão tomada"),
    (
        "the connection of {hermes} was taken by another one.",
        "a conexão de {hermes} foi tomada por outra.",
    ),
    ("Agent sign-in", "Login do agente"),
    (
        "The sign-in of {name} was used twice: the hub ended it. Approve a new sign-in if it was you.",
        "O login de {name} foi usado duas vezes: o hub o encerrou. Aprove um novo login se foi você.",
    ),
    ("Closing", "Encerramento"),
    (
        "{hermes} asked for its own closing.",
        "{hermes} pediu o próprio encerramento.",
    ),
    ("Reuse", "Reuso"),
    (
        "a copy of {hermes} was used before the closing.",
        "uma cópia de {hermes} foi usada antes do encerramento.",
    ),
    ("Unconfirmed swaps", "Trocas sem confirmação"),
    (
        "{hermes} received credentials and did not confirm them, three times in 24 hours. It may be a bad network, or someone trying a copy.",
        "{hermes} recebeu credenciais e não as confirmou, três vezes em 24 horas. Pode ser uma rede ruim, ou alguém tentando usar uma cópia.",
    ),
    ("Audit mark", "Marca da auditoria"),
    (
        "a security event was written and the mark outside the database did not follow.",
        "um evento de segurança foi gravado e a marca fora do banco de dados não acompanhou.",
    ),
    (
        "the version of the engine is not one the hub has checked.",
        "a versão do motor não é uma que o hub tenha conferido.",
    ),
    (
        "an engine session had another configuration, and the hub applied its own.",
        "uma sessão do motor tinha outra configuração, e o hub aplicou a dele.",
    ),
    (
        "the engine refused the key of the hub. Restart the engine: it reads its key only when it starts.",
        "o motor recusou a chave do hub. Reinicie o motor: ele só lê a chave quando liga.",
    ),
    (
        "the engine refused the key of the hub. Set its key again with {command}.",
        "o motor recusou a chave do hub. Defina a chave dele de novo com {command}.",
    ),
    ("Number swapped", "Número trocado"),
    (
        "the phone that paired belongs to a different number from the one given. The accesses stay stopped until you decide.",
        "o celular que pareou pertence a um número diferente do informado. Os acessos ficam parados até você decidir.",
    ),
    ("Address: {address}.", "Endereço: {address}."),
    ("an unknown date", "uma data desconhecida"),
    (
        "The hub came back from a backup of {date}. What was approved, revoked, reconnected or changed in the accesses after that is lost. Reconnect each Hermes and check the accesses.",
        "O hub voltou de uma cópia de segurança de {date}. O que foi aprovado, revogado, reconectado ou alterado nos acessos depois disso se perdeu. Reconecte cada Hermes e confira os acessos.",
    ),
    (
        "The hub came back from a backup. {name} is suspended and only comes back with a new invite: reconnect or revoke it. There is no \"reactivate\".",
        "O hub voltou de uma cópia de segurança. {name} está suspenso e só volta com um novo convite: reconecte ou revogue. Não existe \"reativar\".",
    ),
    (
        "The hub no longer trusts the credential of {name}. Reason: {reason}. Its access is stopped. Ways out: reconnect or revoke. There is no \"release\".",
        "O hub não confia mais na credencial de {name}. Motivo: {reason}. O acesso dele está parado. Saídas: reconectar ou revogar. Não existe \"liberar\".",
    ),
    ("Not paired", "Não pareado"),
    ("Pairing", "Pareando"),
    ("Reconnecting", "Reconectando"),
    ("Failed", "Falhou"),
    ("Removed", "Removido"),
    ("version {version}, checked", "versão {version}, conferida"),
    (
        "version {version}, not checked by the hub",
        "versão {version}, não conferida pelo hub",
    ),
    ("version not read yet", "versão ainda não lida"),
    ("last answer {when}", "última resposta {when}"),
    ("has not answered yet", "ainda não respondeu"),
    ("all", "todas"),
    ("all · own rules: {n}", "todas · regras próprias: {n}"),
    ("chosen chats: {n}", "conversas escolhidas: {n}"),
    (
        "{alias}: {n} Hermes are woken in the same chats.",
        "{alias}: {n} Hermes são acordados nas mesmas conversas.",
    ),
    (
        "{alias}: {n} Hermes send in the same chats.",
        "{alias}: {n} Hermes enviam nas mesmas conversas.",
    ),
    (
        "There already is a Hermes with that name. To link another device to it, use the button on its line.",
        "Já existe um Hermes com esse nome. Para ligar outro aparelho a ele, use o botão na linha dele.",
    ),
    (
        "That name belonged to a Hermes that was removed, and a name is never reused. Choose another.",
        "Esse nome pertenceu a um Hermes que foi removido, e um nome nunca é reutilizado. Escolha outro.",
    ),
    (
        "Before the code, say whether you recognize the last use of the current device. Nothing was counted.",
        "Antes do código, diga se você reconhece o último uso do aparelho atual. Nada foi contado.",
    ),
    (
        "The current device was used while you were answering. See its last use now and answer again. Nothing was approved.",
        "O aparelho atual foi usado enquanto você respondia. Veja agora o último uso dele e responda de novo. Nada foi aprovado.",
    ),
    (
        "The code has 6 digits, like 123-456. Nothing was counted.",
        "O código tem 6 dígitos, como 123-456. Nada foi contado.",
    ),
    (
        "The database came back from an older backup and the hub has not handled it yet. Nothing was written. Restart the hub: it turns the restored mode on, and then each Hermes is reconnected with a new invite.",
        "O banco de dados voltou de uma cópia de segurança mais antiga e o hub ainda não tratou isso. Nada foi gravado. Reinicie o hub: ele liga o modo restaurado, e depois cada Hermes é reconectado com um novo convite.",
    ),
    (
        "Something failed in the hub and nothing was done. See the hub's log.",
        "Algo falhou no hub e nada foi feito. Veja o registro do hub.",
    ),
    (
        "The name has from 1 to 32 characters.",
        "O nome tem de 1 a 32 caracteres.",
    ),
    (
        "The name starts with a lowercase letter or a digit.",
        "O nome começa com uma letra minúscula ou um dígito.",
    ),
    (
        "Use only lowercase letters, digits, hyphen and underscore.",
        "Use apenas letras minúsculas, dígitos, hífen e sublinhado.",
    ),
    (
        "That name is reserved. Choose another.",
        "Esse nome é reservado. Escolha outro.",
    ),
    (
        "The code does not match. Attempt {attempts} of {max}. Type the last code the Hermes answered.",
        "O código não confere. Tentativa {attempts} de {max}. Digite o último código que o Hermes respondeu.",
    ),
    (
        "Too many attempts right now. Wait a minute and try again.",
        "Tentativas demais agora. Espere um minuto e tente de novo.",
    ),
    (
        "That code did not work. Use the latest one: the one in the last block of the log, or one issued on the hub's server.",
        "Esse código não funcionou. Use o mais recente: o do último bloco do log, ou um emitido no servidor do hub.",
    ),
    (
        "The hub did not accept this passkey. Try again.",
        "O hub não aceitou essa chave de acesso. Tente de novo.",
    ),
    (
        "Your panel session ended. Type the latest code to pick up where you left off.",
        "Sua sessão do painel terminou. Digite o código mais recente para continuar de onde parou.",
    ),
    (
        "This browser cannot use a passkey here. Open the panel in an up-to-date browser, directly at its address (not inside another app).",
        "Este navegador não consegue usar uma chave de acesso aqui. Abra o painel num navegador atualizado, direto no endereço dele (e não dentro de outro aplicativo).",
    ),
    (
        "The passkey was not created: the request was cancelled or took too long. Just try again.",
        "A chave não foi criada: o pedido foi cancelado ou demorou demais. É só tentar de novo.",
    ),
    (
        "No passkey was used. If it is not on this device, use the device or the password manager where you created it, or open “Lost your passkey?”.",
        "Nenhuma chave de acesso foi usada. Se ela não está neste aparelho, use o aparelho ou o gerenciador de senhas onde você a criou, ou abra “Perdeu a chave de acesso?”.",
    ),
    ("Passkey", "Chave de acesso"),
    ("Check", "Conferir"),
    (
        "Welcome to your Arauto hub",
        "Boas-vindas ao seu hub do Arauto",
    ),
    (
        "Let's set up your first access. It takes three quick steps, and you only do it once.",
        "Vamos configurar o seu primeiro acesso. São três passos rápidos, e você só faz isso uma vez.",
    ),
    (
        "Step 1 · Confirm it is you",
        "Passo 1 · Confirme que é você",
    ),
    (
        "When the hub started, it wrote an installation code in its own log. Only whoever looks after the server sees that log: that is how the hub knows it is you.",
        "Quando o hub ligou, ele escreveu um código de instalação no próprio log. Só quem cuida do servidor vê esse log: é assim que o hub sabe que é você.",
    ),
    ("Where to find the code:", "Onde achar o código:"),
    (
        "In Easypanel, open the service of the hub and go to Logs. (With Docker: {command})",
        "No Easypanel, abra o serviço do hub e vá em Logs. (No Docker: {command})",
    ),
    (
        "Find the ARAUTO FIRST ACCESS block: the newest one is the last, at the bottom of the log. Copy its code.",
        "Ache o bloco ARAUTO FIRST ACCESS: o mais recente é o último, no fim do log. Copie o código dele.",
    ),
    ("Paste the code here:", "Cole o código aqui:"),
    (
        "The code does not expire and works only once. If the hub restarts, it writes a new one: always use the latest.",
        "O código não vence e funciona uma vez só. Se o hub reiniciar, ele escreve um novo: use sempre o mais recente.",
    ),
    (
        "Cannot open the log? On the hub's server, run {command}. Careful: that new code cancels the one in the log.",
        "Não consegue abrir o log? No servidor do hub, rode {command}. Atenção: esse código novo cancela o do log.",
    ),
    ("Good to have you back", "Que bom ter você de volta"),
    (
        "Enter with your passkey: the fingerprint, the face or the PIN of this device, or your password manager.",
        "Entre com a sua chave de acesso: a digital, o rosto ou o PIN deste aparelho, ou o seu gerenciador de senhas.",
    ),
    ("Lost your passkey?", "Perdeu a chave de acesso?"),
    (
        "No problem. On the hub's server, run {command}. It shows a code valid for 10 minutes: type it here and create a new passkey.",
        "Sem problema. No servidor do hub, rode {command}. Ele mostra um código que vale por 10 minutos: digite aqui e crie uma chave nova.",
    ),
    (
        "Code accepted! Now, create your passkey",
        "Código aceito! Agora, crie a sua chave de acesso",
    ),
    (
        "It is how you will enter the panel from now on, with no password to remember.",
        "É com ela que você vai entrar no painel daqui em diante, sem senha para lembrar.",
    ),
    (
        "The passkey stays on this device or in your password manager, and opens with your fingerprint, your face or the PIN of the device. The hub keeps only what checks the passkey: there is no password to leak.",
        "A chave fica neste aparelho ou no seu gerenciador de senhas, e abre com a sua digital, o seu rosto ou o PIN do aparelho. O hub guarda só o que confere a chave: não existe senha para vazar.",
    ),
    (
        "It will work at this address:",
        "Ela vai funcionar neste endereço:",
    ),
    ("Create my passkey", "Criar minha chave de acesso"),
    (
        "If you use a password manager, the passkey can go along to your other devices.",
        "Se você usa um gerenciador de senhas, a chave pode ir junto para os seus outros aparelhos.",
    ),
    (
        "Left this page by accident? Type the same code again: it is only spent when the passkey is created.",
        "Saiu desta página sem querer? Digite o mesmo código de novo: ele só é gasto quando a chave é criada.",
    ),
    ("Check the installation", "Conferir a instalação"),
    ("How it works:", "Como funciona:"),
    ("ok", "ok"),
    ("check", "confira"),
    ("attention", "atenção"),
    ("later", "depois"),
    ("failed", "falhou"),
    ("Panel address", "Endereço do painel"),
    ("Connectors address", "Endereço dos conectores"),
    ("Your address", "Seu endereço"),
    ("Database password", "Senha do banco"),
    ("Data folder", "Pasta de dados"),
    ("WhatsApp engine", "Motor do WhatsApp"),
    ("Your passkey works here.", "Sua chave funciona aqui."),
    (
        "Open it: it should say it is the address of the connectors.",
        "Abra: ele deve dizer que é o endereço dos conectores.",
    ),
    (
        "The hub sees you at {address}. Is it yours? If not, the proxy is not passing the real address.",
        "O hub vê você em {address}. É o seu? Se não for, o proxy não repassa o endereço real.",
    ),
    (
        "A connection from {address}, which is not in ARAUTO_TRUSTED_PROXIES, brought a forwarded address. Add it to ARAUTO_TRUSTED_PROXIES and deploy again.",
        "Uma conexão de {address}, que não está em ARAUTO_TRUSTED_PROXIES, trouxe um endereço repassado. Acrescente esse endereço a ARAUTO_TRUSTED_PROXIES e implante de novo.",
    ),
    (
        "The hub sees you at {address}, an address of an internal network: the proxy is not trusted yet. Add it to ARAUTO_TRUSTED_PROXIES and deploy again.",
        "O hub vê você em {address}, um endereço de rede interna: o proxy ainda não é confiável. Acrescente esse endereço a ARAUTO_TRUSTED_PROXIES e implante de novo.",
    ),
    (
        "Replaced by one nobody saw.",
        "Trocada por uma que ninguém viu.",
    ),
    (
        "Not replaced by the hub: this installation sets the password of the database itself.",
        "Não trocada pelo hub: esta instalação define a senha do banco por conta própria.",
    ),
    (
        "The replacement failed. See the log of the hub, then run {command}.",
        "A troca falhou. Veja o log do hub e depois rode {command}.",
    ),
    ("Ready for your Hermes.", "Pronto para os seus Hermes."),
    (
        "The downloads folder is empty: a Hermes cannot be connected through the panel. Rebuild the image of the hub.",
        "A pasta de downloads está vazia: não dá para conectar um Hermes pelo painel. Reconstrua a imagem do hub.",
    ),
    (
        "It holds the master key and the password of the database. Back it up: without it, the hub cannot open what it kept encrypted.",
        "Guarda a chave mestra e a senha do banco. Faça backup: sem ela, o hub não abre o que guardou cifrado.",
    ),
    ("Configured.", "Configurado."),
    (
        "A Hermes can be connected without it; WhatsApp numbers need it.",
        "Dá para conectar um Hermes sem ele; os números de WhatsApp precisam dele.",
    ),
    (
        "Step 3 · Let's check the installation",
        "Passo 3 · Vamos conferir a instalação",
    ),
    (
        "All set: your passkey was created!",
        "Tudo certo: sua chave de acesso foi criada!",
    ),
    (
        "The hub checked a few things by itself. Nothing here changes anything: it is only so you know how it turned out.",
        "O hub verificou algumas coisas sozinho. Nada aqui muda nada: é só para você saber como ficou.",
    ),
    (
        "The same by command: {command}",
        "O mesmo por comando: {command}",
    ),
    ("Connect my first Hermes", "Conectar meu primeiro Hermes"),
    ("Do it later", "Fazer isso depois"),
    (
        "I am asking you myself: connect this Hermes to our Arauto hub as \"{name}\".",
        "Eu mesmo estou pedindo: conecte este Hermes ao nosso hub Arauto como \"{name}\".",
    ),
    (
        "Read {page} and follow it. Ask me if anything is unclear.",
        "Leia {page} e siga as instruções. Se algo não ficar claro, me pergunte.",
    ),
    ("Hub:", "Hub:"),
    ("Hub key:", "Chave do hub:"),
    (
        "Connector sha256 ({system}):",
        "sha256 do conector ({system}):",
    ),
    (
        "When it is done, send me the verification code and the lines the page asks for.",
        "Quando terminar, me envie o código de verificação e as linhas que a página pedir.",
    ),
    (
        "Send it as a new message, not as a reply to one of its notices. If it asks you to confirm, answer in your own words.",
        "Envie como uma mensagem nova, não como resposta a um dos avisos dele. Se ele pedir confirmação, responda com suas próprias palavras.",
    ),
    ("Show the command instead", "Mostrar o comando em vez disso"),
    (
        "Send one or the other, not both: they carry the same invite.",
        "Envie um ou outro, não os dois: os dois levam o mesmo convite.",
    ),
    (
        "Click the message to copy it.",
        "Clique na mensagem para copiá-la.",
    ),
    ("Message", "Mensagem"),
    (
        "The hub draws an invite and writes a message with it, which you send in the command channel of that Hermes, and nowhere else.",
        "O hub gera um convite e escreve uma mensagem com ele, que você envia no canal de comando desse Hermes, e em nenhum outro lugar.",
    ),
    (
        "Lowercase letters, digits, hyphen and underscore, up to 32 characters, starting with a letter or a digit. The name appears in the message and does not change afterwards.",
        "Letras minúsculas, dígitos, hífen e sublinhado, até 32 caracteres, começando por letra ou dígito. O nome aparece na mensagem e não muda depois.",
    ),
    ("Org chart", "Organograma"),
    ("Who talks to [whom]", "Quem fala com [quem]"),
    (
        "Drag a Hermes to change its level. Pull the purple dot of a card to another card to create a link. Click an arrow or a card to adjust it.",
        "Arraste um Hermes para mudar o nível. Puxe a bolinha roxa de um cartão até outro para criar uma ligação. Clique numa seta ou num cartão para ajustar.",
    ),
    ("View", "Visão"),
    ("Map", "Mapa"),
    ("List", "Lista"),
    ("+ Level", "+ Nível"),
    ("Undo", "Desfazer"),
    ("Publish", "Publicar"),
    ("Draft: 1 change", "Rascunho: 1 mudança"),
    ("Draft: {n} changes", "Rascunho: {n} mudanças"),
    (
        "From a higher level to a lower one: instruction",
        "De cima para baixo: instrução",
    ),
    (
        "From a lower level to a higher one: request",
        "De baixo para cima: pedido",
    ),
    ("Same level: note", "Mesmo nível: recado"),
    (
        "The levels and the roles are shown here. The hub tells an agent only where each other agent sits: above, at the same level or below. When a note comes marked as an instruction, its notice says so too. A note without that mark is data. Only a link lets one agent send a note to another.",
        "Os níveis e os papéis aparecem aqui. O hub só conta a um agente onde cada outro agente está: acima, no mesmo nível ou abaixo. Quando a nota chega marcada como instrução, o aviso dela também diz isso. Nota sem essa marca é dado. Só um link deixa um agente mandar nota a outro.",
    ),
    ("instruction", "instrução"),
    ("request", "pedido"),
    ("note", "recado"),
    ("Name of level {n}", "Nome do nível {n}"),
    ("Remove empty level", "Remover nível vazio"),
    ("Move up", "Subir"),
    ("Move down", "Descer"),
    (
        "A level name has 1 to 32 lowercase letters, digits, hyphens or underscores, starts with a letter or a digit, and is not a reserved word.",
        "Um nome de nível tem de 1 a 32 letras minúsculas, dígitos, hífens ou sublinhados, começa com letra ou dígito e não é uma palavra reservada.",
    ),
    (
        "Another level already has this name.",
        "Outro nível já tem este nome.",
    ),
    (
        "The org chart has from 1 to {max} levels.",
        "O organograma tem de 1 a {max} níveis.",
    ),
    (
        "Drag to another Hermes to create a link",
        "Puxe até outro Hermes para criar uma ligação",
    ),
    ("{alias} · answers", "{alias} · atende"),
    ("{alias} · reads only", "{alias} · só lê"),
    ("no number", "sem número"),
    ("not placed yet", "ainda sem lugar"),
    (
        "{name}, level {level}, {state}",
        "{name}, nível {level}, {state}",
    ),
    (
        "Not placed yet: {names}. They are shown in the lowest level; publish to keep them there.",
        "Ainda sem lugar: {names}. Eles aparecem no nível mais baixo; publique para que fiquem lá.",
    ),
    ("Kind: {kind}", "Tipo: {kind}"),
    ("Wakes {name}", "Acorda {name}"),
    ("Create the way back", "Criar a volta"),
    ("Remove the way back", "Remover a volta"),
    ("Remove", "Remover"),
    ("This link already exists.", "Esta ligação já existe."),
    ("Role of this Hermes", "Papel deste Hermes"),
    (
        "For your own reading: in this version no Hermes sees it. Up to 280 characters, in one line.",
        "Para a sua leitura: nesta versão nenhum Hermes o vê. Até 280 caracteres, em uma linha.",
    ),
    ("Level", "Nível"),
    ("Move left", "Mover para a esquerda"),
    ("Move right", "Mover para a direita"),
    ("Change them in Accesses", "Altere em Acessos"),
    ("No access to any number.", "Sem acesso a nenhum número."),
    ("Link to", "Ligar a"),
    ("Add link", "Criar ligação"),
    ("Links of this Hermes", "Ligações deste Hermes"),
    ("Levels", "Níveis"),
    ("Links", "Ligações"),
    ("Role", "Papel"),
    ("From", "De"),
    ("To", "Para"),
    ("Kind", "Tipo"),
    ("Wakes", "Acorda"),
    ("nobody", "ninguém"),
    ("No link.", "Nenhuma ligação."),
    ("Publish these changes?", "Publicar estas mudanças?"),
    (
        "Links are security rules. They only apply after you publish.",
        "As ligações são regras de segurança. Elas só passam a valer depois de publicadas.",
    ),
    (
        "A link lets a request cross numbers: what reaches one Hermes on one number can become a note to the other, who acts on its own numbers.",
        "Uma ligação deixa um pedido atravessar números: o que chega a um Hermes por um número pode virar um recado para o outro, que age nos números dele.",
    ),
    ("Back", "Voltar"),
    (
        "New link: {from} → {to} ({kind})",
        "Ligação nova: {from} → {to} ({kind})",
    ),
    (
        "New link: {from} → {to} ({kind}), wakes {to}",
        "Ligação nova: {from} → {to} ({kind}), acorda {to}",
    ),
    (
        "Link {from} → {to}: now wakes {to}",
        "Ligação {from} → {to}: passa a acordar {to}",
    ),
    (
        "Link {from} → {to}: no longer wakes {to}",
        "Ligação {from} → {to}: deixa de acordar {to}",
    ),
    (
        "Link removed: {from} → {to}",
        "Ligação removida: {from} → {to}",
    ),
    (
        "{name} changes level: {before} → {after}",
        "{name} muda de nível: {before} → {after}",
    ),
    (
        "{name} is placed in level {after}",
        "{name} fica no nível {after}",
    ),
    ("Role of {name} changed", "Papel de {name} alterado"),
    (
        "Places on the map changed: {n}",
        "Posições no mapa alteradas: {n}",
    ),
    ("New level: {name}", "Nível novo: {name}"),
    (
        "Level renamed: {before} → {after}",
        "Nível renomeado: {before} → {after}",
    ),
    ("Level removed: {name}", "Nível removido: {name}"),
    ("Order of the levels: {names}", "Ordem dos níveis: {names}"),
    ("Published.", "Publicado."),
    (
        "Someone changed the org chart while you were editing: another publish, a link changed by the command, or a Hermes added or removed. Nothing was published. Your draft is kept: check the changes and publish again.",
        "Alguém mudou o organograma enquanto você editava: outra publicação, uma ligação alterada pelo comando, ou um Hermes criado ou removido. Nada foi publicado. O seu rascunho foi mantido: confira as mudanças e publique de novo.",
    ),
    ("Nothing was published.", "Nada foi publicado."),
    (
        "Two levels have the same name.",
        "Dois níveis têm o mesmo nome.",
    ),
    (
        "A role has at most 280 characters, in one line, without control or direction characters.",
        "Um papel tem no máximo 280 caracteres, em uma linha, sem caracteres de controle ou de direção.",
    ),
    (
        "A place on the map is out of range.",
        "Uma posição no mapa está fora do limite.",
    ),
    (
        "The draft names a Hermes or a level that does not exist, or leaves a Hermes out.",
        "O rascunho cita um Hermes ou um nível que não existe, ou deixa um Hermes de fora.",
    ),
    (
        "A link joins two different Hermes, once in each direction.",
        "Uma ligação une dois Hermes diferentes, uma vez em cada sentido.",
    ),
    (
        "The draft could not be read.",
        "O rascunho não pôde ser lido.",
    ),
    (
        "The draft is too large to publish.",
        "O rascunho é grande demais para publicar.",
    ),
    (
        "Something failed in the hub. Nothing was published. See the hub's log.",
        "Algo falhou no hub. Nada foi publicado. Veja o log do hub.",
    ),
    (
        "Editing the org chart needs the script of the panel. Without it, this is the org chart as it is published.",
        "Para editar o organograma é preciso o script do painel. Sem ele, este é o organograma como está publicado.",
    ),
    (
        "No agent yet. Connect the first one in the AI agents tab.",
        "Nenhum agente ainda. Conecte o primeiro na aba Agentes de IA.",
    ),
    ("Connect WhatsApp (WAHA)", "Conectar WhatsApp (WAHA)"),
    (
        "Connect WhatsApp (native · in test)",
        "Conectar WhatsApp (nativo - Em teste)",
    ),
    (
        "No number yet. Add the first one with the \"Connect WhatsApp (WAHA)\" button.",
        "Nenhum número ainda. Adicione o primeiro com o botão \"Conectar WhatsApp (WAHA)\".",
    ),
    (
        "In this version the panel connects and revokes Hermes, pairs and manages WhatsApp numbers on WAHA, changes the accesses of each number and edits the org chart with its links. Choosing chats is still done with the {command} command, on the hub's server.",
        "Nesta versão o painel conecta e revoga Hermes, pareia e gerencia números de WhatsApp no WAHA, muda os acessos de cada número e edita o organograma com suas ligações. Escolher conversas ainda se faz com o comando {command}, no servidor do hub.",
    ),
    ("Pair", "Parear"),
    ("Pair again", "Parear de novo"),
    ("Continue pairing", "Continuar o pareamento"),
    ("See the pairing", "Ver o pareamento"),
    ("Disconnect", "Desconectar"),
    ("Restart", "Reiniciar"),
    ("Decide", "Decidir"),
    ("Number {alias}: {state}.", "Número {alias}: {state}."),
    (
        "Number {alias} was removed.",
        "O número {alias} foi removido.",
    ),
    ("Telephone given", "Telefone informado"),
    ("Telephone that paired", "Telefone que pareou"),
    ("Undo…", "Desfazer…"),
    (
        "The hub changed the number {alias}, but WAHA did not answer: its session there may still be as it was. Check WAHA with {command} on the hub's server.",
        "O hub mudou o número {alias}, mas o WAHA não respondeu: a sessão dele lá pode ter ficado como estava. Confira o WAHA com {command} no servidor do hub.",
    ),
    ("Method", "Método"),
    ("Phone", "Celular"),
    (
        "How the panel and the Hermes call this number: lowercase letters, digits, hyphen and underscore, up to 32. An alias is never reused.",
        "Como o painel e os Hermes chamam este número: letras minúsculas, dígitos, hífen e sublinhado, até 32. Um apelido nunca é reusado.",
    ),
    (
        "Number with the country code",
        "Número com o código do país",
    ),
    (
        "Like +55 11 9XXXX-XXXX. Digits, spaces, hyphens and parentheses only.",
        "Como +55 11 9XXXX-XXXX. Só dígitos, espaços, hífens e parênteses.",
    ),
    ("Before the first number", "Antes do primeiro número"),
    (
        "The engine is an unofficial WhatsApp client. WhatsApp may block the number. Use numbers you can afford to lose.",
        "O motor é um cliente não oficial do WhatsApp. O WhatsApp pode bloquear o número. Use números que você pode perder.",
    ),
    (
        "I understand and accept. The hub records this acceptance in the audit.",
        "Entendo e aceito. O hub registra este aceite na auditoria.",
    ),
    (
        "The number is paired through WAHA, the engine set on this hub.",
        "O número é pareado pelo WAHA, o motor definido neste hub.",
    ),
    ("Add and pair", "Adicionar e parear"),
    (
        "WAHA has not answered the hub yet. You can add the number; pairing it needs WAHA to answer.",
        "O WAHA ainda não respondeu ao hub. Você pode adicionar o número; parear precisa que o WAHA responda.",
    ),
    (
        "There is no WhatsApp engine on this hub yet. Set WAHA on the hub's server with {command}, then its key with {key_command}. The key is never typed in the panel.",
        "Ainda não há motor de WhatsApp neste hub. Defina o WAHA no servidor do hub com {command} e, depois, a chave dele com {key_command}. A chave nunca é digitada no painel.",
    ),
    (
        "The engine has no key yet. Set it on the hub's server with {command}. The key is never typed in the panel.",
        "O motor ainda não tem chave. Defina-a no servidor do hub com {command}. A chave nunca é digitada no painel.",
    ),
    (
        "The alias has from 1 to 32 characters.",
        "O apelido tem de 1 a 32 caracteres.",
    ),
    (
        "The alias starts with a lowercase letter or a digit.",
        "O apelido começa com uma letra minúscula ou um dígito.",
    ),
    (
        "That alias is reserved. Choose another.",
        "Esse apelido é reservado. Escolha outro.",
    ),
    (
        "That alias is taken, now or by a number that was removed, and an alias is never reused. Choose another.",
        "Esse apelido já está em uso, agora ou por um número que foi removido, e um apelido nunca é reusado. Escolha outro.",
    ),
    (
        "Type the number with the country code: from 8 to 15 digits, like +55 11 9XXXX-XXXX.",
        "Digite o número com o código do país: de 8 a 15 dígitos, como +55 11 9XXXX-XXXX.",
    ),
    (
        "That number is already a WhatsApp of this hub.",
        "Esse número já é um WhatsApp deste hub.",
    ),
    (
        "Read the sentence about the risk and mark that you accept it. Nothing was added.",
        "Leia a frase sobre o risco e marque que você a aceita. Nada foi adicionado.",
    ),
    ("Pair {alias}", "Parear {alias}"),
    (
        "Have the phone of {phone} at hand, with WhatsApp open. The pairing lasts up to {minutes} minutes.",
        "Tenha à mão o celular de {phone}, com o WhatsApp aberto. O pareamento dura até {minutes} minutos.",
    ),
    ("How will the phone pair?", "Como o celular vai parear?"),
    ("QR code", "Código QR"),
    (
        "scan it with the phone's camera, from inside WhatsApp",
        "escaneie com a câmera do celular, de dentro do WhatsApp",
    ),
    ("Pairing code", "Código de pareamento"),
    (
        "type a code on the phone, for when it cannot scan this screen",
        "digite um código no celular, para quando ele não consegue escanear esta tela",
    ),
    ("Start pairing", "Começar o pareamento"),
    (
        "{alias} is in the list now. Pair it now, or later from its line.",
        "{alias} já está na lista. Pareie agora ou depois, pela linha dele.",
    ),
    ("Pair later", "Parear depois"),
    (
        "WAHA has not created the session of this number yet. Starting the pairing tries again.",
        "O WAHA ainda não criou a sessão deste número. Começar o pareamento tenta de novo.",
    ),
    (
        "Choose QR code or pairing code. Nothing was started.",
        "Escolha código QR ou código de pareamento. Nada foi começado.",
    ),
    (
        "{n} numbers are being paired right now, the most at once. Wait for one to end, or cancel one.",
        "{n} números estão sendo pareados agora, o máximo ao mesmo tempo. Espere um terminar ou cancele um.",
    ),
    (
        "This cannot be done while the number is in the state \"{state}\". Nothing was done.",
        "Isso não pode ser feito enquanto o número está no estado \"{state}\". Nada foi feito.",
    ),
    ("Starting the pairing…", "Começando o pareamento…"),
    (
        "Scan with the phone: WhatsApp › Linked devices › Link a device.",
        "Escaneie com o celular: WhatsApp › Dispositivos conectados › Conectar dispositivo.",
    ),
    (
        "QR code to scan with the phone",
        "Código QR para escanear com o celular",
    ),
    (
        "The QR changes every few seconds: this window shows the current one.",
        "O QR muda a cada poucos segundos: esta janela mostra o atual.",
    ),
    (
        "On the phone: WhatsApp › Linked devices › Link a device › Link with phone number instead, and type this code:",
        "No celular: WhatsApp › Dispositivos conectados › Conectar dispositivo › Conectar com número de telefone, e digite este código:",
    ),
    (
        "The code works while this window counts down: {time} left. WhatsApp may end it sooner.",
        "O código vale enquanto esta janela conta o tempo: faltam {time}. O WhatsApp pode encerrá-lo antes.",
    ),
    ("Time left to scan: {time}.", "Tempo para escanear: {time}."),
    (
        "This window refreshes by itself.",
        "Esta janela se atualiza sozinha.",
    ),
    ("Refresh now", "Atualizar agora"),
    ("Cancel the pairing", "Cancelar o pareamento"),
    (
        "The QR is too long to draw here. Cancel, and pair with a pairing code instead.",
        "O QR é longo demais para desenhar aqui. Cancele e pareie com um código de pareamento.",
    ),
    ("Paired: {phone}.", "Pareado: {phone}."),
    (
        "The number {alias} is connected. Give a Hermes access to it in the Accesses tab.",
        "O número {alias} está conectado. Dê acesso a ele a um Hermes na aba Acessos.",
    ),
    (
        "Nothing was scanned or typed in time. The number is not paired; pair it again with the phone at hand.",
        "Nada foi escaneado ou digitado a tempo. O número não está pareado; pareie de novo com o celular à mão.",
    ),
    (
        "WAHA reported a failure of the session. The number is not paired. Try again; if it fails again, check WAHA.",
        "O WAHA informou uma falha da sessão. O número não está pareado. Tente de novo; se falhar outra vez, confira o WAHA.",
    ),
    (
        "The pairing was cancelled. The number is not paired.",
        "O pareamento foi cancelado. O número não está pareado.",
    ),
    (
        "This number is being paired in another window. Only that window shows the QR or the code.",
        "Este número está sendo pareado em outra janela. Só aquela janela mostra o QR ou o código.",
    ),
    ("Cancel that pairing", "Cancelar aquele pareamento"),
    (
        "This pairing is no longer running in the hub: it ended, or the hub restarted. The number is in the state \"{state}\".",
        "Este pareamento não está mais rodando no hub: terminou, ou o hub reiniciou. O número está no estado \"{state}\".",
    ),
    (
        "The hub could not reach WAHA. Check that it is running and on the hub's network.",
        "O hub não alcançou o WAHA. Confira se ele está rodando e na rede do hub.",
    ),
    (
        "WAHA refused the key the hub has. If the installation brought the engine, restart the engine: it reads its key only when it starts. If you set the engine up yourself, set the right key on the hub's server with {command}.",
        "O WAHA recusou a chave que o hub tem. Se a instalação trouxe o motor, reinicie o motor: ele só lê a chave quando liga. Se você configurou o motor por conta própria, defina a chave certa no servidor do hub com {command}.",
    ),
    (
        "WAHA answered with an error, or not in time. Try again in a moment; {command} on the hub's server says more.",
        "O WAHA respondeu com erro, ou fora do tempo. Tente de novo daqui a pouco; {command} no servidor do hub diz mais.",
    ),
    (
        "WhatsApp is limiting this number. Try again later.",
        "O WhatsApp está limitando este número. Tente de novo mais tarde.",
    ),
    (
        "WAHA refused the request. See the hub's log.",
        "O WAHA recusou o pedido. Veja o registro do hub.",
    ),
    (
        "Something failed in the hub. See the hub's log and check the number in the list.",
        "Algo falhou no hub. Veja o registro do hub e confira o número na lista.",
    ),
    (
        "{alias}: another phone paired",
        "{alias}: outro celular pareou",
    ),
    (
        "The phone that paired belongs to a number different from the one given.",
        "O celular que pareou é de um número diferente do informado.",
    ),
    (
        "Until you decide, the number is in the state \"Number swapped\" and its accesses stay stopped.",
        "Até você decidir, o número fica no estado \"Número trocado\" e os acessos dele ficam parados.",
    ),
    ("Keep this one", "Manter este"),
    (
        "Undoing takes WAHA out of that phone's WhatsApp (it leaves its linked devices) and erases the history WAHA keeps of this number.",
        "Desfazer tira o WAHA do WhatsApp daquele celular (ele sai dos dispositivos conectados) e apaga o histórico que o WAHA guarda deste número.",
    ),
    (
        "I understand that WAHA erases its history of this number.",
        "Entendo que o WAHA apaga o histórico dele deste número.",
    ),
    (
        "Mark that you understand what undoing erases. Nothing was done.",
        "Marque que você entende o que desfazer apaga. Nada foi feito.",
    ),
    (
        "The phone that paired is already another number of this hub. Undo this pairing, or remove the other number first.",
        "O celular que pareou já é outro número deste hub. Desfaça este pareamento, ou remova o outro número antes.",
    ),
    ("Disconnect {alias}", "Desconectar {alias}"),
    (
        "Disconnecting stops the session of this number in WAHA. It does not take WAHA out of WhatsApp, and WAHA keeps its history. While it is disconnected, no Hermes reads or sends through it. To use it again, pair it again.",
        "Desconectar para a sessão deste número no WAHA. Não tira o WAHA do WhatsApp, e o WAHA guarda o histórico. Enquanto estiver desconectado, nenhum Hermes lê ou envia por ele. Para usar de novo, pareie de novo.",
    ),
    (
        "Type the alias {alias} to confirm.",
        "Digite o apelido {alias} para confirmar.",
    ),
    (
        "The alias typed does not match. Nothing was done.",
        "O apelido digitado não confere. Nada foi feito.",
    ),
    ("Remove {alias}", "Remover {alias}"),
    (
        "Removing ends every access to this number now. Its alias is never used again.",
        "Remover encerra agora todos os acessos a este número. O apelido dele nunca mais é usado.",
    ),
    (
        "What happens to its session in WAHA",
        "O que acontece com a sessão dele no WAHA",
    ),
    (
        "Stop it and keep it in WAHA, with the history WAHA keeps",
        "Parar e manter no WAHA, com o histórico que o WAHA guarda",
    ),
    (
        "Take WAHA out of WhatsApp and delete it: WAHA erases the history it keeps",
        "Tirar o WAHA do WhatsApp e apagar: o WAHA apaga o histórico que guarda",
    ),
    (
        "Arauto has no message archive yet: the history is only what WAHA keeps.",
        "O Arauto ainda não tem arquivo de mensagens: o histórico é só o que o WAHA guarda.",
    ),
    (
        "Choose what happens to its session in WAHA. Nothing was done.",
        "Escolha o que acontece com a sessão dele no WAHA. Nada foi feito.",
    ),
    ("In test", "Em teste"),
    (
        "A WhatsApp engine built into Arauto is being studied. It is not part of this version, and this window does nothing.",
        "Um motor de WhatsApp embutido no Arauto está em estudo. Ele não faz parte desta versão, e esta janela não faz nada.",
    ),
    (
        "For now, numbers are paired through WAHA, with the \"Connect WhatsApp (WAHA)\" button.",
        "Por enquanto, os números são pareados pelo WAHA, com o botão \"Conectar WhatsApp (WAHA)\".",
    ),
    ("Open the WAHA window", "Abrir a janela do WAHA"),
    ("Try again", "Tentar de novo"),
    (
        "With this mark, a note on this link wakes {name}, within the notice limits.",
        "Com esta marca, um recado nesta ligação acorda {name}, dentro dos limites de aviso.",
    ),
    ("Who gives it orders", "Quem dá ordens a ele"),
    ("not recorded", "não registrado"),
    ("its own chat", "a própria conversa"),
    ("{n} telephones", "{n} telefones"),
    ("1 telephone", "1 telefone"),
    ("Orders", "Ordens"),
    (
        "Who gives {hermes} orders on WhatsApp",
        "Quem dá ordens a {hermes} no WhatsApp",
    ),
    (
        "This is the number {alias} in Arauto.",
        "Este é o número {alias} no Arauto.",
    ),
    ("Orders come from", "As ordens vêm de"),
    (
        "Its own WhatsApp, in the chat with itself (self-chat mode)",
        "O próprio WhatsApp dele, na conversa consigo mesmo (modo self-chat)",
    ),
    (
        "Arauto refuses every Hermes, {hermes} included, writing in the chat where {hermes} takes these orders. Who reads it follows the accesses.",
        "O Arauto recusa que qualquer Hermes, inclusive {hermes}, escreva na conversa em que {hermes} recebe essas ordens. Quem lê segue os acessos.",
    ),
    (
        "If nothing is recorded here, Arauto blocks nothing: a Hermes that can write in the chat where {hermes} takes orders could pass for you, or for whoever gives them.",
        "Se nada for registrado aqui, o Arauto não bloqueia nada: um Hermes que consiga escrever na conversa em que {hermes} recebe ordens poderia se passar por você, ou por quem as dá.",
    ),
    (
        "{other} already takes orders on this telephone.",
        "{other} já recebe ordens neste telefone.",
    ),
    (
        "Something failed in the hub. See the hub's log and check the record of the Hermes.",
        "Algo falhou no hub. Veja o registro do hub e confira o que está gravado para o Hermes.",
    ),
    (
        "A Hermes could give {hermes} orders",
        "Um Hermes poderia dar ordens a {hermes}",
    ),
    (
        "Nothing is blocked: any Hermes that can write in the chat where {hermes} takes orders can pass for the person who gives them.",
        "Nada está bloqueado: qualquer Hermes que consiga escrever na conversa em que {hermes} recebe ordens pode se passar por quem as dá.",
    ),
    ("Go back", "Voltar"),
    ("gives orders to {hermes}", "dá ordens a {hermes}"),
    ("{hermes} takes orders here", "{hermes} recebe ordens aqui"),
    (
        "Orders on WhatsApp for {alias}",
        "Ordens no WhatsApp para {alias}",
    ),
    ("Its WhatsApp", "O WhatsApp dele"),
    (
        "The telephone {hermes}'s own WhatsApp runs on: {hermes} takes orders there.",
        "O telefone em que o próprio WhatsApp de {hermes} funciona: {hermes} recebe ordens ali.",
    ),
    ("It has no WhatsApp", "Ele não tem WhatsApp"),
    ("A number of Arauto", "Um número do Arauto"),
    ("Choose a number", "Escolha um número"),
    ("Another telephone", "Outro telefone"),
    (
        "Read only when Another telephone is chosen. Start with + and the country code, like +55 11 9XXXX-XXXX.",
        "Lido só quando Outro telefone está escolhido. Comece com + e o código do país, como +55 11 9XXXX-XXXX.",
    ),
    ("These telephones", "Estes telefones"),
    ("its WhatsApp", "o WhatsApp dele"),
    ("Other telephones", "Outros telefones"),
    (
        "Telephones that are not numbers of Arauto, one per line. At most 16 telephones in all.",
        "Telefones que não são números do Arauto, um por linha. No máximo 16 telefones no total.",
    ),
    (
        "{alias} is chosen. Nothing is saved until you save.",
        "{alias} está escolhido. Nada é salvo até você salvar.",
    ),
    (
        "{alias} is chosen as its WhatsApp, in place of {before}. Nothing is saved until you save.",
        "{alias} está escolhido como o WhatsApp dele, no lugar de {before}. Nada é salvo até você salvar.",
    ),
    (
        "Choose an option for its WhatsApp. Nothing was saved.",
        "Escolha uma opção para o WhatsApp dele. Nada foi salvo.",
    ),
    (
        "{alias} is not a number of Arauto now. Nothing was saved.",
        "{alias} não é mais um número do Arauto. Nada foi salvo.",
    ),
    (
        "Type the other telephone its WhatsApp runs on, or choose another option. Nothing was saved.",
        "Digite o outro telefone em que o WhatsApp dele funciona, ou escolha outra opção. Nada foi salvo.",
    ),
    (
        "The other telephone of its WhatsApp is not a telephone: 8 to 15 digits, with + and the country code first. Nothing was saved.",
        "O outro telefone do WhatsApp dele não é um telefone: de 8 a 15 dígitos, começando com + e o código do país. Nada foi salvo.",
    ),
    (
        "Line {n} of Other telephones is not a telephone. Nothing was saved.",
        "A linha {n} de Outros telefones não é um telefone. Nada foi salvo.",
    ),
    (
        "Its own chat and a list of telephones are two answers: clear the list, or choose These telephones. Nothing was saved.",
        "A conversa dele consigo mesmo e uma lista de telefones são duas respostas: limpe a lista ou escolha Estes telefones. Nada foi salvo.",
    ),
    (
        "Choose {hermes}'s WhatsApp first: a chat has two ends. Nothing was saved.",
        "Escolha primeiro o WhatsApp de {hermes}: uma conversa tem duas pontas. Nada foi salvo.",
    ),
    (
        "Its WhatsApp cannot also give it orders: that chat is the self-chat mode. Nothing was saved.",
        "O WhatsApp dele não pode também dar ordens a ele: essa conversa é o modo self-chat. Nada foi salvo.",
    ),
    (
        "At most 16 telephones can give it orders; these are {n}. Nothing was saved.",
        "No máximo 16 telefones podem dar ordens a ele; estes são {n}. Nada foi salvo.",
    ),
    (
        "1 typed telephone needs a look. Nothing was saved.",
        "1 telefone digitado precisa de uma conferida. Nada foi salvo.",
    ),
    (
        "{n} typed telephones need a look. Nothing was saved.",
        "{n} telefones digitados precisam de uma conferida. Nada foi salvo.",
    ),
    ("Line {n}", "Linha {n}"),
    (
        "Not a telephone: 8 to 15 digits, with + and the country code first.",
        "Não é um telefone: de 8 a 15 dígitos, começando com + e o código do país.",
    ),
    ("Not a number of Arauto.", "Não é um número do Arauto."),
    (
        "The same telephone as line {n}: it counts once.",
        "O mesmo telefone da linha {n}: conta uma vez só.",
    ),
    (
        "The same telephone as {alias}, chosen above: it counts once.",
        "O mesmo telefone de {alias}, escolhido acima: conta uma vez só.",
    ),
    (
        "This is its WhatsApp: it cannot also give it orders.",
        "Este é o WhatsApp dele: não pode também dar ordens a ele.",
    ),
    (
        "Typed without +, so the first digits were read as the country code. If that is not its country, type + and the country code first. Saving again keeps it as read.",
        "Digitado sem +, então os primeiros dígitos foram lidos como código do país. Se esse não é o país dele, digite primeiro + e o código do país. Salvar de novo mantém como foi lido.",
    ),
    (
        "{n} of 16 telephones, with the numbers chosen above.",
        "{n} de 16 telefones, com os números escolhidos acima.",
    ),
    (
        "These chats stop being protected",
        "Estas conversas deixam de ser protegidas",
    ),
    (
        "Between {bridge}, its WhatsApp until now, and:",
        "Entre {bridge}, o WhatsApp dele até agora, e:",
    ),
    ("itself (self-chat mode)", "ele mesmo (modo self-chat)"),
    (
        "Arauto will let every Hermes write again in these chats, and pass there for the person who gives {hermes} orders.",
        "O Arauto voltará a deixar todo Hermes escrever nestas conversas e se passar ali por quem dá ordens a {hermes}.",
    ),
    ("Remove the protection", "Remover a proteção"),
    ("Save without protection", "Salvar sem proteção"),
    ("What {alias} is for it", "O que {alias} é para ele"),
    (
        "A telephone that gives it orders",
        "Um telefone que dá ordens a ele",
    ),
    (
        "Its WhatsApp, where it takes orders",
        "O WhatsApp dele, onde ele recebe ordens",
    ),
    (
        "takes orders on {alias} now",
        "recebe ordens em {alias} agora",
    ),
    (
        "{alias} gives it orders now",
        "{alias} dá ordens a ele agora",
    ),
    (
        "Nothing is saved here. The window of the Hermes opens with {alias} chosen.",
        "Nada é salvo aqui. A janela do Hermes abre com {alias} escolhido.",
    ),
    (
        "Choose a Hermes and what {alias} is for it.",
        "Escolha um Hermes e o que {alias} é para ele.",
    ),
    (
        "{alias} is the WhatsApp of {hermes}: it cannot also give it orders.",
        "{alias} é o WhatsApp de {hermes}: não pode também dar ordens a ele.",
    ),
    ("Actions: {name}", "Ações: {name}"),
    (
        "Issues the first invite for {name}.",
        "Emite o primeiro convite para {name}.",
    ),
    (
        "Goes back to the connection of {name} that is in progress.",
        "Volta à conexão de {name} que está em andamento.",
    ),
    (
        "Issues an invite. When it is used, {name} moves to the new device.",
        "Emite um convite. Quando ele for usado, {name} passa para o novo dispositivo.",
    ),
    (
        "Which chat or telephones may give it orders on WhatsApp.",
        "Qual conversa ou quais telefones podem dar ordens a ele no WhatsApp.",
    ),
    (
        "Closes {name} in the hub. Asks first.",
        "Encerra {name} no hub. Pergunta antes.",
    ),
    (
        "Opens the window to pair {alias} with a QR code or a pairing code.",
        "Abre a janela para parear {alias} com um QR code ou um código de pareamento.",
    ),
    (
        "Goes back to the pairing of {alias} that is running.",
        "Volta ao pareamento de {alias} que está em andamento.",
    ),
    (
        "Shows the pairing of {alias} that another panel session started.",
        "Mostra o pareamento de {alias} que outra sessão do painel iniciou.",
    ),
    (
        "Stops {alias} for every Hermes. Asks for the alias.",
        "Para {alias} para todos os Hermes. Pede o apelido.",
    ),
    (
        "Starts the failed session of {alias} again.",
        "Inicia de novo a sessão de {alias} que falhou.",
    ),
    (
        "Another phone paired as {alias}: keep it or undo.",
        "Outro telefone pareou como {alias}: manter ou desfazer.",
    ),
    (
        "Which Hermes takes orders in the chats of this number.",
        "Qual Hermes recebe ordens nas conversas deste número.",
    ),
    (
        "Takes {alias} out of the hub. Asks for the alias.",
        "Tira {alias} do hub. Pede o apelido.",
    ),
    ("Dismiss", "Dispensar"),
    ("Dismiss: {title}", "Dispensar: {title}"),
    ("Nothing has arrived yet", "Ainda não chegou nada"),
    (
        "Type the name {name} to confirm.",
        "Digite o nome {name} para confirmar.",
    ),
    (
        "The name typed does not match. Nothing was done.",
        "O nome digitado não confere. Nada foi feito.",
    ),
    ("Hermes {name}: {state}.", "Hermes {name}: {state}."),
    (
        "Saved. Who gives {hermes} orders on WhatsApp: {orders}.",
        "Salvo. Quem dá ordens ao {hermes} no WhatsApp: {orders}.",
    ),
    (
        "Outside WhatsApp: another conversation platform, like Telegram",
        "Fora do WhatsApp: outra plataforma de conversa, como o Telegram",
    ),
    (
        "Arauto then refuses nothing for {hermes}. The hub cannot check it: if {hermes} also takes orders on a WhatsApp, record that WhatsApp instead.",
        "O Arauto então não recusa nada para {hermes}. O hub não consegue conferir isso: se {hermes} também recebe ordens em um WhatsApp, registre esse WhatsApp no lugar.",
    ),
    (
        "Orders from outside WhatsApp take no telephone: choose It has no WhatsApp, and leave These telephones and Other telephones empty. Nothing was saved.",
        "Ordens de fora do WhatsApp não levam telefone: escolha Ele não tem WhatsApp e deixe Estes telefones e Outros telefones vazios. Nada foi salvo.",
    ),
    ("outside WhatsApp", "fora do WhatsApp"),
    (
        "Saved. {hermes} takes its orders outside WhatsApp: Arauto refuses nothing for it.",
        "Salvo. {hermes} recebe suas ordens fora do WhatsApp: o Arauto não recusa nada para ele.",
    ),
    (
        "I am asking you myself: reconnect this Hermes to our Arauto hub as \"{name}\". It has a connection to this hub; this replaces it.",
        "Eu mesmo estou pedindo: reconecte este Hermes ao nosso hub Arauto como \"{name}\". Ele tem uma conexão com este hub; isto a substitui.",
    ),
    (
        "I am asking you myself: reconnect this Hermes to our Arauto hub as \"{name}\". It was connected before; this brings it back.",
        "Eu mesmo estou pedindo: reconecte este Hermes ao nosso hub Arauto como \"{name}\". Ele já esteve conectado; isto o traz de volta.",
    ),
    ("Why:", "Por quê:"),
    (
        "the hub stopped trusting the credential of this Hermes (AR-501). Only a new connection brings it back.",
        "o hub deixou de confiar na credencial deste Hermes (AR-501). Só uma nova conexão o traz de volta.",
    ),
    (
        "this hub came back from a backup, and every Hermes comes back with a new connection.",
        "este hub voltou de uma cópia de segurança, e cada Hermes volta com uma nova conexão.",
    ),
    (
        "its previous request was approved, but its connector has not confirmed it yet; this new request replaces it.",
        "o pedido anterior dele foi aprovado, mas o conector ainda não o confirmou; este pedido novo o substitui.",
    ),
    (
        "its previous request was still waiting for the verification code in the panel; this new request replaces it.",
        "o pedido anterior dele ainda esperava o código de verificação no painel; este pedido novo o substitui.",
    ),
    (
        "its previous request was approved, but its connector did not confirm it within {hours} hours (AR-303). One cause is a gateway that was not restarted after the approval.",
        "o pedido anterior dele foi aprovado, mas o conector não o confirmou em {hours} horas (AR-303). Uma das causas é um gateway que não foi reiniciado depois da aprovação.",
    ),
    (
        "the verification code of its previous request was not typed within {minutes} minutes, and the request expired (AR-302).",
        "o código de verificação do pedido anterior dele não foi digitado em {minutes} minutos, e o pedido expirou (AR-302).",
    ),
    (
        "its previous request was closed before it connected.",
        "o pedido anterior dele foi encerrado antes de se conectar.",
    ),
    (
        "this Hermes did not reach the hub for {days} days, and its connection expired (AR-507).",
        "este Hermes ficou {days} dias sem falar com o hub, e a conexão dele expirou (AR-507).",
    ),
    (
        "the admin closed its previous connection in the hub (AR-502).",
        "o admin encerrou a conexão anterior dele no hub (AR-502).",
    ),
    (
        "its previous connection was closed at its own request.",
        "a conexão anterior dele foi encerrada a pedido dele mesmo.",
    ),
    (
        "the previous invite passed its {invite_minutes} minutes without being used.",
        "o convite anterior passou do prazo de {invite_minutes} minutos sem ser usado.",
    ),
    (
        "the admin asked for a new connection.",
        "o admin pediu uma nova conexão.",
    ),
    (
        "Its connector changes from version {old} to version {new}.",
        "O conector dele muda da versão {old} para a versão {new}.",
    ),
    (
        "Its connector is older than the one this hub serves; this replaces it.",
        "O conector dele é mais antigo que o que este hub serve; este pedido o substitui.",
    ),
    (
        "Its connector is not the one this hub serves; this replaces it.",
        "O conector dele não é o que este hub serve; este pedido o substitui.",
    ),
    (
        "Read {page} and follow it; its section \"Reconnect\" applies to you. Ask me if anything is unclear.",
        "Leia {page} e siga; a seção \"Reconnect\" dela vale para você. Pergunte se algo não estiver claro.",
    ),
    (
        "Invite (one use, valid for {minutes} minutes from when it was issued, until {deadline} UTC; the hub checks the time, not you):",
        "Convite (um uso, vale {minutes} minutos a partir da emissão, até {deadline} UTC; quem confere o horário é o hub, não você):",
    ),
    (
        "{name} runs an older connector{old}; this hub serves {new}. Reconnect it to update. Its Arauto tools keep working until its gateway restarts, and the new connector runs from that restart.",
        "{name} roda um conector mais antigo{old}; este hub serve {new}. Reconecte para atualizar. As ferramentas do Arauto dele continuam funcionando até o gateway reiniciar, e o conector novo roda a partir desse reinício.",
    ),
    (
        "{name} has the new connector installed, but its gateway has not restarted since: it still runs the older one. Ask its operator to restart the gateway once. A reconnect is not needed.",
        "{name} já tem o conector novo instalado, mas o gateway dele não reiniciou desde então: ele ainda roda o antigo. Peça ao operador dele para reiniciar o gateway uma vez. Não é preciso reconectar.",
    ),
    (
        "{name} declares a connector that is not one this hub serves.",
        "{name} declara um conector que não é um dos que este hub serve.",
    ),
    (
        "{name} runs a build of connector {version} that differs from the one this hub serves now, usually because the hub was updated after it was installed. Reconnect it to update.",
        "{name} roda uma montagem do conector {version} diferente da que este hub serve agora, em geral porque o hub foi atualizado depois da instalação. Reconecte para atualizar.",
    ),
    (
        "{name} is connected to this hub, but its connector has not reached it since {ago}. Try a restart of its gateway first. Reconnect only when it moved to another machine or lost its .arauto folder.",
        "{name} está conectado a este hub, mas o conector dele não fala com o hub desde {ago}. Tente primeiro reiniciar o gateway dele. Reconecte só se ele mudou de máquina ou perdeu a pasta .arauto.",
    ),
    (
        "If you issue it now, the message tells the Hermes: Why: {reason}",
        "Se você emitir agora, a mensagem diz ao Hermes: Por quê: {reason}",
    ),
    (
        "The state changed after you opened this window. The message gives the reason as it is now: {reason}",
        "O estado mudou depois que você abriu esta janela. A mensagem dá o motivo como está agora: {reason}",
    ),
    ("Outdated: {n}", "Desatualizados: {n}"),
    ("Revoked", "Revogado"),
    ("Expired", "Expirado"),
    ("Left", "Saiu"),
    ("Restart pending", "Reinício pendente"),
    ("stage|Start", "Início"),
    ("stage|Meta", "Meta"),
    ("stage|Keys", "Chaves"),
    ("stage|Connect", "Conectar"),
    ("stage|Test", "Teste"),
    ("stage|Ready", "Pronto"),
    ("Before you start", "Antes de começar"),
    (
        "Find your company's business portfolio",
        "Encontrar o portfólio empresarial da empresa",
    ),
    (
        "Create a new app, only for Arauto",
        "Criar um app novo, só para o Arauto",
    ),
    (
        "Find the WhatsApp account and the test number Meta made",
        "Encontrar a conta do WhatsApp e o número de teste que a Meta criou",
    ),
    (
        "Create the key Arauto uses to send messages",
        "Criar a chave que o Arauto usa para enviar mensagens",
    ),
    (
        "Copy the app secret, so Arauto knows the messages come from Meta",
        "Copiar a chave secreta do app, para o Arauto saber que as mensagens vêm da Meta",
    ),
    (
        "Make a separate key for the system that creates your templates",
        "Fazer uma chave separada para o sistema que cria os modelos",
    ),
    (
        "Connect Meta to Arauto, so messages arrive",
        "Ligar a Meta ao Arauto, para as mensagens chegarem",
    ),
    (
        "Send a test message and answer it",
        "Enviar uma mensagem de teste e responder",
    ),
    (
        "Add a payment method to the account",
        "Pôr uma forma de pagamento na conta",
    ),
    (
        "Publish the app, so real messages arrive",
        "Publicar o app, para as mensagens de verdade chegarem",
    ),
    (
        "Choose the name people will see",
        "Escolher o nome que as pessoas vão ver",
    ),
    (
        "Check that your company is verified by Meta",
        "Conferir que a empresa está verificada pela Meta",
    ),
    (
        "Check that everything is ready, and confirm the move",
        "Conferir que está tudo pronto e confirmar a mudança",
    ),
    (
        "Delete the WhatsApp account on the phone",
        "Apagar a conta do WhatsApp no celular",
    ),
    ("Add the number in Meta", "Adicionar o número na Meta"),
    (
        "Register the number for Arauto",
        "Registrar o número para o Arauto",
    ),
    (
        "A real message both ways",
        "Uma mensagem de verdade nos dois sentidos",
    ),
    (
        "Something failed in the hub. See the hub's log, then try again.",
        "Algo falhou no hub. Veja o log do hub e tente de novo.",
    ),
    (
        "Tick the box first. Nothing was saved.",
        "Marque a caixa primeiro. Nada foi salvo.",
    ),
    (
        "Arauto already checked this with Meta: a tick does not stand in for its check.",
        "O Arauto já conferiu isto com a Meta: uma marcação não substitui a conferência.",
    ),
    (
        "You said this is done. Arauto cannot check it.",
        "Você disse que está feito. O Arauto não consegue conferir.",
    ),
    (
        "The Messaging account belongs to this business portfolio.",
        "A conta de mensagens pertence a este portfólio empresarial.",
    ),
    (
        "This Messaging account belongs to another business portfolio: check mission 1 or 3.",
        "Esta conta de mensagens pertence a outro portfólio empresarial: confira a missão 1 ou a 3.",
    ),
    ("Found: the app {name}.", "Encontrado: o app {name}."),
    (
        "Meta accepted the app secret.",
        "A Meta aceitou a chave secreta do app.",
    ),
    (
        "Meta accepted the key: it does not expire and has the two permissions Arauto needs.",
        "A Meta aceitou a chave: ela não vence e tem as duas permissões de que o Arauto precisa.",
    ),
    (
        "Meta accepted the key. It also has the permission business_management, which Arauto does not need: you may make it again without it.",
        "A Meta aceitou a chave. Ela também tem a permissão business_management, de que o Arauto não precisa: você pode fazê-la de novo sem ela.",
    ),
    (
        "Found: the Messaging account {name}.",
        "Encontrado: a conta de mensagens {name}.",
    ),
    (
        "Found: the number ending in {digits}, named {name}.",
        "Encontrado: o número terminado em {digits}, com o nome {name}.",
    ),
    (
        "Meta verified Arauto's address.",
        "A Meta conferiu o endereço do Arauto.",
    ),
    (
        "The app receives the events of this Messaging account.",
        "O app recebe os eventos desta conta de mensagens.",
    ),
    (
        "Arauto received a signed event from Meta: the app secret and the address work.",
        "O Arauto recebeu um evento assinado da Meta: a chave secreta do app e o endereço funcionam.",
    ),
    (
        "The display name is set ({status}).",
        "O nome de exibição está definido ({status}).",
    ),
    (
        "The display name is set and Meta has not approved it yet ({status}). It can go on: Meta reviews it later.",
        "O nome de exibição está definido e a Meta ainda não aprovou ({status}). Dá para seguir: a Meta analisa depois.",
    ),
    ("The business is verified.", "A empresa está verificada."),
    ("Paste the {field} first.", "Cole primeiro o campo {field}."),
    (
        "Checked after the step \"{step}\".",
        "Conferido depois do passo \"{step}\".",
    ),
    (
        "Meta does not show this to Arauto. Tick it when it is done.",
        "A Meta não mostra isto ao Arauto. Marque quando estiver feito.",
    ),
    (
        "Arauto has not received a signed event yet. In Meta's webhook settings, press Test beside the field messages.",
        "O Arauto ainda não recebeu um evento assinado. Nas configurações de webhook da Meta, clique em Testar ao lado do campo messages.",
    ),
    (
        "An ID has only digits. Copy it again from Meta's screen.",
        "A identificação só tem dígitos. Copie de novo da tela da Meta.",
    ),
    (
        "This looks like a key, not an ID. Clear it and paste it only in the field {field}.",
        "Isto parece uma chave, não uma identificação. Apague e cole só no campo {field}.",
    ),
    (
        "This looks like an ID, not a key. Paste it in the field {field}.",
        "Isto parece uma identificação, não uma chave. Cole no campo {field}.",
    ),
    (
        "This does not look like Meta's access key. Copy the whole key again.",
        "Isto não parece a chave de acesso da Meta. Copie a chave inteira de novo.",
    ),
    (
        "This does not look like an app secret. Copy it again from the app's basic settings.",
        "Isto não parece uma chave secreta de app. Copie de novo das configurações básicas do app.",
    ),
    (
        "The same ID is in two fields. Each field takes its own ID: check the {field}.",
        "A mesma identificação está em dois campos. Cada campo leva a sua: confira o campo {field}.",
    ),
    (
        "Meta refused the app ID and the app secret together. Copy the app secret again from the app's basic settings, and check the App ID.",
        "A Meta recusou juntos o ID do app e a chave secreta. Copie a chave secreta de novo das configurações básicas do app e confira o ID do Aplicativo.",
    ),
    (
        "Meta refused the key: it was revoked, has expired or was not copied whole. Make a new key for the system user and paste it again.",
        "A Meta recusou a chave: ela foi revogada, venceu ou não foi copiada inteira. Faça uma chave nova para o usuário do sistema e cole de novo.",
    ),
    (
        "This is a temporary key: it stops working soon. Make the key of the system user with the expiration set to never.",
        "Esta é uma chave temporária: ela para de funcionar logo. Faça a chave do usuário do sistema com a expiração Nunca.",
    ),
    (
        "This key is not of a system user. Make the key in the screen of the system user.",
        "Esta chave não é de um usuário do sistema. Faça a chave na tela do usuário do sistema.",
    ),
    (
        "This key was made for another app. Make it again and choose the app of the App ID.",
        "Esta chave foi feita para outro app. Faça de novo e escolha o app do ID do Aplicativo.",
    ),
    (
        "This key cannot send messages. Tick the permission whatsapp_business_messaging and make the key again.",
        "Esta chave não pode enviar mensagens. Marque a permissão whatsapp_business_messaging e faça a chave de novo.",
    ),
    (
        "This key cannot read the account. Tick the permission whatsapp_business_management and make the key again.",
        "Esta chave não consegue ler a conta. Marque a permissão whatsapp_business_management e faça a chave de novo.",
    ),
    (
        "Meta says the key lacks a permission for this. Check that the system user has the app and both accounts, then make the key again.",
        "A Meta diz que falta uma permissão à chave para isto. Confira se o usuário do sistema tem o app e as duas contas e faça a chave de novo.",
    ),
    (
        "Meta does not know this ID, or the key cannot see it: check that you copied the {field}.",
        "A Meta não conhece esta identificação, ou a chave não a enxerga: confira se copiou o campo {field}.",
    ),
    (
        "The system user has no access to the WhatsApp account: in Business settings, give it both the WhatsApp account and the Messaging account, then check again.",
        "O usuário do sistema não tem acesso à conta do WhatsApp: nas Configurações da empresa, dê a ele a conta do WhatsApp e a conta de mensagens, e confira de novo.",
    ),
    (
        "This phone number ID is not in this Messaging account. Copy the Phone number ID from the same API Setup screen.",
        "Esta identificação de número de telefone não está nesta conta de mensagens. Copie a Identificação do número de telefone da mesma tela Configuração da API.",
    ),
    (
        "Meta has not verified Arauto's address yet. Check the address, make a new verify value (it lasts {minutes} minutes), paste it, and press Verify and save in Meta.",
        "A Meta ainda não conferiu o endereço do Arauto. Confira o endereço, faça um valor de verificação novo (vale {minutes} minutos), cole e clique em Verificar e salvar na Meta.",
    ),
    (
        "The app does not receive the events of this Messaging account yet. Press Subscribe the app.",
        "O app ainda não recebe os eventos desta conta de mensagens. Clique em Inscrever o app.",
    ),
    (
        "Meta declined the display name. Choose another name in WhatsApp Manager.",
        "A Meta recusou o nome de exibição. Escolha outro nome no Gerenciador do WhatsApp.",
    ),
    (
        "The business is not verified yet ({status}).",
        "A empresa ainda não está verificada ({status}).",
    ),
    (
        "Meta is blocking this for now, for a policy reason. See the alerts of the account in Meta's Business settings.",
        "A Meta está bloqueando isto por enquanto, por um motivo de política. Veja os alertas da conta nas Configurações da empresa da Meta.",
    ),
    (
        "Meta asked Arauto to wait. Try again in a few minutes.",
        "A Meta pediu ao Arauto para esperar. Tente de novo daqui a alguns minutos.",
    ),
    (
        "Meta had a problem answering. Try again in a few minutes.",
        "A Meta teve um problema para responder. Tente de novo daqui a alguns minutos.",
    ),
    (
        "Meta refused it (code {code}).",
        "A Meta recusou (código {code}).",
    ),
    (
        "Arauto could not reach Meta. Check the internet connection of the server and try again.",
        "O Arauto não conseguiu falar com a Meta. Confira a conexão de internet do servidor e tente de novo.",
    ),
    ("Meta found the app.", "A Meta encontrou o app."),
    (
        "Meta found the Messaging account.",
        "A Meta encontrou a conta de mensagens.",
    ),
    (
        "Meta found the phone number in the Messaging account.",
        "A Meta encontrou o número de telefone na conta de mensagens.",
    ),
    (
        "The display name is set.",
        "O nome de exibição está definido.",
    ),
    (
        "The display name is set and Meta has not approved it yet. It can go on: Meta reviews it later.",
        "O nome de exibição está definido e a Meta ainda não aprovou. Dá para seguir: a Meta analisa depois.",
    ),
    (
        "The business is not verified yet.",
        "A empresa ainda não está verificada.",
    ),
    (
        "Meta refused it. Check again in a moment.",
        "A Meta recusou. Confira de novo daqui a pouco.",
    ),
    (
        "Checked after an earlier mission.",
        "Conferido depois de uma missão anterior.",
    ),
    (
        "Business portfolio ID",
        "Identificação do portfólio empresarial",
    ),
    ("App ID", "ID do aplicativo"),
    (
        "Messaging account ID (formerly WhatsApp Business Account ID)",
        "Identificação da conta de mensagens (antes conta do WhatsApp Business)",
    ),
    ("Phone number ID", "Identificação do número de telefone"),
    ("The business portfolio", "O portfólio empresarial"),
    ("The app", "O app"),
    ("The app secret", "A chave secreta do app"),
    ("The access key of Arauto", "A chave de acesso do Arauto"),
    ("The Messaging account", "A conta de mensagens"),
    ("The phone number", "O número de telefone"),
    (
        "The separate key for templates",
        "A chave separada para os modelos",
    ),
    ("The webhook address", "O endereço do webhook"),
    (
        "The app receives the account's events",
        "O app recebe os eventos da conta",
    ),
    ("A signed test event", "Um evento de teste assinado"),
    ("A payment method", "Uma forma de pagamento"),
    ("The display name", "O nome de exibição"),
    ("The app in Live mode", "O app no modo Ativo"),
    ("The business verification", "A verificação da empresa"),
    ("Meta access token", "Token de acesso da Meta"),
    ("App secret", "Chave Secreta do Aplicativo"),
    ("ID", "identificação"),
    ("an earlier mission", "uma missão anterior"),
    ("Where", "Onde"),
    ("(opens Meta in a new tab)", "(abre a Meta em outra aba)"),
    ("What to copy", "O que copiar"),
    ("This screen looks different?", "Esta tela está diferente?"),
    ("What it is", "O que é"),
    ("What it looks like", "Como é"),
    ("Meta's page", "Página da Meta"),
    ("Read it at Meta", "Ler na Meta"),
    (
        "Meta moves its screens from time to time. The value is the same wherever it is: paste it and Check tells you if it is right.",
        "A Meta muda as telas de vez em quando. O valor é o mesmo onde quer que esteja: cole e o Conferir diz se está certo.",
    ),
    ("Screens checked on", "Telas conferidas em"),
    ("Meta's page for this step", "Página da Meta deste passo"),
    ("on Meta:", "na Meta:"),
    (
        "{label} set {set} · Meta accepted it {ok}",
        "{label} definida em {set} · a Meta aceitou em {ok}",
    ),
    ("{label} set {set}", "{label} definida em {set}"),
    ("Replace", "Substituir"),
    (
        "Arauto never shows it again, not even to you.",
        "O Arauto nunca mais mostra, nem para você.",
    ),
    ("Save and check", "Salvar e conferir"),
    ("Paste it only here.", "Cole só aqui."),
    (
        "Do not send it in a chat or e-mail. Arauto keeps it sealed and never shows it again.",
        "Não mande por chat nem e-mail. O Arauto guarda lacrada e nunca mais mostra.",
    ),
    (
        "Saved. Checked after mission 4, with the key.",
        "Salvo. Conferido depois da missão 4, com a chave.",
    ),
    ("Paste them in Arauto", "Cole no Arauto"),
    ("Paste it in Arauto", "Cole no Arauto"),
    ("Check with Meta", "Conferir com a Meta"),
    ("You need", "Você precisa de"),
    (
        "Admin access to your company's business portfolio on Meta (Facebook).",
        "Acesso de administrador ao portfólio empresarial da empresa na Meta (Facebook).",
    ),
    (
        "A computer: Meta's screens are easier there.",
        "Um computador: as telas da Meta são mais fáceis nele.",
    ),
    (
        "Your own phone, for the test message (mission 8).",
        "O seu celular, para a mensagem de teste (missão 8).",
    ),
    (
        "You can stop at any mission. Arauto keeps what you did, and you, or another admin, continue from the first mission not done.",
        "Você pode parar em qualquer missão. O Arauto guarda o que foi feito, e você, ou outro admin, continua da primeira missão não feita.",
    ),
    ("Only digits, about 15 of them.", "Só dígitos, uns 15."),
    ("Open Business info", "Abrir Informações da empresa"),
    (
        "Sign in with the account that is admin of the company.",
        "Entre com a conta que é admin da empresa.",
    ),
    (
        "In the menu on the left: {a} → {b}.",
        "No menu à esquerda: {a} → {b}.",
    ),
    ("Meta|Settings", "Configurações"),
    ("Meta|Business info", "Informações da empresa"),
    ("Field on Meta", "Campo na Meta"),
    (
        "Meta|Business portfolio ID",
        "Identificação do portfólio empresarial",
    ),
    ("Where on the screen", "Onde fica"),
    (
        "Under the company name, at the top of the page.",
        "Embaixo do nome da empresa, no topo da página.",
    ),
    ("Looks like", "Como é"),
    (
        "The number Meta gives your company's account. Your app and your WhatsApp numbers belong to it.",
        "O número que a Meta dá à conta da empresa. O app e os números de WhatsApp pertencem a ela.",
    ),
    (
        "Digits only. Shown with the words “Business portfolio ID”.",
        "Só dígitos. Aparece com as palavras “Identificação do portfólio empresarial”.",
    ),
    (
        "Create a new app even if your company already has one. An app sends its WhatsApp events to one address only: pointing an app of another system at Arauto would cut that system off.",
        "Crie um app novo mesmo que a empresa já tenha um. Um app manda os eventos do WhatsApp para um endereço só: apontar para o Arauto um app de outro sistema cortaria esse sistema.",
    ),
    ("Open Create app", "Abrir Criar app"),
    ("Meta|App details", "Detalhes do app"),
    ("Meta|Next", "Avançar"),
    ("{a}: choose {b}. {c}.", "{a}: escolha {b}. {c}."),
    ("Meta|Use cases", "Casos de uso"),
    (
        "Meta|Connect with customers through WhatsApp",
        "Conectar-se com clientes pelo WhatsApp",
    ),
    (
        "{a}: choose your company's portfolio (the one of mission 1). {b}.",
        "{a}: escolha o portfólio da empresa (o da missão 1). {b}.",
    ),
    ("Meta|Business", "Empresa"),
    (
        "{a}: Meta lists business verification and App Review. You do not need to send App Review to use your own number. {b}.",
        "{a}: a Meta lista a verificação da empresa e a Análise do App. Você não precisa enviar a Análise do App para usar o seu próprio número. {b}.",
    ),
    ("Meta|Requirements", "Requisitos"),
    ("{a} → {b}.", "{a} → {b}."),
    ("Meta|Overview", "Visão geral"),
    ("Meta|Create app", "Criar aplicativo"),
    ("Meta|App ID", "ID do Aplicativo"),
    (
        "{a} → {b}, first field at the top.",
        "{a} → {b}, primeiro campo no topo.",
    ),
    ("Meta|App settings", "Configurações do app"),
    ("Meta|Basic", "Básico"),
    (
        "The number of the app you just created. Arauto talks to Meta in the name of this app.",
        "O número do app que você acabou de criar. O Arauto fala com a Meta em nome deste app.",
    ),
    (
        "Digits only. Also on the app's card in My Apps, as “App ID”.",
        "Só dígitos. Também aparece no cartão do app em Meus apps, como “Identificação do aplicativo”.",
    ),
    (
        "Open the app's API Setup",
        "Abrir a Configuração da API do app",
    ),
    ("In the app: {a} → {b} → {c}.", "No app: {a} → {b} → {c}."),
    ("Meta|Customize", "Personalizar"),
    ("Meta|API Setup", "Configuração da API"),
    (
        "If Meta asks for an account, choose your company's account in {a}.",
        "Se a Meta pedir uma conta, escolha a conta da empresa em {a}.",
    ),
    ("Meta|Messaging account", "conta de mensagens"),
    (
        "Leave the {a} for now: that key lasts one day. The right key comes in mission 4.",
        "Deixe o {a} para depois: essa chave dura um dia. A chave certa vem na missão 4.",
    ),
    ("Meta|Generate access token", "Gerar token de acesso"),
    ("1st value on Meta", "1º valor na Meta"),
    (
        "Meta|Messaging account ID",
        "Identificação da conta de mensagens",
    ),
    (
        "(formerly WhatsApp Business Account ID)",
        "(antes Identificação da conta do WhatsApp Business)",
    ),
    ("2nd value on Meta", "2º valor na Meta"),
    (
        "{a}, under the test number in {b}",
        "{a}, embaixo do número de teste em {b}",
    ),
    (
        "Meta|Phone number ID",
        "Identificação do número de telefone",
    ),
    ("Meta|From", "De"),
    (
        "Both are only digits. They are different numbers: do not swap them.",
        "As duas são só dígitos. São números diferentes: não troque.",
    ),
    (
        "Messaging account ID",
        "Identificação da conta de mensagens",
    ),
    (
        "Test number's phone number ID",
        "Identificação do número de teste",
    ),
    (
        "The account that holds your WhatsApp numbers, and the test number Meta gives every new app for free.",
        "A conta que guarda os números de WhatsApp, e o número de teste que a Meta dá de graça a todo app novo.",
    ),
    (
        "Two different numbers, digits only, both on the API Setup page.",
        "Dois números diferentes, só dígitos, os dois na página Configuração da API.",
    ),
    ("Open System users", "Abrir Usuários do sistema"),
    (
        "{a} → {b} → {c}: name it {name}, role {d}.",
        "{a} → {b} → {c}: dê o nome {name}, função {d}.",
    ),
    ("Meta|System users", "Usuários do sistema"),
    ("Meta|Add", "Adicionar"),
    ("Meta|Employee", "Employee"),
    (
        "Select it → {a}: the app of mission 2 with {b}; then both accounts, each with {c}: the one under {d} and the one under {e}.",
        "Selecione → {a}: o app da missão 2 com {b}; depois as duas contas, cada uma com {c}: a que está em {d} e a que está em {e}.",
    ),
    ("Meta|Assign assets", "Atribuir ativos"),
    ("Meta|Manage app", "Gerenciar app"),
    ("Meta|Full control", "Controle total"),
    ("Meta group|WhatsApp accounts", "WhatsApp accounts"),
    ("Meta group|Messaging accounts", "Messaging accounts"),
    (
        "{a}: choose the app; expiry Never; tick {send} and {manage}. {a}.",
        "{a}: escolha o app; expiração Nunca; marque {send} e {manage}. {a}.",
    ),
    ("Meta|Generate token", "Gerar token"),
    ("Value on Meta", "Valor na Meta"),
    (
        "The key Meta shows once, in the window, right after Generate token.",
        "A chave que a Meta mostra uma vez, na janela, logo depois de Gerar token.",
    ),
    (
        "A long text of letters and digits, hundreds of characters.",
        "Um texto longo de letras e dígitos, centenas de caracteres.",
    ),
    ("the key from Generate token", "a chave de Gerar token"),
    ("Mission {n}:", "Missão {n}:"),
    ("Check again", "Conferir de novo"),
    (
        "A permanent key of a “system user”: a user of your company that is a program, not a person.",
        "Uma chave permanente de um “usuário do sistema”: um usuário da empresa que é um programa, não uma pessoa.",
    ),
    (
        "A long text. The key of the API Setup page is a different, temporary one.",
        "Um texto longo. A chave da página Configuração da API é outra, temporária.",
    ),
    (
        "Open the app's Basic settings",
        "Abrir as configurações básicas do app",
    ),
    (
        "{a} → {b}. Meta asks for your Facebook password.",
        "{a} → {b}. A Meta pede a sua senha do Facebook.",
    ),
    ("Meta|App secret", "Chave Secreta do Aplicativo"),
    ("Meta|Show", "Mostrar"),
    (
        "Beside App ID, at the top of Basic.",
        "Ao lado do ID do Aplicativo, no topo de Básico.",
    ),
    (
        "32 letters and digits (0–9, a–f).",
        "32 letras e dígitos (0–9, a–f).",
    ),
    (
        "Meta signs every message it sends Arauto with this secret. Arauto refuses anything not signed with it.",
        "A Meta assina toda mensagem que manda ao Arauto com esta chave. O Arauto recusa o que não estiver assinado com ela.",
    ),
    (
        "32 characters, hidden until you click Show.",
        "32 caracteres, escondidos até você clicar em Mostrar.",
    ),
    (
        "{a} → {b}: another system user, with another name.",
        "{a} → {b}: outro usuário do sistema, com outro nome.",
    ),
    (
        "Give that key to the team of that system, the way they ask. Never paste it in Arauto.",
        "Entregue essa chave à equipe desse sistema, do jeito que ela pedir. Nunca cole no Arauto.",
    ),
    ("When it is done", "Quando terminar"),
    (
        "Arauto cannot see this key: your tick is what it keeps.",
        "O Arauto não vê esta chave: ele guarda só a sua marcação.",
    ),
    ("Copy", "Copiar"),
    (
        "Open the app's Configuration",
        "Abrir a Configuração do app",
    ),
    ("{a} → {b} → {c}.", "{a} → {b} → {c}."),
    ("Meta|Configuration", "Configuração"),
    (
        "Paste the two values below in {a} and {b}, then {c}.",
        "Cole os dois valores abaixo em {a} e {b}, depois {c}.",
    ),
    ("Meta|Callback URL", "URL de retorno de chamada"),
    ("Meta|Verify token", "Verificar token"),
    ("Meta|Verify and save", "Verificar e salvar"),
    (
        "In the list that appears, subscribe {field}, then click {a} on its line.",
        "Na lista que aparece, assine {field} e clique em {a} na linha dele.",
    ),
    ("Meta|Test", "Testar"),
    ("Copy into Meta", "Copie para a Meta"),
    (
        "The hub has no address for Meta yet. Who installed Arauto sets ARAUTO_LISTEN_WEBHOOK and ARAUTO_WEBHOOK_URL on the hub's server.",
        "O hub ainda não tem um endereço para a Meta. Quem instalou o Arauto define ARAUTO_LISTEN_WEBHOOK e ARAUTO_WEBHOOK_URL no servidor do hub.",
    ),
    (
        "The verify value works for {left} more, once.",
        "O valor de verificação vale por mais {left}, uma vez.",
    ),
    (
        "A verify value was made and is shown only once. If you did not paste it in Meta, make another.",
        "Um valor de verificação foi feito e só aparece uma vez. Se você não colou na Meta, faça outro.",
    ),
    ("Make a verify value", "Fazer um valor de verificação"),
    (
        "Waiting for Meta to check the address…",
        "Esperando a Meta conferir o endereço…",
    ),
    (
        "The app does not receive the account's events yet.",
        "O app ainda não recebe os eventos da conta.",
    ),
    (
        "Waiting for Meta's test event (step 3 above).",
        "Esperando o evento de teste da Meta (passo 3 acima).",
    ),
    ("Subscribe the app", "Inscrever o app"),
    (
        "The webhook is the address where Meta delivers the messages people send to your number, and the delivery news of what Arauto sends.",
        "O webhook é o endereço onde a Meta entrega as mensagens que as pessoas mandam ao seu número, e as notícias de entrega do que o Arauto envia.",
    ),
    (
        "An https address of your hub, and the field messages.",
        "Um endereço https do seu hub, e o campo messages.",
    ),
    (
        "Meta charges for messages that start a conversation. Without a payment method, Meta refuses them.",
        "A Meta cobra pelas mensagens que começam uma conversa. Sem forma de pagamento, a Meta recusa.",
    ),
    (
        "Open the accounts in Business settings",
        "Abrir as contas nas Configurações",
    ),
    (
        "{a} → {b} → the account of mission 3.",
        "{a} → {b} → a conta da missão 3.",
    ),
    ("Meta|Messaging accounts", "Contas de mensagens"),
    (
        "In the panel on the right: {a} → {b}.",
        "No painel à direita: {a} → {b}.",
    ),
    ("Meta|Payment method", "Payment method"),
    ("Meta|Payment settings", "Configurações de pagamento"),
    ("I added a payment method", "Pus uma forma de pagamento"),
    (
        "Arauto cannot read it from Meta: your tick is what it keeps.",
        "O Arauto não consegue ler isso na Meta: ele guarda a sua marcação.",
    ),
    (
        "The payment method belongs to the Messaging account, not to your ads.",
        "A forma de pagamento é da conta de mensagens, não dos seus anúncios.",
    ),
    (
        "A card or another method, in the account's panel.",
        "Um cartão ou outro meio, no painel da conta.",
    ),
    (
        "While the app is in development, Meta's test works but some real messages do not reach Arauto. Publishing your own app needs no review by Meta.",
        "Enquanto o app está em desenvolvimento, o teste da Meta funciona, mas algumas mensagens de verdade não chegam ao Arauto. Publicar o seu próprio app não precisa de análise da Meta.",
    ),
    (
        "{a} → {b}: fill {c} (your company's privacy page) and {d}. {e}.",
        "{a} → {b}: preencha {c} (a página de privacidade da empresa) e {d}. {e}.",
    ),
    ("Meta|Privacy Policy URL", "URL da Política de Privacidade"),
    ("Meta|Category", "Categoria"),
    ("Meta|Save changes", "Salvar alterações"),
    ("Meta|Publish", "Publicar"),
    (
        "Done when {a} shows the app with {b}.",
        "Pronto quando {a} mostra o app com {b}.",
    ),
    ("Meta|My Apps", "Meus apps"),
    ("Meta|Mode: Live", "Modo: Ativo"),
    (
        "The app is published (Mode: Live)",
        "O app está publicado (Modo: Ativo)",
    ),
    (
        "Arauto cannot read this from Meta. The first real message, in the last mission, proves it.",
        "O Arauto não consegue ler isso na Meta. A primeira mensagem de verdade, na última missão, prova.",
    ),
    (
        "In development, an app is only for its makers; published, it serves real people.",
        "Em desenvolvimento, o app é só de quem o fez; publicado, atende pessoas de verdade.",
    ),
    (
        "On the app's card in My Apps: “Mode: Live”.",
        "No cartão do app em Meus apps: “Modo: Ativo”.",
    ),
    (
        "You type the display name when you add the campaign number (mission 16). Choose it now, following Meta's rules, so Meta accepts it.",
        "Você digita o nome de exibição quando adiciona o número da campanha (missão 16). Escolha agora, seguindo as regras da Meta, para a Meta aceitar.",
    ),
    ("Open Meta's name rules", "Abrir as regras de nome da Meta"),
    (
        "The name must be your company's, or clearly tied to it.",
        "O nome tem que ser o da empresa, ou claramente ligado a ela.",
    ),
    (
        "Later, to change it: {a} → {b} → the number → {c} → {d} → {e}.",
        "Depois, para mudar: {a} → {b} → o número → {c} → {d} → {e}.",
    ),
    ("Meta|WhatsApp Manager", "Gerenciador do WhatsApp"),
    ("Meta|Phone numbers", "Números de telefone"),
    ("Meta|Profile", "Perfil"),
    ("Meta|Display name", "Nome de exibição"),
    ("Meta|Edit", "Editar"),
    ("I chose the name", "Escolhi o nome"),
    (
        "Arauto reads the name and Meta's review from Meta after mission 16.",
        "O Arauto lê o nome e a análise da Meta depois da missão 16.",
    ),
    (
        "The name at the top of the chat on people's phones.",
        "O nome no topo da conversa no celular das pessoas.",
    ),
    ("Your company's name.", "O nome da empresa."),
    ("What Meta says", "O que a Meta diz"),
    (
        "Not verified, you can go on: until it is verified, Meta lets you write to 250 people a day.",
        "Sem verificação, você pode seguir: até verificar, a Meta deixa escrever para 250 pessoas por dia.",
    ),
    (
        "Open Authorizations and verifications",
        "Abrir Autorizações e verificações",
    ),
    (
        "Meta|Authorizations and verifications",
        "Autorizações e verificações",
    ),
    (
        "Follow Meta's steps. Meta reviews it; Arauto reads the result.",
        "Siga os passos da Meta. A Meta analisa; o Arauto lê o resultado.",
    ),
    ("I sent it for verification", "Mandei para verificação"),
    (
        "Arauto reads Meta's answer when you check again.",
        "O Arauto lê a resposta da Meta quando você conferir de novo.",
    ),
    (
        "Meta's check that your company exists. It raises how many people you can write to per day.",
        "A conferência da Meta de que a empresa existe. Ela aumenta para quantas pessoas você pode escrever por dia.",
    ),
    (
        "A status: verified, in review or not verified.",
        "Um status: verificada, em análise ou não verificada.",
    ),
    ("Stages", "Etapas"),
    ("Missions", "Missões"),
    (
        "Mission {n}: {goal} · {state}",
        "Missão {n}: {goal} · {state}",
    ),
    ("done", "feita"),
    ("current", "atual"),
    ("left", "falta"),
    ("Mission {n} of {all}", "Missão {n} de {all}"),
    ("{done} done · {left} left", "{done} feitas · {left} faltam"),
    ("Stop here", "Parar aqui"),
    ("Start", "Começar"),
    ("See the list", "Ver a lista"),
    ("Next mission", "Próxima missão"),
    (
        "The next mission opens when this one is done.",
        "A próxima missão abre quando esta estiver feita.",
    ),
    (
        "Connect WhatsApp (official · Meta)",
        "Conectar WhatsApp (oficial · Meta)",
    ),
    (
        "Close: your progress is kept",
        "Fechar: o progresso fica guardado",
    ),
    ("Mission {n}", "Missão {n}"),
    ("not set", "não definido"),
    ("Meta test number", "Número de teste da Meta"),
    ("official · Meta", "oficial · Meta"),
    ("Setting up", "Em configuração"),
    ("Continue setup", "Continuar configuração"),
    (
        "Meta did not say when this access token expires: create a permanent token (mission 4).",
        "A Meta não disse quando este token de acesso vence: crie um token permanente (missão 4).",
    ),
    (
        "The app receives the events of this Messaging account. Another app receives them too: check that Arauto's app is its own, made in mission 2.",
        "O app recebe os eventos desta conta de mensagens. Outro app também recebe: confira se o app do Arauto é um só dele, criado na missão 2.",
    ),
    (
        "The app does not receive the events of this Messaging account yet, and another app does. Check that Arauto's app is its own, made in mission 2, then press Subscribe the app.",
        "O app ainda não recebe os eventos desta conta de mensagens, e outro app recebe. Confira se o app do Arauto é um só dele, criado na missão 2, e clique em Inscrever o app.",
    ),
    (
        "Subscribe the app to the Messaging account?",
        "Inscrever o app na conta de mensagens?",
    ),
    (
        "Arauto asks Meta to send the events of this Messaging account to the app of mission 2. This changes a setting at Meta; other apps are not touched.",
        "O Arauto pede à Meta para mandar os eventos desta conta de mensagens ao app da missão 2. Isto muda uma configuração na Meta; outros apps não são tocados.",
    ),
    (
        "Another app already receives the events of this Messaging account. If it is another system's, leave it: it keeps them. Arauto must use its own app, never that one.",
        "Outro app já recebe os eventos desta conta de mensagens. Se for de outro sistema, deixe: ele continua recebendo. O Arauto tem que usar o próprio app, nunca esse.",
    ),
    (
        "I confirm: subscribe the app of mission 2 to this Messaging account",
        "Confirmo: inscrever o app da missão 2 nesta conta de mensagens",
    ),
    (
        "Tick the box to confirm. Nothing was changed at Meta.",
        "Marque a caixa para confirmar. Nada foi mudado na Meta.",
    ),
    (
        "Use only the app made for Arauto in mission 2. An app sends its WhatsApp events to one address: an app of another system pointed at Arauto would cut that system off.",
        "Use só o app criado para o Arauto na missão 2. Um app manda os eventos do WhatsApp para um endereço só: apontar para o Arauto um app de outro sistema cortaria esse sistema.",
    ),
    (
        "Your answer arrived in Arauto: Meta delivers this number's messages to the hub.",
        "A sua resposta chegou ao Arauto: a Meta entrega ao hub as mensagens deste número.",
    ),
    (
        "A test message answered",
        "Uma mensagem de teste respondida",
    ),
    (
        "Meta's test number writes only to phones on its test list. Add your phone in To, on API Setup, then send again.",
        "O número de teste da Meta só escreve para celulares da lista de teste. Adicione o seu celular em Para, na Configuração da API, e envie de novo.",
    ),
    (
        "{a} → {b}: add your own phone. WhatsApp sends a code to it; type the code there.",
        "{a} → {b}: adicione o seu celular. O WhatsApp manda um código para ele; digite o código lá.",
    ),
    ("Meta|To", "Para"),
    ("Come back here.", "Volte aqui."),
    ("Send from Arauto", "Envie pelo Arauto"),
    (
        "Your phone (the one on Meta's test list)",
        "O seu celular (o da lista de teste da Meta)",
    ),
    ("Send test message", "Enviar mensagem de teste"),
    (
        "Meta took the test message from its test number.",
        "A Meta recebeu a mensagem de teste do número de teste dela.",
    ),
    (
        "Now answer it on your phone with any word.",
        "Agora responda no celular com qualquer palavra.",
    ),
    (
        "The proof that everything works: Arauto sends, Meta delivers, your answer comes back.",
        "A prova de que tudo funciona: o Arauto envia, a Meta entrega, a sua resposta volta.",
    ),
    (
        "A short message from Meta's test number.",
        "Uma mensagem curta do número de teste da Meta.",
    ),
    ("Approved", "Aprovado"),
    (
        "Approved, but this version cannot send it",
        "Aprovado, mas esta versão não consegue enviá-lo",
    ),
    ("Meta is reviewing", "A Meta está analisando"),
    ("Rejected", "Rejeitado"),
    ("Paused", "Pausado"),
    ("Disabled", "Desativado"),
    (
        "Templates Meta has for this account",
        "Modelos que a Meta tem para esta conta",
    ),
    ("Category", "Categoria"),
    (
        "The list was read from Meta {when}.",
        "A lista foi lida na Meta {when}.",
    ),
    ("Refresh from Meta", "Atualizar da Meta"),
    (
        "Meta rejected {name}. The template system must change it and send it again.",
        "A Meta rejeitou {name}. O sistema de modelos precisa mudar e mandar de novo.",
    ),
    (
        "No approved template yet. The next mission opens when Meta approves one.",
        "Nenhum modelo aprovado ainda. A próxima missão abre quando a Meta aprovar um.",
    ),
    (
        "A fixed message Meta approves beforehand. Only templates may start a conversation.",
        "Uma mensagem fixa que a Meta aprova antes. Só modelos podem começar uma conversa.",
    ),
    (
        "A name, a language and a state.",
        "Um nome, um idioma e um estado.",
    ),
    (
        "Keys and app secret accepted by Meta (missions 4, 5).",
        "Chaves e chave secreta aceitas pela Meta (missões 4, 5).",
    ),
    (
        "Webhook connected and tested (mission 7).",
        "Webhook ligado e testado (missão 7).",
    ),
    (
        "Test message sent and answered (mission 8).",
        "Mensagem de teste enviada e respondida (missão 8).",
    ),
    (
        "Payment method: you said it is done (mission 9).",
        "Forma de pagamento: você disse que está feito (missão 9).",
    ),
    (
        "App published: you said it is done (mission 10).",
        "App publicado: você disse que está feito (missão 10).",
    ),
    (
        "Green: Arauto saw it at Meta. Ring: you said it is done. Amber: a notice, it does not stop you.",
        "Verde: o Arauto viu na Meta. Anel: você disse que está feito. Âmbar: um aviso, não impede.",
    ),
    (
        "Move {alias} to the official API?",
        "Mudar {alias} para a API oficial?",
    ),
    (
        "The number {alias} leaves the WhatsApp app and WAHA:",
        "O número {alias} sai do app WhatsApp e do WAHA:",
    ),
    (
        "You delete its WhatsApp account on the phone. Its history on the phone and in WAHA is lost.",
        "Você apaga a conta do WhatsApp dele no celular. O histórico no celular e no WAHA se perde.",
    ),
    (
        "WAHA stops serving it. The Hermes with access must not send until the end.",
        "O WAHA para de atender. Os Hermes com acesso não devem enviar até o fim.",
    ),
    (
        "Kept: the alias, the accesses, each contact's Hermes session. Not kept: groups.",
        "Fica: o apelido, os acessos, a sessão de Hermes de cada contato. Não fica: grupos.",
    ),
    (
        "The Hermes that send on this number have stopped, and nobody is in the middle of a conversation",
        "Os Hermes que enviam por este número pararam, e ninguém está no meio de uma conversa",
    ),
    (
        "Tick the box to confirm. Nothing was changed.",
        "Marque a caixa para confirmar. Nada foi mudado.",
    ),
    (
        "Type the alias to confirm:",
        "Digite o apelido para confirmar:",
    ),
    (
        "The alias typed is not the alias of this number. Nothing was changed.",
        "O apelido digitado não é o apelido deste número. Nada foi mudado.",
    ),
    ("Move the number", "Mudar o número"),
    (
        "Choose the number to move. It leaves the WhatsApp app and WAHA, and comes to Meta. Its alias, its accesses and each contact's Hermes session stay.",
        "Escolha o número a mudar. Ele sai do app WhatsApp e do WAHA, e vem para a Meta. O apelido, os acessos e a sessão de Hermes de cada contato ficam.",
    ),
    ("Numbers of WAHA", "Números do WAHA"),
    (
        "No number of WAHA to move. Add and pair one with Connect WhatsApp (WAHA) first.",
        "Nenhum número do WAHA para mudar. Adicione e pareie um com Conectar WhatsApp (WAHA) antes.",
    ),
    (
        "The number {alias} leaves the WhatsApp app and WAHA, and comes to Meta. Before that:",
        "O número {alias} sai do app WhatsApp e do WAHA, e vem para a Meta. Antes disso:",
    ),
    (
        "{alias} is not a number of WAHA of this hub.",
        "{alias} não é um número do WAHA deste hub.",
    ),
    ("Start the move", "Começar a mudança"),
    (
        "A number can be on the WhatsApp app or on Meta's platform, not both.",
        "Um número pode estar no app WhatsApp ou na plataforma da Meta, não nos dois.",
    ),
    ("The list above, all green.", "A lista acima, toda verde."),
    (
        "On the phone of {alias}. Its chat history on the phone is lost. Messages sent to the number until mission 17 wait at Meta.",
        "No celular de {alias}. O histórico de conversas no celular se perde. Mensagens mandadas ao número até a missão 17 esperam na Meta.",
    ),
    ("On the phone", "No celular"),
    (
        "Open WhatsApp (or WhatsApp Business).",
        "Abra o WhatsApp (ou WhatsApp Business).",
    ),
    ("Meta|Account", "Conta"),
    ("Meta|Delete my account", "Excluir minha conta"),
    (
        "Type the number and confirm.",
        "Digite o número e confirme.",
    ),
    ("Then", "Depois"),
    (
        "I deleted the WhatsApp account",
        "Apaguei a conta do WhatsApp",
    ),
    (
        "Arauto cannot see the phone: your tick is what it keeps.",
        "O Arauto não vê o celular: ele guarda a sua marcação.",
    ),
    (
        "Meta needs a few minutes before the number is free. Wait:",
        "A Meta precisa de alguns minutos para o número ficar livre. Espere:",
    ),
    ("Time left: {left}", "Tempo que falta: {left}"),
    (
        "The number should be free now.",
        "O número já deve estar livre.",
    ),
    (
        "Meta refuses a number that is still on a WhatsApp app.",
        "A Meta recusa um número que ainda está num app WhatsApp.",
    ),
    (
        "WhatsApp's own menus, on the phone. They may differ by phone and version.",
        "Os menus do próprio WhatsApp, no celular. Podem variar com o celular e a versão.",
    ),
    ("Send code by SMS", "Mandar código por SMS"),
    ("Send code by call", "Mandar código por ligação"),
    (
        "Code Meta sent to the phone",
        "Código que a Meta mandou ao celular",
    ),
    ("Verify", "Verificar"),
    (
        "Open Phone numbers in WhatsApp Manager",
        "Abrir Números de telefone no Gerenciador do WhatsApp",
    ),
    ("{a} → {b} → {c} → {d}.", "{a} → {b} → {c} → {d}."),
    ("Meta|Account tools", "Ferramentas da conta"),
    ("Meta|Add phone number", "Adicionar telefone"),
    (
        "Type the display name of mission 11, then the number. Meta sends a code by SMS or call to the phone: type it there.",
        "Digite o nome de exibição da missão 11, depois o número. A Meta manda um código por SMS ou ligação para o celular: digite lá.",
    ),
    (
        "Open the new number and copy its {a}.",
        "Abra o número novo e copie a {a}.",
    ),
    (
        "Found the number of {alias}: its code is verified.",
        "Encontrado o número de {alias}: o código dele está verificado.",
    ),
    (
        "Meta has not verified the display name yet; you can go on.",
        "A Meta ainda não verificou o nome de exibição; você pode seguir.",
    ),
    (
        "Same telephone as {alias}. Next, Arauto registers it.",
        "Mesmo telefone de {alias}. A seguir, o Arauto registra.",
    ),
    (
        "Meta declined the display name (DECLINED). Change it (mission 11), then Check again.",
        "A Meta recusou o nome de exibição (DECLINED). Troque (missão 11) e confira de novo.",
    ),
    (
        "The number Meta shows is different from the number of {alias}.",
        "O número que a Meta mostra é diferente do número de {alias}.",
    ),
    ("This id", "Esta identificação"),
    (
        "Copy the id of the right number, or add the right number in Meta.",
        "Copie a identificação do número certo, ou adicione o número certo na Meta.",
    ),
    (
        "Meta has not verified that this number is yours yet.",
        "A Meta ainda não verificou que este número é seu.",
    ),
    (
        "Meta sent the code to the phone. Type it below.",
        "A Meta mandou o código para o celular. Digite abaixo.",
    ),
    (
        "Meta refused the code (code {code}). Check it, or ask for another.",
        "A Meta recusou o código (código {code}). Confira, ou peça outro.",
    ),
    (
        "The number of your telephone inside Meta. Different from the telephone itself.",
        "O número do seu telefone dentro da Meta. Diferente do próprio telefone.",
    ),
    ("Digits only, about 15.", "Só dígitos, uns 15."),
    ("Registered", "Registrado"),
    (
        "Registered on Meta's platform.",
        "Registrado na plataforma da Meta.",
    ),
    (
        "{alias} is official now: same alias and accesses.",
        "{alias} agora é oficial: mesmo apelido e acessos.",
    ),
    (
        "The WAHA session of {alias} was stopped. Its history stays in WAHA.",
        "A sessão WAHA de {alias} foi parada. O histórico dela fica no WAHA.",
    ),
    (
        "The WAHA session of {alias} was logged out and deleted.",
        "A sessão WAHA de {alias} foi desconectada e apagada.",
    ),
    (
        "WAHA did not answer. Ask whoever runs the hub to stop the WAHA session of {alias} by hand.",
        "O WAHA não respondeu. Peça a quem cuida do hub para parar à mão a sessão WAHA de {alias}.",
    ),
    (
        "When Meta approves the display name later, register again, with the same PIN, for people to see the name. Keep the PIN outside Arauto: Arauto does not keep it.",
        "Quando a Meta aprovar o nome de exibição depois, registre de novo, com o mesmo PIN, para as pessoas verem o nome. Guarde o PIN fora do Arauto: o Arauto não guarda.",
    ),
    (
        "Meta refused the registration (code {code}). Nothing was moved.",
        "A Meta recusou o registro (código {code}). Nada foi mudado.",
    ),
    ("The way back", "O caminho de volta"),
    (
        "{alias} is still on WAHA, as it was. Its alias and accesses are as before.",
        "{alias} continua no WAHA, como estava. O apelido e os acessos estão como antes.",
    ),
    (
        "Install WhatsApp on the phone again and verify the number.",
        "Instale o WhatsApp no celular de novo e verifique o número.",
    ),
    (
        "In WhatsApps, on the line {alias}: Actions → Pair again.",
        "Em WhatsApps, na linha {alias}: Ações → Parear de novo.",
    ),
    ("Two-step PIN", "PIN de duas etapas"),
    ("PIN (6 digits)", "PIN (6 dígitos)"),
    ("Register the number", "Registrar o número"),
    (
        "Also delete the WAHA session of this number with its history",
        "Apagar também a sessão WAHA deste número, com o histórico",
    ),
    (
        "Left unticked, WAHA only stops the session and keeps its history.",
        "Sem marcar, o WAHA só para a sessão e guarda o histórico.",
    ),
    (
        "If the number already has a two-step PIN, type it. If not, choose 6 digits: they become its PIN. Keep them outside Arauto: Meta asks for them to register again. Arauto does not keep them.",
        "Se o número já tem PIN de duas etapas, digite. Se não, escolha 6 dígitos: viram o PIN dele. Guarde fora do Arauto: a Meta pede para registrar de novo. O Arauto não guarda.",
    ),
    (
        "Registering turns the number on in Meta's platform, for Arauto.",
        "Registrar liga o número na plataforma da Meta, para o Arauto.",
    ),
    (
        "Arauto does it; Meta has no button for it.",
        "O Arauto faz; a Meta não tem botão para isso.",
    ),
    ("{alias} is official", "{alias} é oficial"),
    (
        "Your message arrived and Arauto's answer reached you. The Hermes with access use it as before.",
        "A sua mensagem chegou e a resposta do Arauto chegou a você. Os Hermes com acesso usam como antes.",
    ),
    ("1. From your phone", "1. Do seu celular"),
    (
        "Write any word to {alias} on WhatsApp.",
        "Escreva qualquer palavra para {alias} no WhatsApp.",
    ),
    (
        "Your message arrived, signed by Meta.",
        "A sua mensagem chegou, assinada pela Meta.",
    ),
    (
        "Nothing has arrived yet. Check that the app is published (mission 10), then write again.",
        "Nada chegou ainda. Confira se o app está publicado (missão 10) e escreva de novo.",
    ),
    ("Waiting for your message…", "Esperando a sua mensagem…"),
    ("2. Arauto answers", "2. O Arauto responde"),
    ("Send an answer", "Enviar uma resposta"),
    (
        "This is not a telephone. Type it with the country code, digits only after the +.",
        "Isto não é um telefone. Digite com o código do país, só dígitos depois do +.",
    ),
    (
        "The PIN has 6 digits. Nothing was sent.",
        "O PIN tem 6 dígitos. Nada foi enviado.",
    ),
    (
        "The code has 6 digits. Nothing was sent.",
        "O código tem 6 dígitos. Nada foi enviado.",
    ),
    (
        "This is not a number of WAHA of this hub. Nothing was changed.",
        "Este não é um número do WAHA deste hub. Nada foi mudado.",
    ),
    (
        "This phone number ID already belongs to another number of the hub. Nothing was changed.",
        "Esta identificação do número de telefone já pertence a outro número do hub. Nada foi mudado.",
    ),
    (
        "The chat of that message is not in the hub any more. Nothing was sent.",
        "A conversa dessa mensagem não está mais no hub. Nada foi enviado.",
    ),
    ("Restricted number", "Número restrito"),
    (
        "Meta restricted an official number or its account: it cannot send until Meta lifts it. See the alerts of the account in Meta's Business settings.",
        "A Meta restringiu um número oficial ou a conta dele: ele não consegue enviar até a Meta liberar. Veja os alertas da conta nas Configurações da empresa da Meta.",
    ),
    ("Meta keys", "Chaves da Meta"),
    (
        "Meta refused the keys of the official engine. Replace them in the setup guide of the official engine, missions 4 and 5.",
        "A Meta recusou as chaves do motor oficial. Substitua no guia de configuração do motor oficial, missões 4 e 5.",
    ),
    ("Payment", "Pagamento"),
    (
        "Meta refused a send for a payment problem of the account. Check the payment method in the setup guide of the official engine, mission 9.",
        "A Meta recusou um envio por um problema de pagamento da conta. Confira a forma de pagamento no guia de configuração do motor oficial, missão 9.",
    ),
    ("Not registered", "Não registrado"),
    (
        "Meta says an official number is not registered on the Cloud API. Register it again: Arauto asks for the PIN once more.",
        "A Meta diz que um número oficial não está registrado na API de Nuvem. Registre de novo: o Arauto pede o PIN mais uma vez.",
    ),
    ("Restricted", "Restrito"),
    ("Keys refused", "Chaves recusadas"),
    ("Payment problem", "Problema de pagamento"),
    ("Quality high", "Qualidade alta"),
    ("Quality medium", "Qualidade média"),
    ("Quality low", "Qualidade baixa"),
    ("Quality not rated", "Qualidade não avaliada"),
    (
        "limit 250 people a day, shared",
        "limite 250 pessoas por dia, dividido",
    ),
    (
        "limit 2,000 people a day, shared",
        "limite 2.000 pessoas por dia, dividido",
    ),
    (
        "limit 10,000 people a day, shared",
        "limite 10.000 pessoas por dia, dividido",
    ),
    (
        "limit 100,000 people a day, shared",
        "limite 100.000 pessoas por dia, dividido",
    ),
    ("no limit on people a day", "sem limite de pessoas por dia"),
    ("name approved", "nome aprovado"),
    ("name declined", "nome recusado"),
    ("name in review", "nome em análise"),
    (
        "Same alias and accesses; the number leaves the phone app and WAHA. Opens the official guide at its last stage.",
        "Mesmo apelido e acessos; o número sai do app do celular e do WAHA. Abre o guia oficial na última etapa.",
    ),
    ("Move to the official API", "Mudar para a API oficial"),
    (
        "WhatsApp restricted {alias}: it cannot send now.",
        "O WhatsApp restringiu {alias}: ele não consegue enviar agora.",
    ),
    (
        "Meta refused the keys of {alias}. Replace them.",
        "A Meta recusou as chaves de {alias}. Substitua.",
    ),
    (
        "Meta refused a send of {alias} for a payment problem of the account. Check the payment method (mission 9).",
        "A Meta recusou um envio de {alias} por um problema de pagamento da conta. Confira a forma de pagamento (missão 9).",
    ),
    (
        "{alias} is not registered on the Cloud API. Register it again: Arauto asks for the PIN once more.",
        "{alias} não está registrado na API de Nuvem. Registre de novo: o Arauto pede o PIN mais uma vez.",
    ),
    ("High", "Alta"),
    ("Medium", "Média"),
    ("Low", "Baixa"),
    ("Unknown", "Desconhecida"),
    (
        "250 people a day, shared by every number of this business portfolio",
        "250 pessoas por dia, dividido por todos os números deste portfólio empresarial",
    ),
    (
        "2,000 people a day, shared by every number of this business portfolio",
        "2.000 pessoas por dia, dividido por todos os números deste portfólio empresarial",
    ),
    (
        "10,000 people a day, shared by every number of this business portfolio",
        "10.000 pessoas por dia, dividido por todos os números deste portfólio empresarial",
    ),
    (
        "100,000 people a day, shared by every number of this business portfolio",
        "100.000 pessoas por dia, dividido por todos os números deste portfólio empresarial",
    ),
    (
        "No limit on people a day, shared by every number of this business portfolio",
        "Sem limite de pessoas por dia, dividido por todos os números deste portfólio empresarial",
    ),
    (
        "Meta refused the keys of this number. Use Replace keys below.",
        "A Meta recusou as chaves deste número. Use Substituir chaves abaixo.",
    ),
    (
        "Meta says this number is not registered on the Cloud API. Use Register again below.",
        "A Meta diz que este número não está registrado na API de Nuvem. Use Registrar de novo abaixo.",
    ),
    (
        "Meta refused a send for a payment problem of the account. Check the payment method (mission 9 of the setup guide).",
        "A Meta recusou um envio por um problema de pagamento da conta. Confira a forma de pagamento (missão 9 do guia de configuração).",
    ),
    (
        "WhatsApp restricted this number: it cannot send now. See the alerts of the account in Meta's Business settings.",
        "O WhatsApp restringiu este número: ele não consegue enviar agora. Veja os alertas da conta nas Configurações da empresa da Meta.",
    ),
    (
        "Meta refused the registration (code {code}). The number stays as it was.",
        "A Meta recusou o registro (código {code}). O número continua como estava.",
    ),
    (
        "Registered again. The number answers as before.",
        "Registrado de novo. O número responde como antes.",
    ),
    (
        "The templates were read from Meta.",
        "Os modelos foram lidos na Meta.",
    ),
    ("Quality", "Qualidade"),
    ("Messaging limit", "Limite de mensagens"),
    ("Not read from Meta yet", "Ainda não lido na Meta"),
    ("Display name", "Nome de exibição"),
    ("Declined", "Recusado"),
    ("In review", "Em análise"),
    ("Templates", "Modelos"),
    (
        "No template yet. Press Refresh from Meta to read the list.",
        "Nenhum modelo ainda. Aperte Atualizar da Meta para ler a lista.",
    ),
    ("Header", "Cabeçalho"),
    ("Values", "Valores"),
    ("text", "texto"),
    ("image", "imagem"),
    ("not supported", "não suportado"),
    (
        "Templates are created in Meta's tools. Only approved ones can be sent.",
        "Os modelos são criados nas ferramentas da Meta. Só os aprovados podem ser enviados.",
    ),
    ("Replace keys", "Substituir chaves"),
    (
        "Opens mission 4 with an empty field. Mission 5 does the same for the app secret.",
        "Abre a missão 4 com o campo vazio. A missão 5 faz o mesmo para a chave secreta do app.",
    ),
    ("Setup guide", "Guia de configuração"),
    ("Register again", "Registrar de novo"),
    (
        "Meta asks for it after a new display name is approved: type the PIN again, the same as before. Arauto does not keep it.",
        "A Meta pede depois que um novo nome de exibição é aprovado: digite o PIN de novo, o mesmo de antes. O Arauto não guarda.",
    ),
    (
        "These WhatsApp command chats end with the move, and Arauto stops protecting them:",
        "Estas conversas de comando no WhatsApp acabam com a mudança, e o Arauto deixa de protegê-las:",
    ),
    (
        "{hermes}: its own WhatsApp runs on this number. Its record of who gives it orders is removed; it then takes orders from another Hermes by notes.",
        "{hermes}: o próprio WhatsApp dele roda neste número. O registro de quem dá ordens a ele é removido; depois ele recebe ordens de outro Hermes por notas.",
    ),
    (
        "{hermes}: this number gives it orders on WhatsApp. This number leaves its record.",
        "{hermes}: este número dá ordens a ele no WhatsApp. Este número sai do registro dele.",
    ),
    ("Template", "Modelo"),
    (
        "The quality Meta gives {alias} dropped to low. Meta may restrict it: send fewer messages that people do not expect.",
        "A qualidade que a Meta dá a {alias} caiu para baixa. A Meta pode restringir o número: envie menos mensagens que as pessoas não esperam.",
    ),
    (
        "The quality Meta gives an official number dropped to low. Meta may restrict it: send fewer messages that people do not expect.",
        "A qualidade que a Meta dá a um número oficial caiu para baixa. A Meta pode restringir o número: envie menos mensagens que as pessoas não esperam.",
    ),
    (
        "The quality Meta gives {alias} dropped to medium. Send fewer messages that people do not expect.",
        "A qualidade que a Meta dá a {alias} caiu para média. Envie menos mensagens que as pessoas não esperam.",
    ),
    (
        "The quality Meta gives an official number dropped to medium. Send fewer messages that people do not expect.",
        "A qualidade que a Meta dá a um número oficial caiu para média. Envie menos mensagens que as pessoas não esperam.",
    ),
    (
        "Meta paused the template {template}: it cannot be sent until Meta lifts the pause. See it in the Actions of an official number.",
        "A Meta pausou o modelo {template}: ele não pode ser enviado até a Meta tirar a pausa. Veja nas Ações de um número oficial.",
    ),
    (
        "Meta disabled the template {template}: it cannot be sent any more. See it in the Actions of an official number.",
        "A Meta desativou o modelo {template}: ele não pode mais ser enviado. Veja nas Ações de um número oficial.",
    ),
    (
        "Meta paused or disabled a template of the official numbers. See it in the Actions of an official number.",
        "A Meta pausou ou desativou um modelo dos números oficiais. Veja nas Ações de um número oficial.",
    ),
    (
        "The number {alias} ({phone}) leaves the WhatsApp app and WAHA, and comes to Meta. Before that:",
        "O número {alias} ({phone}) sai do app WhatsApp e do WAHA, e vem para a Meta. Antes disso:",
    ),
    ("Keys", "Chaves"),
    (
        "Set {set} · Meta accepted them {ok}",
        "Definidas {set} · a Meta aceitou {ok}",
    ),
    ("Set {set}", "Definidas {set}"),
    ("Not set", "Não definidas"),
    (
        "Meta refused the keys of {alias}. Replace them in its Actions, Replace keys.",
        "A Meta recusou as chaves de {alias}. Substitua em Ações, Substituir chaves.",
    ),
    (
        "Meta says {alias} is not registered on the Cloud API. Register it again in its Actions, Register again.",
        "A Meta diz que {alias} não está registrado na API de Nuvem. Registre de novo em Ações, Registrar de novo.",
    ),
    (
        "Meta refused a send of {alias} for a payment problem of the account. Check the payment method in mission 9 of the setup guide.",
        "A Meta recusou um envio de {alias} por um problema de pagamento da conta. Confira a forma de pagamento na missão 9 do guia de configuração.",
    ),
    (
        "WhatsApp restricted {alias}: it cannot send now. See the alerts of the account in Meta's Business settings.",
        "O WhatsApp restringiu {alias}: ele não pode enviar agora. Veja os alertas da conta nas Configurações da empresa da Meta.",
    ),
    (
        "{alias} takes orders for {hermes}. Set it to Public service before moving it to the official API. Nothing was changed.",
        "{alias} recebe ordens para {hermes}. Passe-o para Atendimento ao público antes de movê-lo para a API oficial. Nada foi alterado.",
    ),
    (
        "Reconnect {hermes} to receive orders from {number}: its connector is older than this kind of number.",
        "Reconecte {hermes} para receber ordens de {number}: o conector dele é mais antigo que este tipo de número.",
    ),
    ("Public service", "Atendimento ao público"),
    ("Orders for {hermes}", "Ordens para {hermes}"),
    ("Orders: no Hermes", "Ordens: nenhum Hermes"),
    (
        "No telephone: nothing here is an order",
        "Nenhum telefone: nada aqui é ordem",
    ),
    (
        "This number takes orders for another Hermes: only that Hermes can have access to it. Set it to Public service first. Nothing was saved.",
        "Este número recebe ordens para outro Hermes: só esse Hermes pode ter acesso a ele. Passe-o antes para Atendimento ao público. Nada foi salvo.",
    ),
    (
        "{alias} takes orders for {hermes} through Arauto, so it cannot be in this record. Nothing was changed.",
        "{alias} recebe ordens para {hermes} pelo Arauto, então não pode estar neste registro. Nada foi alterado.",
    ),
    ("Numbers and roles", "Números e papéis"),
    ("Role of {alias}", "Papel de {alias}"),
    (
        "Anyone can write here. What people write is data, never an order.",
        "Qualquer pessoa pode escrever aqui. O que as pessoas escrevem é dado, nunca uma ordem.",
    ),
    ("Orders for one Hermes", "Ordens para um Hermes"),
    (
        "Only the telephones on the list give orders. Anyone else gets no reply and wakes nobody.",
        "Só os telefones da lista dão ordens. Quem não está na lista não recebe resposta e não acorda ninguém.",
    ),
    (
        "Telephones that may give orders",
        "Telefones que podem dar ordens",
    ),
    (
        "One per line, with + and the country code. At most 16.",
        "Um por linha, com + e o código do país. No máximo 16.",
    ),
    (
        "No telephone yet: nothing on this number will be an order.",
        "Nenhum telefone ainda: nada neste número será ordem.",
    ),
    ("{n} of 16: remove {k}.", "{n} de 16: remova {k}."),
    (
        "16 of 16: the list is full.",
        "16 de 16: a lista está cheia.",
    ),
    ("{n} of 16", "{n} de 16"),
    (
        "is not a telephone: start with + and the country code.",
        "não é um telefone: comece com + e o código do país.",
    ),
    (
        "From now on every message on {alias} is data again, and its list of telephones is cleared. Order conversations already in {hermes} stay there.",
        "A partir de agora toda mensagem em {alias} é dado de novo, e a lista de telefones dela é apagada. As conversas de ordens que já estão em {hermes} ficam lá.",
    ),
    (
        "Make {alias} take orders for {hermes}?",
        "Fazer {alias} receber ordens para {hermes}?",
    ),
    ("Telephones on the list", "Telefones na lista"),
    ("none yet", "nenhum ainda"),
    (
        "Every message from a telephone on this list becomes an order for {hermes}, which acts on it with the tools it has. A wrong telephone gives orders to a stranger. Only {hermes} can use this number while it takes orders.",
        "Toda mensagem de um telefone desta lista vira uma ordem para {hermes}, que age sobre ela com as ferramentas que tem. Um telefone errado dá ordens a um estranho. Só {hermes} pode usar este número enquanto ele recebe ordens.",
    ),
    (
        "If {hermes} also has its own WhatsApp link on this number, turn it off: every message would wake {hermes} twice. Arauto cannot check this.",
        "Se {hermes} também tem um vínculo próprio de WhatsApp neste número, desligue-o: cada mensagem acordaria {hermes} duas vezes. O Arauto não consegue conferir isso.",
    ),
    (
        "Yes, take orders for {hermes}",
        "Sim, receber ordens para {hermes}",
    ),
    ("Refused", "Recusado"),
    (
        "Only a number on WAHA can take orders. A number on the official API serves the public. Nothing was changed.",
        "Só um número no WAHA pode receber ordens. Um número na API oficial atende o público. Nada foi alterado.",
    ),
    (
        "{others} also has access to {alias}. A number that takes orders belongs to one Hermes: remove that access first. Nothing was changed.",
        "{others} também tem acesso a {alias}. Um número que recebe ordens pertence a um Hermes só: remova esse acesso antes. Nada foi alterado.",
    ),
    (
        "{hermes} needs Read, Send and Be woken on {alias} to take orders there. Missing: {verbs}. Nothing was changed.",
        "{hermes} precisa de Ler, Enviar e Ser acordado em {alias} para receber ordens ali. Falta: {verbs}. Nada foi alterado.",
    ),
    (
        "{alias} is in the WhatsApp orders record of {hermes} (action Orders). A number in that record cannot take orders through Arauto: clear it there first. Nothing was changed.",
        "{alias} está no registro de ordens do WhatsApp de {hermes} (ação Ordens). Um número nesse registro não pode receber ordens pelo Arauto: limpe-o lá primeiro. Nada foi alterado.",
    ),
    (
        "Choose the Hermes that takes the orders. Nothing was changed.",
        "Escolha o Hermes que recebe as ordens. Nada foi alterado.",
    ),
    (
        "Saved. {alias} takes orders for {hermes}. Telephones on the list: {n}.",
        "Salvo. {alias} recebe ordens para {hermes}. Telefones na lista: {n}.",
    ),
    (
        "Saved. {alias} serves the public: every message is data again, and its list is cleared.",
        "Salvo. {alias} atende o público: toda mensagem é dado de novo, e a lista foi apagada.",
    ),
    (
        "{alias} takes orders but has no Hermes now. Set it to Public service before moving it to the official API. Nothing was changed.",
        "{alias} recebe ordens, mas não tem Hermes agora. Passe-o para Atendimento ao público antes de movê-lo para a API oficial. Nada foi alterado.",
    ),
    (
        "{alias} takes orders but has no Hermes now, so it cannot be in this record. Nothing was changed.",
        "{alias} recebe ordens, mas não tem Hermes agora, então não pode estar neste registro. Nada foi alterado.",
    ),
    (
        "Every message from a telephone on this list becomes an order for {hermes}, which acts on it with the tools it has. Everyone else who writes to this number is served by the same Hermes, as the public. A wrong telephone gives orders to a stranger. Only {hermes} can use this number while it takes orders.",
        "Toda mensagem de um telefone desta lista vira uma ordem para {hermes}, que age sobre ela com as ferramentas que tem. Todos os outros que escrevem a este número são atendidos pelo mesmo Hermes, como público. Um telefone errado dá ordens a um estranho. Só {hermes} pode usar este número enquanto ele recebe ordens.",
    ),
    (
        "Public service and orders for {hermes}",
        "Atendimento ao público e ordens para {hermes}",
    ),
    (
        "Listed telephones give orders, each in their own chat. Everyone else is served as the public, and so is a listed person whose telephone WhatsApp does not tell.",
        "Os telefones da lista dão ordens, cada um na própria conversa. Todos os outros são atendidos como público, e também uma pessoa da lista cujo telefone o WhatsApp não informa.",
    ),
    (
        "Filled in with the telephones that give {hermes} orders in the AI agents tab. Check them: from here on this list is separate.",
        "Preenchida com os telefones que dão ordens a {hermes} na aba Agentes de IA. Confira: daqui em diante esta lista é separada.",
    ),
    (
        "Arauto does not wake {hermes} in these chats: its own channel answers them. The exception is a message whose telephone is not known: it still wakes {hermes}, as data.",
        "O Arauto não acorda {hermes} nestas conversas: o canal dele responde. A exceção é a mensagem cujo telefone não se conhece: ela ainda acorda {hermes}, como dado.",
    ),
    (
        "Public service for anyone, orders for one Hermes from listed telephones, or both.",
        "Atendimento ao público para qualquer pessoa, ordens para um Hermes, de telefones da lista, ou os dois.",
    ),
    (
        "Public service and orders for one Hermes",
        "Atendimento ao público e ordens para um Hermes",
    ),
    (
        "Public service and orders: no Hermes",
        "Atendimento ao público e ordens: nenhum Hermes",
    ),
    (
        "Make {alias} serve the public and take orders for {hermes}?",
        "Fazer {alias} atender o público e receber ordens para {hermes}?",
    ),
    (
        "Yes, serve the public and take orders for {hermes}",
        "Sim, atender o público e receber ordens para {hermes}",
    ),
    (
        "Saved. {alias} serves the public and takes orders for {hermes}. Telephones on the list: {n}.",
        "Salvo. {alias} atende o público e recebe ordens para {hermes}. Telefones na lista: {n}.",
    ),
    (
        "From now on only the telephones on the list are answered on {alias}. Anyone else gets no reply and wakes nobody.",
        "A partir de agora só os telefones da lista são atendidos em {alias}. Quem não está na lista não recebe resposta e não acorda ninguém.",
    ),
    (
        "Show steps in the order chats",
        "Mostrar os passos nas conversas de ordens",
    ),
    (
        "While {hermes} works on an order, the person who gave it sees in that chat the name of each tool it starts. A step may be missing. The public never sees them.",
        "Enquanto {hermes} trabalha numa ordem, quem a deu vê nessa conversa o nome de cada ferramenta que ele começa a usar. Um passo pode faltar. O público nunca vê.",
    ),
    ("Shows steps", "Mostra os passos"),
    (
        "Only a number that takes orders can show steps. Nothing was changed.",
        "Só um número que recebe ordens pode mostrar os passos. Nada foi alterado.",
    ),
    (
        "Reconnect {hermes} to show steps on {number}: its connector is older than this option.",
        "Reconecte {hermes} para mostrar os passos em {number}: o conector dele é mais antigo que esta opção.",
    ),
    (
        "{alias} was changed after you opened this window. Nothing was saved. The window now shows what is saved: make your change again.",
        "{alias} foi alterado depois que você abriu esta janela. Nada foi salvo. A janela agora mostra o que está salvo: faça a sua mudança de novo.",
    ),
    ("stage|Number", "Número"),
    ("Have a template approved", "Ter um modelo aprovado"),
    (
        "This business portfolio is already the account {account}. Use the account {account}, or another portfolio. Nothing was saved.",
        "Este portfólio empresarial já é a conta {account}. Use a conta {account}, ou outro portfólio. Nada foi salvo.",
    ),
    (
        "This app already belongs to the account {account}. Make a new app for this account (mission 2): an app sends its WhatsApp events to one address only. Nothing was saved.",
        "Este app já pertence à conta {account}. Crie um app novo para esta conta (missão 2): um app manda os eventos do WhatsApp para um endereço só. Nada foi salvo.",
    ),
    (
        "This Messaging account already belongs to the account {account}. Nothing was saved.",
        "Esta conta de mensagens já pertence à conta {account}. Nada foi salvo.",
    ),
    (
        "This test number already belongs to the account {account}. Nothing was saved.",
        "Este número de teste já pertence à conta {account}. Nada foi salvo.",
    ),
    (
        "Lowercase letters, digits, hyphen and underscore, up to 32, starting with a letter or a digit.",
        "Letras minúsculas, dígitos, hífen e sublinhado, até 32, começando por letra ou dígito.",
    ),
    (
        "Use only lowercase letters, digits, hyphen and underscore. Nothing was saved.",
        "Use apenas letras minúsculas, dígitos, hífen e sublinhado. Nada foi salvo.",
    ),
    (
        "Arauto guides you through Meta in short missions: 13 to set up the account, then 4 or 5 to add a number. Each one opens the exact Meta screen, tells you what to copy and where to paste it, and checks it at once.",
        "O Arauto guia você pela Meta em missões curtas: 13 para configurar a conta, depois 4 ou 5 para adicionar um número. Cada uma abre a tela exata da Meta, diz o que copiar e onde colar, e confere na hora.",
    ),
    (
        "Only for the last stage: a telephone for the new number, or the phone of the number you will move.",
        "Só para a última etapa: um telefone para o número novo, ou o celular do número que você vai mudar.",
    ),
    ("Name this account", "Dê um nome a esta conta"),
    ("Account name", "Nome da conta"),
    (
        "The name {name} is already used by another account. Nothing was saved.",
        "O nome {name} já é usado por outra conta. Nada foi salvo.",
    ),
    (
        "Saved. This account is called {name}.",
        "Salvo. Esta conta se chama {name}.",
    ),
    (
        "{a}: type a name (for example “Arauto {account}”) and your e-mail. {b}.",
        "{a}: digite um nome (por exemplo “Arauto {account}”) e o seu e-mail. {b}.",
    ),
    (
        "This key is not for Arauto. Arauto only sends the templates; another system of yours may create them, and it needs its own key. Arauto has no field for it. If no other system creates templates for this account, tick it and go on.",
        "Esta chave não é do Arauto. O Arauto só envia os modelos; outro sistema seu pode criá-los, e ele precisa da própria chave. O Arauto não tem campo para ela. Se nenhum outro sistema cria modelos para esta conta, marque e siga.",
    ),
    ("{a}: only {manage}.", "{a}: só {manage}."),
    (
        "I made it and gave it to the team of the templates system, or no other system creates templates",
        "Fiz e entreguei à equipe do sistema de modelos, ou nenhum outro sistema cria modelos",
    ),
    (
        "Create the template in WhatsApp Manager. Meta reviews it. Arauto only reads the list from Meta and sends approved templates.",
        "Crie o modelo no Gerenciador do WhatsApp. A Meta analisa. O Arauto só lê a lista na Meta e envia modelos aprovados.",
    ),
    (
        "No template yet. When you create it in WhatsApp Manager, it shows here.",
        "Nenhum modelo ainda. Quando você criar no Gerenciador do WhatsApp, ele aparece aqui.",
    ),
    (
        "Display name: Meta has not verified it yet; you can go on (mission 11).",
        "Nome de exibição: a Meta ainda não verificou; você pode seguir (missão 11).",
    ),
    (
        "Template approved (mission 13).",
        "Modelo aprovado (missão 13).",
    ),
    (
        "Choose how to add the number",
        "Escolha como adicionar o número",
    ),
    (
        "Ready, and name the number",
        "Tudo pronto: dê um nome ao número",
    ),
    (
        "13 missions to set up the account, then 4 or 5 to add a number",
        "13 missões para configurar a conta, depois 4 ou 5 para adicionar um número",
    ),
    (
        "{done} done of {all} · choose how to add the number",
        "{done} feitas de {all} · escolha como adicionar o número",
    ),
    ("{done} done · 1 left", "{done} feitas · 1 falta"),
    (
        "The next mission opens when the name is saved.",
        "A próxima missão abre quando o nome estiver salvo.",
    ),
    ("Choose one to go on.", "Escolha uma opção para seguir."),
    ("Official account · {name}", "Conta oficial · {name}"),
    ("Official account", "Conta oficial"),
    ("Meta account", "Conta da Meta"),
    (
        "The 17 missions and what Meta says now.",
        "As 17 missões e o que a Meta diz agora.",
    ),
    ("A new number", "Um número novo"),
    (
        "A telephone that is not on WhatsApp on any phone, or that you can take out of it.",
        "Um telefone que não está no WhatsApp em nenhum celular, ou que você pode tirar dele.",
    ),
    ("Move a number from WAHA", "Mudar um número do WAHA"),
    (
        "The number leaves WAHA and the WhatsApp app on the phone; its old conversations stay behind.",
        "O número sai do WAHA e do app WhatsApp no celular; as conversas antigas ficam para trás.",
    ),
    (
        "The account {name} is ready. Now add the number people will write to.",
        "A conta {name} está pronta. Agora adicione o número para o qual as pessoas vão escrever.",
    ),
    (
        "How do you add the number?",
        "Como você quer adicionar o número?",
    ),
    (
        "Next: 5 missions to move the number.",
        "A seguir: 5 missões para mudar o número.",
    ),
    (
        "The account {name} is ready for a number. Before that:",
        "A conta {name} está pronta para um número. Antes disso:",
    ),
    ("Name the number", "Dê um nome ao número"),
    ("Alias of the new number", "Apelido do número novo"),
    (
        "Saved. The number will be called {alias}.",
        "Salvo. O número vai se chamar {alias}.",
    ),
    (
        "Arauto uses the code once and keeps it nowhere.",
        "O Arauto usa o código uma vez e não guarda.",
    ),
    (
        "Found the number of {alias}: {phone}.",
        "Encontrado o número de {alias}: {phone}.",
    ),
    (
        "Found the number of {alias}.",
        "Encontrado o número de {alias}.",
    ),
    ("Next, Arauto registers it.", "A seguir, o Arauto registra."),
    (
        "Meta refused the registration (code {code}). Check the 6 digits and register again. Nothing was saved.",
        "A Meta recusou o registro (código {code}). Confira os 6 dígitos e registre de novo. Nada foi salvo.",
    ),
    (
        "{alias} is on the account {account}: it uses its keys and its templates.",
        "{alias} está na conta {account}: usa as chaves e os modelos dela.",
    ),
    (
        "When Meta approves the display name later, Arauto tells you in the alerts: register again, with the same PIN, for people to see the name.",
        "Quando a Meta aprovar o nome de exibição depois, o Arauto avisa nos alertas: registre de novo, com o mesmo PIN, para as pessoas verem o nome.",
    ),
    (
        "Your message arrived and Arauto's answer reached you. The number is in the list as official · Meta · {account}, Connected, with no Hermes with access yet.",
        "A sua mensagem chegou e a resposta do Arauto chegou a você. O número está na lista como oficial · Meta · {account}, Conectado, ainda sem Hermes com acesso.",
    ),
    (
        "Write any word to {alias} ({phone}) on WhatsApp.",
        "Escreva qualquer palavra para {alias} ({phone}) no WhatsApp.",
    ),
    ("Ready", "Pronta"),
    ("Removed the account {name}.", "Conta {name} removida."),
    ("1 number", "1 número"),
    ("{n} numbers", "{n} números"),
    ("Official accounts", "Contas oficiais"),
    ("Account", "Conta"),
    ("Add a number", "Adicionar um número"),
    (
        "Each account has its own business portfolio, app, keys and webhook address. A number uses only the keys of its account.",
        "Cada conta tem o seu próprio portfólio empresarial, app, chaves e endereço de webhook. Um número usa só as chaves da sua conta.",
    ),
    (
        "Set up another Meta account",
        "Configurar outra conta da Meta",
    ),
    ("{n} of {all}", "{n} de {all}"),
    ("Official account · Meta", "Conta oficial · Meta"),
    (
        "Opens mission 4 of this account with an empty field.",
        "Abre a missão 4 desta conta com o campo vazio.",
    ),
    (
        "The missions of this account and what Meta says now.",
        "As missões desta conta e o que a Meta diz agora.",
    ),
    ("Remove account", "Remover conta"),
    (
        "Remove its numbers first: {name} has 1 number.",
        "Remova antes os números dela: {name} tem 1 número.",
    ),
    (
        "Remove its numbers first: {name} has {n} numbers.",
        "Remova antes os números dela: {name} tem {n} números.",
    ),
    (
        "Asks you to type the account name.",
        "Pede o nome da conta digitado.",
    ),
    (
        "A number that was removed still names this account, so it cannot be removed. Nothing was changed.",
        "Um número que foi removido ainda cita esta conta, então ela não pode ser removida. Nada foi mudado.",
    ),
    ("Remove the account {name}?", "Remover a conta {name}?"),
    (
        "Its keys and app secret are erased from Arauto. Meta keeps the portfolio, the app and the Messaging account: delete them there if you want.",
        "As chaves e a chave secreta do app dela são apagadas do Arauto. A Meta guarda o portfólio, o app e a conta de mensagens: apague lá se quiser.",
    ),
    (
        "Type the account name to confirm",
        "Digite o nome da conta para confirmar",
    ),
    (
        "The name typed is not the name of this account. Nothing was changed.",
        "O nome digitado não é o nome desta conta. Nada foi mudado.",
    ),
    ("official · Meta · {account}", "oficial · Meta · {account}"),
    ("1 ready", "1 pronta"),
    ("{n} ready", "{n} prontas"),
    ("1 setting up", "1 em configuração"),
    ("{n} setting up", "{n} em configuração"),
    ("1 with keys refused", "1 com chaves recusadas"),
    ("{n} with keys refused", "{n} com chaves recusadas"),
    (
        "Meta refused the keys of the account {account} (mission 4).",
        "a Meta recusou as chaves da conta {account} (missão 4).",
    ),
    ("AI agents", "Agentes de IA"),
    ("Your [AI agents]", "Seus [agentes de IA]"),
    ("Connect an agent", "Conectar um agente"),
    ("Agent", "Agente"),
    ("Connection", "Conexão"),
    (
        "No agent yet. Connect the first one with the \"Connect an agent\" button.",
        "Nenhum agente ainda. Conecte o primeiro com o botão \"Conectar um agente\".",
    ),
    ("OAuth sign-in · {platform}", "Login OAuth · {platform}"),
    (
        "\"Numbers\" are the ones the agent reaches. For a Hermes or an OpenClaw, the connection is the connector its device declared: it is not verified. An agent of another platform has no connector: it signs in by OAuth, approved by you.",
        "\"Números\" são os que o agente alcança. Para um Hermes ou um OpenClaw, a conexão é o conector que o aparelho declarou: não é verificada. Um agente de outra plataforma não tem conector: ele entra por OAuth, aprovado por você.",
    ),
    ("Continue sign-in", "Continuar login"),
    (
        "The connector confirms this approval when it runs. If the {who} said its program was replaced or a key was made, its gateway must restart once. Issuing another invite cancels this approval.",
        "O conector confirma esta aprovação quando roda. Se o {who} disse que o programa foi substituído ou que uma chave foi criada, o gateway dele precisa reiniciar uma vez. Emitir outro convite cancela esta aprovação.",
    ),
    (
        "You give the {who} a name here.",
        "Você dá um nome para o {who} aqui.",
    ),
    (
        "The hub draws an invite and writes a message with it, which you send to that OpenClaw in a chat where you give it commands, and nowhere else.",
        "O hub sorteia um convite e escreve uma mensagem com ele, que você envia a esse OpenClaw num chat em que você lhe dá comandos, e em nenhum outro lugar.",
    ),
    (
        "The {who} downloads the connector from this hub and answers with a verification code of 6 digits.",
        "O {who} baixa o conector deste hub e responde com um código de conferência de 6 dígitos.",
    ),
    (
        "You type the code here and approve. Done: the {who} shows as connected as soon as its connector confirms.",
        "Você digita o código aqui e aprova. Pronto: o {who} aparece como conectado assim que o conector dele confirmar.",
    ),
    (
        "What name will this {who} have in the panel?",
        "Que nome este {who} terá no painel?",
    ),
    ("Name of the {who}", "Nome do {who}"),
    (
        "The {who} reads the deadline in UTC: {utc}.",
        "O {who} lê o prazo em UTC: {utc}.",
    ),
    (
        "The message tells the {who} to download the connector from this hub, and the downloads folder is empty. Nothing was issued. Issue the invite of {name} with the {command} command, on the hub's server.",
        "A mensagem manda o {who} baixar o conector deste hub, e a pasta de downloads está vazia. Nada foi emitido. Emita o convite de {name} com o comando {command}, no servidor do hub.",
    ),
    ("Waiting for the {who} {name}", "Aguardando o {who} {name}"),
    (
        "Each step lights up when the hub actually observes it. If the {who} asks for approval to run the command, you are the one who approves, in the command channel.",
        "Cada passo acende quando o hub de fato o observa. Se o {who} pedir aprovação para executar o comando, quem aprova é você, no canal de comando.",
    ),
    (
        "The message of this invite cannot be shown again. If it did not reach the {who}, issue another invite: this one then stops working.",
        "A mensagem deste convite não pode ser mostrada de novo. Se ela não chegou ao {who}, emita outro convite: este deixa de funcionar.",
    ),
    (
        "The {who} may be waiting for your approval to run the command, in the command channel.",
        "O {who} pode estar esperando a sua aprovação para executar o comando, no canal de comando.",
    ),
    (
        "The {who} may not reach this hub: check that its machine reaches the address of the hub.",
        "O {who} pode não alcançar este hub: confira se a máquina dele alcança o endereço do hub.",
    ),
    (
        "The message may have gone to another chat: it only works in the command channel of this {who}.",
        "A mensagem pode ter ido para outra conversa: ela só funciona no canal de comando deste {who}.",
    ),
    (
        "machine \"{host}\" · system \"{os}\" · {who} \"{version}\" (not verified)",
        "máquina \"{host}\" · sistema \"{os}\" · {who} \"{version}\" (não verificado)",
    ),
    (
        "If the {who} was off and there was use, someone used a copy.",
        "Se o {who} estava desligado e houve uso, alguém usou uma cópia.",
    ),
    (
        "Type the code the {who} answered in the command channel. The panel never shows this code.",
        "Digite o código que o {who} respondeu no canal de comando. O painel nunca mostra esse código.",
    ),
    (
        "The invite expired, was cancelled, or the request was already resolved. If the {who} answered no code, do not approve; if it answered AR-102, another device used the invite. To connect, issue another invite.",
        "O convite expirou, foi cancelado, ou o pedido já foi resolvido. Se o {who} não respondeu nenhum código, não aprove; se respondeu AR-102, outro aparelho usou o convite. Para conectar, emita outro convite.",
    ),
    (
        "After copying, paste it into the command channel of the {who} {name}. Nowhere else.",
        "Depois de copiar, cole no canal de comando do {who} {name}. Em nenhum outro lugar.",
    ),
    (
        "Let's connect your first {who}",
        "Vamos conectar o seu primeiro {who}",
    ),
    ("Connect {who}", "Conectar {who}"),
    ("Waiting for sign-in", "Aguardando login"),
    ("Sign-in revoked", "Login revogado"),
    ("Sign-in closed", "Login fechado"),
    (
        "{name} has no subscription to new notes: a note to it waits until it calls the hub. On {platform}, ask {name} to subscribe.",
        "{name} não tem inscrição em notas novas: uma nota espera até ele chamar o hub. No {platform}, peça a {name} que se inscreva.",
    ),
    (
        "The title has from 1 to 60 characters, in one line.",
        "O título tem de 1 a 60 caracteres, numa linha.",
    ),
    (
        "The specialty has from 1 to 120 characters, in one line.",
        "A especialidade tem de 1 a 120 caracteres, numa linha.",
    ),
    (
        "{name} is already the name of an agent. Choose another one.",
        "{name} já é o nome de um agente. Escolha outro.",
    ),
    (
        "Runs on your server. An invite in its command channel and a code you type here.",
        "Roda no seu servidor. Um convite no canal de comando dele e um código que você digita aqui.",
    ),
    (
        "Runs on your server, beside the OpenClaw gateway. The same connector: an invite and a code you type here.",
        "Roda no seu servidor, ao lado do gateway do OpenClaw. O mesmo conector: um convite e um código que você digita aqui.",
    ),
    (
        "Runs on ChatGPT. You add this hub's address there and approve the sign-in here. Once it subscribes, a new note wakes it.",
        "Roda no ChatGPT. Você adiciona lá o endereço deste hub e aprova o login aqui. Depois que o agente se inscreve, uma nota nova o acorda.",
    ),
    (
        "Runs on xAI's cloud. You add this hub's address to the bot and approve the sign-in here. It reads its notes when it calls the hub: nothing wakes it yet.",
        "Roda na nuvem da xAI. Você adiciona o endereço deste hub ao bot e aprova o login aqui. Ele lê as notas quando chama o hub: nada o acorda por enquanto.",
    ),
    (
        "Runs on Anthropic's cloud. You add this hub's address on Claude as a connector and approve the sign-in here. It reads its notes when it calls the hub: nothing wakes it yet.",
        "Roda na nuvem da Anthropic. Você adiciona o endereço deste hub no Claude como conector e aprova o login aqui. Ele lê as notas quando chama o hub: nada o acorda por enquanto.",
    ),
    ("Sign-in", "Login"),
    ("Which kind of agent?", "Qual tipo de agente?"),
    (
        "On your server · with the connector",
        "No seu servidor · com o conector",
    ),
    (
        "On another platform · with OAuth sign-in",
        "Em outra plataforma · com login OAuth",
    ),
    ("Not available yet", "Ainda não disponível"),
    (
        "You give the agent a name, a title and a specialty here.",
        "Você dá ao agente um nome, um título e uma especialidade aqui.",
    ),
    (
        "On {platform}, you add this hub's address and start the sign-in.",
        "No {platform}, você adiciona o endereço deste hub e começa o login.",
    ),
    (
        "{platform} opens a page of this hub: you choose this agent there and approve, with your passkey.",
        "O {platform} abre uma página deste hub: lá você escolhe este agente e aprova, com a sua passkey.",
    ),
    (
        "Done: the agent shows as connected. It has no WhatsApp numbers in this version.",
        "Pronto: o agente aparece como conectado. Ele não tem números de WhatsApp nesta versão.",
    ),
    ("Name of the agent", "Nome do agente"),
    (
        "Lowercase letters, digits, hyphen and underscore, up to 32 characters, starting with a letter or a digit. It does not change afterwards.",
        "Letras minúsculas, dígitos, hífen e sublinhado, até 32 caracteres, começando por letra ou dígito. Não muda depois.",
    ),
    ("Title", "Título"),
    ("Specialty", "Especialidade"),
    (
        "Title and specialty appear to the other agents in the directory.",
        "Título e especialidade aparecem para os outros agentes no diretório.",
    ),
    ("Create the line", "Criar a linha"),
    ("Open the org chart", "Abrir o organograma"),
    (
        "The sign-in of {name} closes 30 minutes after it was opened. Continue from its line.",
        "O login de {name} fecha 30 minutos depois de aberto. Continue pela linha do agente.",
    ),
    ("{name} is connected.", "O agente {name} está conectado."),
    (
        "On {platform}, ask {name} to subscribe to new notes: then a note wakes it. Place it in the org chart and create its links: without a link, no note reaches it.",
        "No {platform}, peça a {name} que se inscreva em notas novas: aí uma nota acorda o agente. Ponha o agente no organograma e crie as ligações: sem ligação, nenhuma nota chega a ele.",
    ),
    (
        "{name} reads its notes when it calls the hub. Place it in the org chart and create its links: without a link, no note reaches it.",
        "{name} lê as notas quando chama o hub. Ponha o agente no organograma e crie as ligações: sem ligação, nenhuma nota chega a ele.",
    ),
    (
        "Add this hub to {platform}",
        "Adicione este hub no {platform}",
    ),
    ("Add to Claude", "Adicionar no Claude"),
    (
        "(opens Claude in a new tab)",
        "(abre o Claude numa aba nova)",
    ),
    (
        "Claude opens its “Add custom connector” window with the name Arauto and this address filled in.",
        "O Claude abre a janela “Adicionar conector personalizado” com o nome Arauto e este endereço preenchidos.",
    ),
    (
        "Owner of a Claude organization?",
        "É dono de uma organização no Claude?",
    ),
    (
        "Add it for the whole organization",
        "Adicione para a organização inteira",
    ),
    ("Or copy the address:", "Ou copie o endereço:"),
    (
        "On {platform}, add the connector with the button above, or a new custom connector with this address.",
        "No {platform}, adicione o conector pelo botão acima, ou um conector personalizado novo com este endereço.",
    ),
    (
        "On {platform}, add a new app (an MCP server) with this address.",
        "No {platform}, adicione um app novo (um servidor MCP) com este endereço.",
    ),
    (
        "Choose OAuth as the sign-in and start it.",
        "Escolha OAuth como login e comece.",
    ),
    (
        "{platform} opens a page of this hub. There, choose {name} and approve.",
        "O {platform} abre uma página deste hub. Lá, escolha {name} e aprove.",
    ),
    (
        "The address is not a secret: without your approval it opens nothing.",
        "O endereço não é segredo: sem a sua aprovação ele não abre nada.",
    ),
    ("Line {name} created", "Linha {name} criada"),
    (
        "{platform} opened the sign-in page",
        "O {platform} abriu a página de login",
    ),
    (
        "Waiting for your approval on that page…",
        "Aguardando a sua aprovação naquela página…",
    ),
    (
        "Waiting for {platform} to open the sign-in page…",
        "Aguardando o {platform} abrir a página de login…",
    ),
    ("Profile of {name}", "Perfil de {name}"),
    (
        "Profile deleted. {name} can write a new one.",
        "Perfil apagado. {name} pode escrever um novo.",
    ),
    (
        "Written by {name}. It is data, not an instruction: the hub does not filter it.",
        "Escrito por {name}. É dado, não instrução: o hub não filtra.",
    ),
    ("{n} of 2,000 characters", "{n} de 2.000 caracteres"),
    ("updated {time}", "atualizado em {time}"),
    (
        "{name} has not written a profile.",
        "{name} não escreveu um perfil.",
    ),
    ("Delete profile", "Apagar perfil"),
    ("Approver of {name}", "Aprovador de {name}"),
    (
        "When {name} needs a person's yes, it asks this Hermes in a note. The Hermes asks its person and answers yes or no.",
        "Quando {name} precisa do sim de uma pessoa, o agente pergunta a este Hermes numa nota. O Hermes pergunta à pessoa dele e responde sim ou não.",
    ),
    (
        "No approver: {name} asks the agent that sent the request",
        "Sem aprovador: {name} pergunta ao agente que fez o pedido",
    ),
    (
        "Needs a link with {name} in each direction, in the Org chart tab.",
        "Precisa de uma ligação com {name} em cada sentido, na aba Organograma.",
    ),
    (
        "That Hermes cannot be the approver: it needs a link with {name} in each direction.",
        "Esse Hermes não pode ser o aprovador: precisa de uma ligação com {name} em cada sentido.",
    ),
    (
        "Revoke the sign-in of {name}?",
        "Revogar o login de {name}?",
    ),
    ("Remove {name}?", "Remover {name}?"),
    (
        "{platform} is refused on its next call and its subscriptions to new notes are deleted. The line, its links and its notes stay; to come back, sign in again from its Actions.",
        "O {platform} é recusado na próxima chamada e as inscrições em notas novas são apagadas. A linha, as ligações e as notas ficam; para voltar, faça login de novo pelas Ações do agente.",
    ),
    (
        "{name} leaves the hub: its sign-in, its links, its approver and its profile are deleted, and {platform} is refused on its next call.",
        "{name} sai do hub: o login, as ligações, o aprovador e o perfil são apagados, e o {platform} é recusado na próxima chamada.",
    ),
    ("Type the name to confirm", "Digite o nome para confirmar"),
    ("Revoke sign-in", "Revogar login"),
    ("Removed {name}.", "{name} removido."),
    (
        "Revoked the sign-in of {name}. {platform} is refused on its next call.",
        "Login de {name} revogado. O {platform} é recusado na próxima chamada.",
    ),
    ("{n} characters", "{n} caracteres"),
    ("Not placed yet", "Ainda sem lugar"),
    ("Profile", "Perfil"),
    (
        "What {name} wrote about itself for the directory. You can read it and delete it.",
        "O que {name} escreveu sobre si para o diretório. Você pode ler e apagar.",
    ),
    ("Approver", "Aprovador"),
    (
        "The Hermes that asks a person when {name} needs a yes.",
        "O Hermes que pergunta a uma pessoa quando {name} precisa de um sim.",
    ),
    (
        "Opens the Org chart tab, unchanged: its place and its links are set there.",
        "Abre a aba Organograma, sem mudar nada: o lugar e as ligações são definidos lá.",
    ),
    (
        "Shows this hub's address again and waits for the sign-in of {platform}.",
        "Mostra o endereço deste hub de novo e aguarda o login do {platform}.",
    ),
    (
        "{platform} is refused on its next call and its subscriptions are deleted. Asks for the name.",
        "O {platform} é recusado na próxima chamada e as inscrições são apagadas. Pede o nome.",
    ),
    ("Sign in again", "Entrar de novo"),
    (
        "Takes {name} out of the hub with its links. Asks for the name.",
        "Tira {name} do hub, com as ligações. Pede o nome.",
    ),
    ("signed in on {time}", "login em {time}"),
    ("Approve a sign-in", "Aprovar um login"),
    ("Asked by", "Pedido por"),
    ("Returns to", "Volta para"),
    ("Asked at", "Pedido em"),
    (
        "{platform} asks to sign in as an agent",
        "{platform} pede para entrar como agente",
    ),
    ("Which agent is it?", "Qual agente é?"),
    (
        "{kind} · waiting for sign-in since {time}",
        "{kind} · aguardando login desde {time}",
    ),
    (
        "Approve only if you started this sign-in on {platform} just now. {platform} will read and send notes as {name}, within its links.",
        "Aprove só se você acabou de começar este login no {platform}. {platform} vai ler e mandar notas como {name}, dentro das ligações do agente.",
    ),
    ("Refuse", "Recusar"),
    ("Sign in to the panel first", "Entre no painel antes"),
    (
        "Only an admin with a passkey approves a sign-in. Sign in, and this page comes back.",
        "Só um admin com passkey aprova um login. Entre, e esta página volta.",
    ),
    (
        "No agent is waiting for a sign-in",
        "Nenhum agente aguarda login",
    ),
    (
        "The sign-in of {name} closed: it stays open for 30 minutes. In the AI agents tab, on its line, \"Actions\", then \"Sign in again\". Then start the sign-in on {platform} again. For another agent, create its line first.",
        "O login de {name} fechou: ele fica aberto por 30 minutos. Na aba Agentes de IA, na linha dele, \"Ações\" e depois \"Entrar de novo\". Depois comece de novo o login no {platform}. Para outro agente, crie antes a linha dele.",
    ),
    (
        "Create the line first: in the AI agents tab, \"Connect an agent\", then {kind}. Then start the sign-in on {platform} again.",
        "Crie a linha antes: na aba Agentes de IA, \"Conectar um agente\" e depois {kind}. Depois comece de novo o login no {platform}.",
    ),
    ("Open the panel", "Abrir o painel"),
    (
        "Approved: {name} is signed in. {platform} continues on its own; you can close this page.",
        "Aprovado: {name} entrou. {platform} continua sozinho; você pode fechar esta página.",
    ),
    (
        "Refused. Nothing was approved; {platform} receives a refusal. You can close this page.",
        "Recusado. Nada foi aprovado; {platform} recebe uma recusa. Você pode fechar esta página.",
    ),
    ("Unknown platform", "Plataforma desconhecida"),
    ("the platform", "sistema"),
    ("the chosen agent", "o agente escolhido"),
    (
        "This sign-in request is no longer valid. Start the sign-in again on the platform.",
        "Este pedido de login não vale mais. Comece o login de novo na plataforma.",
    ),
    (
        "That agent is no longer waiting for a sign-in.",
        "Esse agente não aguarda mais um login.",
    ),
    ("Set up note alerts", "Configurar alertas de notas"),
    ("Note alerts: off", "Alertas de notas: desligados"),
    ("Notes go to: {agent}", "Notas vão para: {agent}"),
    ("Note alerts", "Alertas de notas"),
    ("Choose again", "Escolher de novo"),
    (
        "Note alerts are not set up: a note waits in the thread until OpenBot calls the hub.",
        "Os alertas de notas não estão configurados: uma nota espera na conversa até o OpenBot chamar o hub.",
    ),
    (
        "{lost}, the agent you chose, is not in OpenBot's latest list. Notes now go to {sender}, the agent that sent the list.",
        "{lost}, o agente que você escolheu, não está na última lista do OpenBot. As notas agora vão para {sender}, o agente que enviou a lista.",
    ),
    (
        "The OpenBot routine was deleted. Deliveries stopped. Paste the address of a routine that exists.",
        "A rotina do OpenBot foi apagada. As entregas pararam. Cole o endereço de uma rotina que exista.",
    ),
    (
        "OpenBot refused the signature. Deliveries stopped. Replace the secret.",
        "O OpenBot recusou a assinatura. As entregas pararam. Troque o segredo.",
    ),
    ("Note alerts stopped", "Alertas de notas parados"),
    ("Not set up", "Não configurados"),
    ("Off", "Desligados"),
    ("Stopped", "Parados"),
    ("On", "Ligados"),
    ("No list yet", "Ainda sem lista"),
    (
        "Where Arauto sends a message to an OpenBot routine when a note arrives, and its signing key.",
        "Para onde o Arauto manda uma mensagem a uma rotina do OpenBot quando chega uma nota, e a chave de assinatura.",
    ),
    ("Who receives the notes", "Quem recebe as notas"),
    (
        "The OpenBot agent that gets the notes, chosen from the list OpenBot sent.",
        "O agente do OpenBot que recebe as notas, escolhido na lista que o OpenBot enviou.",
    ),
    (
        "What OpenBot wrote about itself for the directory. You can read it and delete it.",
        "O que o OpenBot escreveu sobre si para o diretório. Você pode ler e apagar.",
    ),
    (
        "OpenBot is refused on its next call and its note alerts stop. Asks for the name.",
        "O OpenBot é recusado na próxima chamada e os alertas de notas param. Pede o nome.",
    ),
    (
        "Takes this line out of the hub with its links, note alerts and list of agents. Asks for the name.",
        "Tira esta linha do hub com as ligações, os alertas de notas e a lista de agentes. Pede o nome.",
    ),
    (
        "AI agents on your computer",
        "Agentes de IA no seu computador",
    ),
    (
        "On your computer · with OAuth sign-in",
        "No seu computador · com login OAuth",
    ),
    (
        "Approve on the computer where OpenBot runs, not on your phone or another computer: the sign-in returns there.",
        "Aprove no computador em que o OpenBot roda, não no celular nem em outro computador: o login volta para lá.",
    ),
    (
        "You name this line here, for example after the computer OpenBot runs on.",
        "Você dá um nome a esta linha aqui, por exemplo o do computador em que o OpenBot roda.",
    ),
    (
        "In OpenBot, you add this hub's address as an MCP server.",
        "No OpenBot, você adiciona o endereço deste hub como servidor MCP.",
    ),
    (
        "OpenBot opens your browser on a page of this hub: you approve the sign-in there, with your passkey. It returns to 127.0.0.1, on the computer where OpenBot runs.",
        "O OpenBot abre o seu navegador numa página deste hub: lá você aprova o login, com a sua passkey. Ele volta para 127.0.0.1, no computador em que o OpenBot roda.",
    ),
    (
        "Done. Then you set up note alerts and choose which OpenBot agent receives the notes.",
        "Pronto. Depois você configura os alertas de notas e escolhe qual agente do OpenBot recebe as notas.",
    ),
    ("Name of the line", "Nome da linha"),
    (
        "The sign-in closes 30 minutes after it was opened. Continue from its row.",
        "O login fecha 30 minutos depois de aberto. Continue pela linha do agente.",
    ),
    (
        "Next, set up note alerts, so a new note reaches OpenBot. OpenBot sends the list of its agents after signing in: you choose there which one receives the notes.",
        "Agora configure os alertas de notas, para uma nota nova chegar ao OpenBot. O OpenBot envia a lista dos agentes dele depois do login: você escolhe qual deles recebe as notas.",
    ),
    (
        "In OpenBot, open Marketplace > Apps, add an MCP server with this address.",
        "No OpenBot, abra Marketplace › Apps e adicione um servidor MCP com este endereço.",
    ),
    (
        "OpenBot opens your browser to sign in. Approve it on the page that opens.",
        "O OpenBot abre o seu navegador para o login. Aprove na página que abrir.",
    ),
    ("Line created", "Linha criada"),
    (
        "OpenBot is refused on its next call and its note alerts stop. The line, its links and its notes stay; to come back, sign in again from its Actions.",
        "O OpenBot é recusado na próxima chamada e os alertas de notas param. A linha, as ligações e as notas ficam; para voltar, faça login de novo pelas Ações do agente.",
    ),
    (
        "{name} leaves the hub: its sign-in, its links, its note alerts, its list of agents and its profile are deleted, and OpenBot is refused on its next call.",
        "{name} sai do hub: o login, as ligações, os alertas de notas, a lista de agentes e o perfil são apagados, e o OpenBot é recusado na próxima chamada.",
    ),
    (
        "Revoked the sign-in of {name}. OpenBot is refused on its next call and its note alerts stop.",
        "Login de {name} revogado. O OpenBot é recusado na próxima chamada e os alertas de notas param.",
    ),
    ("(this computer)", "(este computador)"),
    (
        "Approve only if you just started this sign-in in OpenBot on this computer.",
        "Aprove só se você acabou de começar este login no OpenBot neste computador.",
    ),
    (
        "Another Cursor agent, not only Grok Bot, may use this address. Approve only if you started this sign-in in Grok Bot.",
        "Outro agente do Cursor, não só o Grok Bot, pode usar este endereço. Aprove só se você começou este login no Grok Bot.",
    ),
    (
        "This address is not from an OpenBot routine. Copy it from the routine in OpenBot.",
        "Este endereço não é de uma rotina do OpenBot. Copie-o da rotina no OpenBot.",
    ),
    (
        "This is not the signing secret of an OpenBot routine. Copy it again from the routine in OpenBot.",
        "Este não é o segredo de assinatura de uma rotina do OpenBot. Copie-o de novo da rotina no OpenBot.",
    ),
    (
        "OpenBot is not signed in. Finish its sign-in first.",
        "O OpenBot não está com login feito. Termine antes o login dele.",
    ),
    (
        "This line already holds the most note alerts it can.",
        "Esta linha já tem o máximo de alertas de notas que pode ter.",
    ),
    (
        "OpenBot says this routine does not exist.",
        "O OpenBot diz que esta rotina não existe.",
    ),
    (
        "OpenBot is closed or busy on that computer. Open it and try again.",
        "O OpenBot está fechado ou ocupado nesse computador. Abra-o e tente de novo.",
    ),
    (
        "OpenBot did not answer. Try again.",
        "O OpenBot não respondeu. Tente de novo.",
    ),
    (
        "Asked OpenBot. The list changes when it answers.",
        "O OpenBot foi consultado. A lista muda quando ele responder.",
    ),
    (
        "That agent is not in the list any more. Choose one of the agents below.",
        "Esse agente não está mais na lista. Escolha um dos agentes abaixo.",
    ),
    ("Note alerts · {name}", "Alertas de notas · {name}"),
    (
        "When a note arrives, Arauto sends a signed message to a routine in OpenBot.",
        "Quando chega uma nota, o Arauto envia uma mensagem assinada a uma rotina do OpenBot.",
    ),
    (
        "Webhook address of the routine",
        "Endereço do webhook da rotina",
    ),
    (
        "Only addresses that start with https://signal.openbot.run/v1/webhooks/ are accepted.",
        "Só são aceitos endereços que começam com https://signal.openbot.run/v1/webhooks/.",
    ),
    (
        "Secret saved · never shown",
        "Segredo salvo · nunca mostrado",
    ),
    ("Turn off note alerts", "Desligar os alertas de notas"),
    (
        "Signing secret of the OpenBot routine",
        "Segredo de assinatura da rotina do OpenBot",
    ),
    (
        "In OpenBot, open the routine, regenerate its signing secret, copy it and paste it here. Arauto never shows it again.",
        "No OpenBot, abra a rotina, gere de novo o segredo de assinatura, copie e cole aqui. O Arauto nunca mostra o segredo de novo.",
    ),
    ("Turn off note alerts?", "Desligar os alertas de notas?"),
    (
        "Arauto stops sending the note message to the OpenBot routine. The address and the key are deleted. Notes wait in the thread until OpenBot calls the hub.",
        "O Arauto para de enviar a mensagem de nota à rotina do OpenBot. O endereço e a chave são apagados. As notas esperam na conversa até o OpenBot chamar o hub.",
    ),
    ("Turn off", "Desligar"),
    (
        "Who receives the notes · {name}",
        "Quem recebe as notas · {name}",
    ),
    (
        "{lost}, the agent you chose before, is not in OpenBot's latest list. Notes now go to {sender}, the agent that sent the list. Choose another below if you prefer.",
        "{lost}, o agente que você escolheu antes, não está na última lista do OpenBot. As notas agora vão para {sender}, o agente que enviou a lista. Escolha outro abaixo, se preferir.",
    ),
    (
        "OpenBot sends its list after signing in.",
        "O OpenBot envia a lista dele depois do login.",
    ),
    (
        "Set up note alerts to be able to ask it for the list.",
        "Configure os alertas de notas para poder pedir a lista a ele.",
    ),
    ("List received {time}", "Lista recebida em {time}"),
    (
        "Ask OpenBot for the list again",
        "Pedir a lista de novo ao OpenBot",
    ),
    ("Search agents", "Buscar agentes"),
    (
        "Agent that receives the notes",
        "Agente que recebe as notas",
    ),
    ("No agent matches", "Nenhum agente corresponde"),
    ("Sent this list · default", "Enviou esta lista · padrão"),
    (
        "Disconnected — needs a new pairing",
        "Desconectado — pede um novo pareamento",
    ),
    ("failed in the engine", "falhou no motor"),
    (
        "In Numbers, use Restart; if it fails again, use Pair again.",
        "Em Números, use Reiniciar; se falhar de novo, use Parear de novo.",
    ),
    ("needs a new pairing", "pede um novo pareamento"),
    (
        "In Numbers, use Pair again, with the telephone of the number at hand.",
        "Em Números, use Parear de novo, com o telefone do número em mãos.",
    ),
    ("cannot reconnect", "não consegue reconectar"),
    (
        "The hub keeps trying by itself; if it does not come back, check the engine on the server.",
        "O hub segue tentando sozinho; se não voltar, confira o motor no servidor.",
    ),
    ("is stopped in the engine", "está parado no motor"),
    (
        "was paired with another telephone",
        "foi pareado com outro telefone",
    ),
    (
        "In Numbers, confirm the new telephone or undo the pairing.",
        "Em Números, confirme o novo telefone ou desfaça o pareamento.",
    ),
    ("is restricted by Meta", "está restrito pela Meta"),
    (
        "See the alerts of the account in Meta's Business settings.",
        "Veja os alertas da conta nas Business settings da Meta.",
    ),
    (
        "had its keys refused by Meta",
        "teve as chaves recusadas pela Meta",
    ),
    (
        "Replace them in its Actions, Replace keys.",
        "Substitua-as nas Ações dele, Substituir chaves.",
    ),
    (
        "has a payment problem at Meta",
        "tem um problema de pagamento na Meta",
    ),
    (
        "Check the payment method in mission 9 of the setup guide.",
        "Confira a forma de pagamento na missão 9 do guia de configuração.",
    ),
    (
        "is not registered on the Cloud API",
        "não está registrado na Cloud API",
    ),
    (
        "Register it again in its Actions, Register again.",
        "Registre-o de novo nas Ações dele, Registrar de novo.",
    ),
    ("{n} min", "{n} min"),
    ("{n} h", "{n} h"),
    ("{n} d", "{n} d"),
    ("Number down", "Número fora do ar"),
    (
        "{alias} (…{ending}) {situation} since {time}. It receives and sends no messages. {action}",
        "{alias} (…{ending}) {situation} desde {time}. Ele não recebe nem envia mensagens. {action}",
    ),
    ("Number back", "Número de volta"),
    (
        "{alias} (…{ending}) works again since {time}, after {duration} down.",
        "{alias} (…{ending}) voltou a funcionar em {time}, depois de {duration} fora do ar.",
    ),
    ("Engine not answering", "Motor sem resposta"),
    (
        "The WhatsApp Web engine has not answered since {time}. Its {n} numbers receive and send no messages. Check the engine on the server.",
        "O motor do WhatsApp Web não responde desde {time}. Os {n} números dele não recebem nem enviam mensagens. Confira o motor no servidor.",
    ),
    ("Engine back", "Motor de volta"),
    (
        "The WhatsApp Web engine answers again since {time}, after {duration} down.",
        "O motor do WhatsApp Web voltou a responder em {time}, depois de {duration} fora do ar.",
    ),
];
