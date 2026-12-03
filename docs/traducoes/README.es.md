<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../marca/arauto-ia-escuro.svg">
    <img src="../marca/arauto-ia-claro.svg" alt="Arauto[IA]" width="440">
  </picture>
</p>

<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.pt-BR.md">Português</a> ·
  <b>Español</b> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.hi.md">हिन्दी</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.ja.md">日本語</a>
</p>

<p align="center">
  <b>Muchos agentes Hermes trabajando como un equipo,<br>
  cada uno llegando solo a lo que le corresponde.</b><br>
  Un hub para conectar agentes, decir quién puede hablar con quién<br>
  y dar a cada uno su acceso a números de WhatsApp.
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../marca/selos-es-escuro.svg">
    <img src="../marca/selos-es-claro.svg" alt="Gratuito. Licencia Apache-2.0. Hecho en Rust. Primer MVP en construcción." width="514">
  </picture>
</p>

<p align="center">
  <a href="../01-visao.md">Visión</a> ·
  <a href="../02-como-funciona.md">Cómo funciona</a> ·
  <a href="../04-seguranca-conexao.md">Seguridad de la conexión</a> ·
  <a href="../15-mvp.md">El primer MVP</a> ·
  <a href="../glossario.md">Glosario</a>
</p>

<p align="center">
  <img src="../marca/capa.webp" alt="La mascota de Arauto, de espaldas, en lo alto de una colina, mirando la puesta de sol" width="100%">
</p>

> **Estado: primer MVP en construcción.** El diseño está en estos documentos; el código está
> empezando y todavía no hay una versión para usar ([docs/15-mvp.md](../15-mvp.md)). El proyecto es
> gratuito y el código es abierto, bajo la licencia Apache-2.0
> ([decisión 0015](../decisoes/0015-licenca.md)).

Hermes Agent es un agente de IA de Nous Research. Arauto es un proyecto independiente: no tiene
vínculo con los autores de Hermes Agent ni con WhatsApp.

Los documentos enlazados desde esta página están escritos en inglés.

## Por qué Arauto

Un solo agente para toda la empresa lo sabe todo, y puede terminar diciendo cualquier cosa a
cualquiera. Pedirle a un modelo de lenguaje que guarde un secreto es un riesgo: tarde o temprano
lleva el contexto de un equipo a la respuesta de otro.

Arauto parte del otro extremo: **lo que un agente no alcanza, no lo puede filtrar.**

- **Un Hermes por equipo, cada uno con su propio acceso.** El agente que se ocupa de la facturación
  no tiene lo que tiene el agente que atiende a los contactos. Cada uno está configurado para su
  propio trabajo.
- **Cada Hermes guarda solo lo que es de su trabajo.** El contexto de cada uno queda entero para su
  función, sin compartir espacio con los asuntos de los otros equipos.
- **Se comunican entre sí, donde tú lo permitiste.** Un Hermes envía un mensaje a otro por el hub,
  solo por un vínculo que tú creaste y solo en la dirección que marcaste. El que lo recibe decide
  qué hacer y comparte únicamente lo necesario.
- **Un canal, derechos distintos.** Un Hermes responde en un número de WhatsApp; otro solo lee las
  mismas conversaciones, para auditarlas, y no puede responder.
- **Más de una sesión de Hermes, dando un número más para dar órdenes al mismo Hermes.**
  Actualmente, el canal de WhatsApp Web del propio Hermes vincula un solo número. Con Arauto
  puedes crear una o más sesiones adicionales de ese Hermes para conversar por WhatsApp. Además de
  su canal de mando, vinculas al Hermes un número de WhatsApp, solo para órdenes o que también
  atiende al público, y dices qué teléfonos pueden darlas. Cada persona de la lista habla con él en su propia conversación, al
  mismo tiempo, y él sigue con la misma memoria.
- **Las personas se quedan donde importa.** El objetivo es una empresa cuyo trabajo digital lo hacen
  agentes, con pautas claras y una persona que decide qué es crítico.

WhatsApp es el primer canal, no el centro. El centro son agentes que trabajan juntos sin que ninguno
guarde todo.

### Hacia dónde va

Todavía no está construido ni diseñado en detalle. Lo que existe hoy está en
[el primer MVP](../15-mvp.md).

