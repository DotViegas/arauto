<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../marca/arauto-ia-escuro.svg">
    <img src="../marca/arauto-ia-claro.svg" alt="Arauto[IA]" width="440">
  </picture>
</p>

<p align="center">
  <a href="../../README.md">English</a> ·
  <b>Português</b> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.hi.md">हिन्दी</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.ja.md">日本語</a>
</p>

<p align="center">
  <b>Muitos agentes Hermes trabalhando como um time,<br>
  cada um alcançando só o que deve.</b><br>
  Um hub para conectar agentes, dizer quem fala com quem<br>
  e dar a cada um o seu acesso a números de WhatsApp.
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../marca/selos-pt-BR-escuro.svg">
    <img src="../marca/selos-pt-BR-claro.svg" alt="Gratuito. Licença Apache-2.0. Feito em Rust. Primeiro MVP em construção." width="507">
  </picture>
</p>

<p align="center">
  <a href="../01-visao.md">Visão</a> ·
  <a href="../02-como-funciona.md">Como funciona</a> ·
  <a href="../04-seguranca-conexao.md">Segurança da conexão</a> ·
  <a href="../15-mvp.md">O primeiro MVP</a> ·
  <a href="../glossario.md">Glossário</a>
</p>

<p align="center">
  <img src="../marca/capa.webp" alt="O mascote do Arauto, de costas, no alto de um morro, olhando o pôr do sol" width="100%">
</p>

> **Estado: primeiro MVP em construção.** O desenho está nestes documentos; o código está começando
> e ainda não há versão para uso ([docs/15-mvp.md](../15-mvp.md)). O projeto é gratuito e o código
> é aberto, sob a licença Apache-2.0 ([decisão 0015](../decisoes/0015-licenca.md)).

O Hermes Agent é um agente de IA da Nous Research. O Arauto é um projeto independente: não tem
vínculo com os autores do Hermes Agent nem com o WhatsApp.

Os documentos ligados a partir desta página estão escritos em inglês.

## Por que o Arauto

Um agente só para a empresa inteira sabe de tudo, e pode acabar dizendo qualquer coisa a qualquer
pessoa. Pedir a um modelo de linguagem que guarde segredo é um risco: cedo ou tarde ele leva o
contexto de um setor para a resposta de outro.

O Arauto parte do outro lado: **o que um agente não alcança, ele não vaza.**

- **Um Hermes por setor, cada um com o seu acesso.** O agente que cuida do faturamento não guarda
  o que guarda o agente que atende os contatos. Cada um é configurado para o seu trabalho.
- **Cada Hermes guarda só o que é do seu trabalho.** O contexto de cada um fica inteiro para a
  função dele, sem dividir espaço com os assuntos dos outros setores.
- **Eles conversam entre si, onde você permitiu.** Um Hermes manda um recado a outro pelo hub, só
  por uma ligação que você criou e só na direção que você marcou. Quem recebe julga o que fazer e
  compartilha somente o necessário.
- **Um canal, direitos diferentes.** Um Hermes atende em um número de WhatsApp; outro só lê as
  mesmas conversas, para auditar, e não pode responder.
- **Mais de uma sessão, dando um número a mais para dar ordens ao mesmo Hermes.** Atualmente, o
  canal de WhatsApp Web do próprio Hermes liga um só número. Com o Arauto você pode criar uma ou
  mais sessões adicionais para conversar no WhatsApp. Além do canal de comando dele, você liga ao
  Hermes um número de WhatsApp, só para ordens ou que também atende o público, e diz quais
  telefones podem dá-las. Cada pessoa da
  lista fala com ele na sua própria conversa, ao mesmo tempo, e ele segue com a mesma memória.
- **As pessoas ficam onde importa.** O objetivo é uma empresa cujo trabalho digital é feito por
  agentes, com diretrizes claras e uma pessoa decidindo o que é crítico.

O WhatsApp é o primeiro canal, não o centro. O centro são agentes que trabalham juntos sem que
nenhum deles guarde tudo.

### Para onde vai