- **Un lugar para cada Hermes en la empresa.** Un pedido que viene de abajo lo juzga el de arriba,
  por el riesgo y por la autorización; una instrucción que viene de arriba se reconoce como tal.
  Hoy un mensaje no lleva autoridad: es información.
- **Pedidos con respuesta,** y una persona que aprueba en medio cuando el agente no puede decidir solo.
- **Trabajo pasado por un solo canal.** Quien dirige habla con un Hermes, y ese reparte el trabajo a
  los demás.
- **Más canales** además de WhatsApp.

## En una pantalla

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../marca/em-uma-tela-es-escuro.svg">
    <img src="../marca/em-uma-tela-es-claro.svg" width="674" alt="En tres pasos. 1: en el panel, eliges Conectar Hermes copias un mensaje corto y lo envías en el canal de mando de Hermes. 2: Hermes instala el conector y responde con un código de verificación, que escribes en el panel. 3: marcas los accesos y Hermes empieza a leer y actuar en los números que autorizaste.">
  </picture>
</p>

- **Conectar es copiar y enviar.** Un mensaje corto al agente, y un código de verificación de vuelta.
  Una invitación de un solo uso, válida durante 15 minutos. (Probado en dos Hermes reales el
  14/11/2026, uno en Linux y otro en Windows; un bloque de comando queda como alternativa.)
- **Ningún secreto duradero pasa por el chat.** Las credenciales las crean las dos máquinas y
  cambian en cada conexión.
- **Las conversaciones quedan archivadas en tu hub.** Hermes las consulta cuando se lo piden; no
  tiene que responder a todo.
- **Tú decides, por número y por conversación,** lo que puede hacer cada Hermes: leer, enviar,
  modificar y ser despertado.
- **Cada quien instala el suyo.** El hub, el motor y las conversaciones se quedan en tu servidor.

## Antes de usarlo

- Lo que llega por un número público del hub es **información, nunca una orden**. Las órdenes van
  por el canal de mando del propio Hermes ([visión](../01-visao.md), "Two WhatsApps, two roles").
  La única excepción es un número que marcas para recibir órdenes, solo o junto con la atención al
  público: los teléfonos de la lista dan órdenes a un Hermes. Si es solo para órdenes, nadie más
  allí da órdenes ni recibe respuesta; con los dos usos, todos los demás son atendidos como
  público ([decisión 0058](../decisoes/0058-numeros-que-recebem-ordens.md), una propuesta: un
  número solo de órdenes se probó en un Hermes real; los dos usos solo se probaron contra un motor
  simulado).
- El hub rechaza que cualquier Hermes escriba en el chat donde un Hermes recibe sus órdenes por
  WhatsApp, una vez que registras ese chat, en el panel o por comando. Solo protege lo que
  registraste ([decisión 0051](../decisoes/0051-quem-da-ordens-a-um-hermes-no-whatsapp.md), una propuesta: construida y probada contra un motor
  simulado).
- El motor de WhatsApp es un **cliente no oficial**. WhatsApp puede bloquear el número. Usa
  números que puedas perder.
- La seguridad tiene límites conocidos, escritos en [SECURITY.md](../../SECURITY.md) y en
  [docs/05-modelo-de-ameacas.md](../05-modelo-de-ameacas.md).
- El diseño todavía no ha sido probado. Parte de lo descrito depende de las pruebas de la
  [Fase 1](../12-roteiro.md).

## Sobre el motor

Arauto no habla con WhatsApp por sí solo. Controla un programa de terceros, el motor. El diseño se
comprobó con WAHA ([lo que se comprobó](../../referencia/waha-fatos.md)).

Arauto **no incorpora** el motor: sigue siendo un programa de terceros. El costo y la licencia del
motor son asunto entre tú y su autor. Revísalos antes de instalar.

Traes tu propio motor, o usas una receta que trae la imagen original del autor, con la versión
fijada, como un servicio propio junto al hub ([decisión 0052](../decisoes/0052-a-instalacao-traz-o-motor.md), una propuesta; hoy hay una
receta así, para [Easypanel](../../deploy/easypanel/README.md), aún no probada en Easypanel).

## Las piezas

| Pieza | Qué es |
|---|---|
| **Hub** | El servidor: el panel, la puerta de los conectores y el archivo de las conversaciones. Controla el motor. |
| **Conector** | Un programa pequeño junto a Hermes. Para Hermes, es un servidor de herramientas local. |
| **Motor** | El programa que habla con WhatsApp. Es de un tercero: lo traes tú, o la instalación lo trae como un servicio propio. |

## Documentos

| Para saber | Lee |
|---|---|
| Cómo instalarlo | [deploy/](../../deploy/README.md) |
| Qué es y qué no es | [docs/01-visao.md](../01-visao.md) |
| El camino de quien lo usa | [docs/02-como-funciona.md](../02-como-funciona.md) |
| Las piezas y las fronteras | [docs/03-arquitetura.md](../03-arquitetura.md) |
| Cómo un Hermes entra, vuelve y sale | [docs/04-seguranca-conexao.md](../04-seguranca-conexao.md) |
| Lo que puede salir mal | [docs/05-modelo-de-ameacas.md](../05-modelo-de-ameacas.md) |
| Las tablas | [docs/06-modelo-de-dados.md](../06-modelo-de-dados.md) |
| Las pantallas | [docs/07-telas.md](../07-telas.md) |
| Lo que puede hacer cada Hermes | [docs/08-permissoes.md](../08-permissoes.md) |
| Las herramientas que ve Hermes | [docs/09-contrato-mcp.md](../09-contrato-mcp.md) |
| Estados y plazos | [docs/10-maquinas-de-estado.md](../10-maquinas-de-estado.md) |
| El conector | [docs/11-conector.md](../11-conector.md) |
| El orden de construcción | [docs/12-roteiro.md](../12-roteiro.md) |
| Cómo un Hermes habla con otro | [docs/13-conversa-entre-hermes.md](../13-conversa-entre-hermes.md) |
| Lo que pasa entre el conector y el hub | [docs/14-protocolo-do-canal.md](../14-protocolo-do-canal.md) |
| El primer MVP: qué incluye y cómo ejecutarlo | [docs/15-mvp.md](../15-mvp.md) |
| El nombre de cada cosa | [docs/glossario.md](../glossario.md) |
| El porqué de cada elección | [docs/decisoes/](../decisoes/) |
| Lo que se comprobó en Hermes y en el motor | [referencia/](../../referencia/) |

Empieza por la visión y por "cómo funciona". El glosario explica los términos.

## Cómo leer los documentos

Cada documento indica su estado en la primera línea: **planificación** (*planejamento*) o
**propuesta** (*proposta*). Dentro de él:

- un **hecho** (*fato*) es lo que se comprobó, con versión y fecha;
- una **propuesta** (*proposta*) es diseño todavía no probado;
- una **decisión pendiente** (*decisão pendente*) es lo que aún hay que elegir.

Las decisiones tienen tres estados: decidida, propuesta y pendiente.

## Licencia, aviso de fallos y quién lo mantiene

- **Licencia:** Apache-2.0 ([LICENSE](../../LICENSE), [decisión 0015](../decisoes/0015-licenca.md)).
- **Aviso de fallos:** por el aviso privado de GitHub, cuando se abra el repositorio
  ([SECURITY.md](../../SECURITY.md)).
- **Quién lo mantiene y cómo contribuir:** por definir antes de abrir el repositorio al público.

## Apoya el proyecto

<p align="center">
  <img src="../marca/cafe.webp" alt="La mascota de Arauto con una taza de café, saludando en la puerta de una cafetería, junto a una pizarra en la que se lee buy me coffee" width="600">
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../marca/em-breve-es-escuro.svg">
    <img src="../marca/em-breve-es-claro.svg" alt="próximamente" width="168">
  </picture>
</p>

<p align="center">
  Una página en Buy Me a Coffee está en camino.<br>
  Arauto es gratuito: el café será una forma de dar las gracias, no un precio.
</p>

<p align="center">
  <img src="../marca/mascote-pixel-acenando.svg" alt="La mascota de Arauto, en píxeles, saludando" width="108">
</p>

<p align="center"><sub>"Arauto" significa heraldo en portugués: el que lleva y anuncia los mensajes.</sub></p>