Ainda não construído, e ainda não desenhado em detalhe. O que existe hoje está em
[o primeiro MVP](../15-mvp.md).

- **Um lugar para cada Hermes na empresa.** Um pedido que vem de baixo é julgado por quem está
  acima, pelo risco e pela autorização; uma instrução que vem de cima é reconhecida como tal. Hoje
  um recado não carrega autoridade: é informação.
- **Pedidos com resposta,** e uma pessoa que aprova no meio do caminho quando o agente não pode
  decidir sozinho.
- **Trabalho passado por um canal só.** Quem dirige fala com um Hermes, e esse repassa o trabalho
  aos outros.
- **Mais canais** além do WhatsApp.

## Em uma tela

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../marca/em-uma-tela-pt-BR-escuro.svg">
    <img src="../marca/em-uma-tela-pt-BR-claro.svg" width="687" alt="Em três passos. 1: no painel, você escolhe Conectar Hermes e copia uma mensagem curta e a envia no canal de comando do Hermes. 2: ele instala o conector e responde um código de conferência, que você digita no painel. 3: você marca os acessos e ele passa a ler e agir nos números que você liberou.">
  </picture>
</p>

- **Conectar é copiar e enviar.** Uma mensagem curta ao agente, e um código de verificação de
  volta. Um convite de uso único, válido por 15 minutos. (Testado em dois Hermes reais em
  14/11/2026, um em Linux e um em Windows; um bloco de comando continua como alternativa.)
- **Nenhum segredo duradouro passa pelo chat.** As credenciais são criadas pelas duas máquinas e
  trocam a cada conexão.
- **As conversas ficam arquivadas no seu hub.** O Hermes consulta quando pedem; não precisa responder
  a tudo.
- **Você decide, por número e por conversa,** o que cada Hermes pode: ler, enviar, modificar e ser
  acordado.
- **Cada um instala o seu.** Hub, motor e conversas ficam no seu servidor.

## Antes de usar, saiba

- O que chega por um número público do hub é **informação, nunca ordem**. As ordens vão pelo
  canal de comando do próprio Hermes ([visão](../01-visao.md), "Two WhatsApps, two roles").
  A única exceção é um número que você marca para receber ordens, sozinho ou junto com o
  atendimento ao público: os telefones da lista dão ordens a um Hermes. Só para ordens, ninguém
  mais ali dá ordem nem recebe resposta; com os dois usos, todos os outros são atendidos como
  público ([decisão 0058](../decisoes/0058-numeros-que-recebem-ordens.md), uma proposta: o número
  só de ordens foi experimentado em um Hermes real; os dois usos só foram testados contra um motor
  simulado).
- O hub recusa qualquer Hermes de escrever na conversa onde um Hermes recebe ordens no WhatsApp,
  depois que você registra essa conversa, no painel ou por comando. Ele só protege o que você
  registrou ([decisão 0051](../decisoes/0051-quem-da-ordens-a-um-hermes-no-whatsapp.md), uma proposta: construída e testada contra um motor
  simulado).
- O motor de WhatsApp é um **cliente não oficial**. O WhatsApp pode bloquear o número. Use números
  que você pode perder.
- A segurança tem limites conhecidos, escritos em [SECURITY.md](../../SECURITY.md) e em
  [docs/05-modelo-de-ameacas.md](../05-modelo-de-ameacas.md).
- O desenho ainda não foi provado. Parte do que está descrito depende de testes da
  [Fase 1](../12-roteiro.md).

## Sobre o motor

O Arauto não fala com o WhatsApp sozinho. Ele comanda um programa de terceiro, o motor. O
desenho foi conferido com o WAHA ([o que foi conferido](../../referencia/waha-fatos.md)).

O Arauto **não embute** o motor: ele continua sendo um programa de terceiros. O custo e a licença
do motor são com o autor dele. Confira antes de instalar.

Você traz o seu motor, ou usa uma receita que traz a imagem original do autor, com a versão
fixada, como um serviço próprio ao lado do hub ([decisão 0052](../decisoes/0052-a-instalacao-traz-o-motor.md), uma proposta; hoje existe
uma receita assim, para o [Easypanel](../../deploy/easypanel/README.md), ainda não experimentada no Easypanel).

## As peças

| Peça | O que é |
|---|---|
| **Hub** | O servidor: painel, porta dos conectores, arquivo das conversas. Comanda o motor. |
| **Conector** | Programa pequeno ao lado do Hermes. Para o Hermes, é um servidor de ferramentas local. |
| **Motor** | O programa que fala com o WhatsApp. É de terceiros: você traz o seu, ou a instalação o traz como um serviço próprio. |

## Documentos

| Para saber | Leia |
|---|---|
| Como instalar | [deploy/](../../deploy/README.md) |
| O que é e o que não é | [docs/01-visao.md](../01-visao.md) |
| O caminho de quem usa | [docs/02-como-funciona.md](../02-como-funciona.md) |
| As peças e as fronteiras | [docs/03-arquitetura.md](../03-arquitetura.md) |
| Como um Hermes entra, volta e sai | [docs/04-seguranca-conexao.md](../04-seguranca-conexao.md) |
| O que pode dar errado | [docs/05-modelo-de-ameacas.md](../05-modelo-de-ameacas.md) |
| As tabelas | [docs/06-modelo-de-dados.md](../06-modelo-de-dados.md) |
| As telas | [docs/07-telas.md](../07-telas.md) |
| O que cada Hermes pode | [docs/08-permissoes.md](../08-permissoes.md) |
| As ferramentas que o Hermes enxerga | [docs/09-contrato-mcp.md](../09-contrato-mcp.md) |
| Estados e prazos | [docs/10-maquinas-de-estado.md](../10-maquinas-de-estado.md) |
| O conector | [docs/11-conector.md](../11-conector.md) |
| A ordem de construção | [docs/12-roteiro.md](../12-roteiro.md) |
| Como um Hermes fala com outro | [docs/13-conversa-entre-hermes.md](../13-conversa-entre-hermes.md) |
| O que passa entre o conector e o hub | [docs/14-protocolo-do-canal.md](../14-protocolo-do-canal.md) |
| O primeiro MVP: o que entra e como rodar | [docs/15-mvp.md](../15-mvp.md) |
| O nome de cada coisa | [docs/glossario.md](../glossario.md) |
| Por que cada escolha | [docs/decisoes/](../decisoes/) |
| O que foi conferido no Hermes e no motor | [referencia/](../../referencia/) |

Comece pela visão e pelo "como funciona". O glossário explica os termos.

## Como ler os documentos

Cada documento diz o seu estado na primeira linha: **planejamento** ou **proposta**. Dentro dele:

- **fato** é o que foi conferido, com versão e data;
- **proposta** é desenho ainda não provado;
- **decisão pendente** é o que ainda precisa ser escolhido.

As decisões têm três estados: decidida, proposta e pendente.

## Licença, relato de falha e quem mantém

- **Licença:** Apache-2.0 ([LICENSE](../../LICENSE), [decisão 0015](../decisoes/0015-licenca.md)).
- **Relato de falha:** pelo relato privado do GitHub, quando o repositório for aberto
  ([SECURITY.md](../../SECURITY.md)).
- **Quem mantém e como contribuir:** a definir antes de o repositório ser aberto ao público.

## Apoie o projeto

<p align="center">
  <img src="../marca/cafe.webp" alt="O mascote do Arauto com uma xícara de café, acenando na porta de um café, ao lado de uma placa em que se lê buy me coffee" width="600">
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../marca/em-breve-pt-BR-escuro.svg">
    <img src="../marca/em-breve-pt-BR-claro.svg" alt="em breve" width="118">
  </picture>
</p>

<p align="center">
  Uma página no Buy Me a Coffee está a caminho.<br>
  O Arauto é gratuito: o café vai ser um jeito de agradecer, não um preço.
</p>

<p align="center">
  <img src="../marca/mascote-pixel-acenando.svg" alt="O mascote do Arauto, em pixel, acenando" width="108">
</p>

<p align="center"><sub>O arauto é quem leva e anuncia as mensagens.</sub></p>
