<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../marca/arauto-ia-escuro.svg">
    <img src="../marca/arauto-ia-claro.svg" alt="Arauto[IA]" width="440">
  </picture>
</p>

<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.pt-BR.md">Português</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.fr.md">Français</a> ·
  <b>Deutsch</b> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.hi.md">हिन्दी</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.ja.md">日本語</a>
</p>

<p align="center">
  <b>Viele Hermes-Agenten, die als ein Team arbeiten,<br>
  jeder mit dem Zugriff, der ihm zusteht.</b><br>
  Ein Hub, um Agenten zu verbinden und festzulegen, wer mit wem sprechen darf<br>
  und jedem seinen Zugang zu WhatsApp-Nummern zu geben.
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../marca/selos-de-escuro.svg">
    <img src="../marca/selos-de-claro.svg" alt="Kostenlos. Apache-2.0-Lizenz. In Rust geschrieben. Erstes MVP im Aufbau." width="482">
  </picture>
</p>

<p align="center">
  <a href="../01-visao.md">Vision</a> ·
  <a href="../02-como-funciona.md">So funktioniert es</a> ·
  <a href="../04-seguranca-conexao.md">Sicherheit der Verbindung</a> ·
  <a href="../15-mvp.md">Das erste MVP</a> ·
  <a href="../glossario.md">Glossar</a>
</p>

<p align="center">
  <img src="../marca/capa.webp" alt="Das Maskottchen von Arauto, von hinten, auf einem Hügel, beim Blick in den Sonnenuntergang" width="100%">
</p>

> **Stand: erstes MVP im Aufbau.** Der Entwurf steht in diesen Dokumenten; der Code steht am
> Anfang, und es gibt noch keine nutzbare Version ([docs/15-mvp.md](../15-mvp.md)). Das Projekt ist
> kostenlos, und der Code ist unter der Apache-2.0-Lizenz offen
> ([Entscheidung 0015](../decisoes/0015-licenca.md)).

Hermes Agent ist ein KI-Agent von Nous Research. Arauto ist ein unabhängiges Projekt: Es steht in
keiner Verbindung zu den Autoren von Hermes Agent oder zu WhatsApp.

Die von dieser Seite aus verlinkten Dokumente sind auf Englisch verfasst.

## Warum Arauto

Ein einzelner Agent für ein ganzes Unternehmen weiß alles und kann am Ende jedem alles sagen. Einem
Sprachmodell ein Geheimnis bewahren zu lassen, ist ein Risiko: Früher oder später trägt es den
Kontext des einen Teams in die Antwort für ein anderes.

Arauto geht vom anderen Ende aus: **Was ein Agent nicht erreicht, kann er nicht preisgeben.**

- **Ein Hermes pro Team, jeder mit eigenem Zugriff.** Der Agent, der die Abrechnung betreut, hat
  nicht, was der Agent hat, der den Kontakten antwortet. Jeder ist für seine Aufgabe eingerichtet.
- **Jeder Hermes behält nur, was zu seiner Arbeit gehört.** Der Kontext jedes Einzelnen bleibt ganz
  für seine Aufgabe frei, ohne sich den Platz mit den Themen der anderen Teams zu teilen.
- **Sie sprechen miteinander, wo du es erlaubt hast.** Ein Hermes schickt über den Hub eine
  Nachricht an einen anderen, nur über eine Verknüpfung, die du angelegt hast, und nur in der
  Richtung, die du festgelegt hast. Der Empfänger entscheidet, was zu tun ist, und teilt nur, was
  nötig ist.
- **Ein Kanal, unterschiedliche Rechte.** Ein Hermes antwortet auf einer WhatsApp-Nummer; ein
  anderer liest nur dieselben Unterhaltungen, zur Prüfung, und kann nicht antworten.
- **Mehr als eine Hermes-Sitzung, indem du demselben Hermes eine weitere Nummer für Befehle
  gibst.** Derzeit verknüpft der WhatsApp-Web-Kanal von Hermes selbst nur eine Nummer. Mit Arauto
  kannst du eine oder mehrere zusätzliche Sitzungen dieses Hermes anlegen, um über WhatsApp zu
  schreiben. Zusätzlich zu seinem Befehlskanal verknüpfst du mit dem Hermes eine WhatsApp-Nummer,
  nur für Befehle oder auch zur Betreuung der Öffentlichkeit, und legst fest, welche Telefone
  Befehle geben dürfen. Jede Person auf der Liste
  spricht mit ihm in ihrer eigenen Unterhaltung, gleichzeitig, und er behält dasselbe Gedächtnis.
- **Menschen bleiben dort, wo es wichtig ist.** Ziel ist ein Unternehmen, dessen digitale Arbeit von
  Agenten erledigt wird, mit klaren Richtlinien und einer Person, die entscheidet, was kritisch ist.

WhatsApp ist der erste Kanal, nicht der Kern. Der Kern sind Agenten, die zusammenarbeiten, ohne dass
einer von ihnen alles in der Hand hat.

### Wohin es geht

Noch nicht gebaut und noch nicht im Detail entworfen. Was es heute gibt, steht im
[ersten MVP](../15-mvp.md).

- **Ein Platz für jeden Hermes im Unternehmen.** Eine Anfrage von unten wird vom Hermes darüber beurteilt,
  nach Risiko und nach Berechtigung; eine Anweisung von oben wird als solche erkannt. Heute trägt eine
  Nachricht keine Befugnis: Sie ist eine Information.
- **Anfragen mit Antwort,** und eine Person, die dazwischen freigibt, wenn der Agent nicht allein
  entscheiden darf.
- **Arbeit über einen einzigen Kanal weitergeben.** Wer führt, spricht mit einem Hermes, und der gibt
  die Arbeit an die anderen weiter.
- **Weitere Kanäle** neben WhatsApp.

## Auf einen Blick

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../marca/em-uma-tela-de-escuro.svg">
    <img src="../marca/em-uma-tela-de-claro.svg" width="710" alt="In drei Schritten. 1: Im Panel wählst du „Hermes verbinden“ kopierst eine kurze Nachricht und sendest sie im Befehlskanal von Hermes. 2: Hermes installiert den Connector und antwortet mit einem Prüfcode, den du im Panel eingibst. 3: Du legst die Zugriffe fest, und Hermes beginnt, auf den freigegebenen Nummern zu lesen und zu handeln.">
  </picture>
</p>

- **Verbinden heißt kopieren und senden.** Eine kurze Nachricht an den Agenten, und ein Prüfcode
  kommt zurück. Eine Einladung zur einmaligen Verwendung, 15 Minuten gültig. (Auf zwei echten Hermes
  am 14/11/2026 erprobt, einem unter Linux und einem unter Windows; ein Befehlsblock bleibt als
  Ausweichweg.)
- **Kein dauerhaftes Geheimnis läuft über den Chat.** Die Zugangsdaten werden von den beiden
  Maschinen erzeugt und wechseln bei jeder Verbindung.
- **Die Unterhaltungen werden in deinem Hub archiviert.** Hermes schlägt nach, wenn er gefragt
  wird; er muss nicht auf alles antworten.
- **Du entscheidest, pro Nummer und pro Unterhaltung,** was jeder Hermes darf: lesen, senden,
  ändern und geweckt werden.
- **Jeder installiert sein eigenes.** Hub, Engine und Unterhaltungen bleiben auf deinem Server.

## Bevor du es benutzt

- Was über eine öffentliche Nummer des Hubs ankommt, ist **Information, niemals ein Befehl**.
  Befehle laufen über den Befehlskanal von Hermes selbst ([Vision](../01-visao.md), „Two WhatsApps, two roles“).
  Die einzige Ausnahme ist eine Nummer, die du für Befehle einstellst, allein oder zusätzlich zur
  Betreuung der Öffentlichkeit: Die Telefone auf ihrer Liste geben einem Hermes Befehle. Ist sie nur
  für Befehle eingestellt, gibt dort niemand sonst Befehle oder bekommt eine Antwort; bei beiden
  Nutzungen werden alle anderen als Öffentlichkeit betreut
  ([Entscheidung 0058](../decisoes/0058-numeros-que-recebem-ordens.md), ein Vorschlag: Eine Nummer
  nur für Befehle wurde an einem echten Hermes ausprobiert; beide Nutzungen wurden nur gegen eine
  nachgebildete Engine getestet).
- Der Hub verweigert jedem Hermes das Schreiben in dem Chat, in dem ein Hermes seine Befehle über
  WhatsApp erhält, sobald du diesen Chat eingetragen hast, im Panel oder per Befehl. Geschützt ist
  nur, was du eingetragen hast ([Entscheidung 0051](../decisoes/0051-quem-da-ordens-a-um-hermes-no-whatsapp.md), ein Vorschlag: gebaut und gegen eine
  nachgebildete Engine getestet).
- Die WhatsApp-Engine ist ein **inoffizieller Client**. WhatsApp kann die Nummer sperren. Nimm
  Nummern, deren Verlust du verschmerzen kannst.
- Die Sicherheit hat bekannte Grenzen, beschrieben in [SECURITY.md](../../SECURITY.md) und in
  [docs/05-modelo-de-ameacas.md](../05-modelo-de-ameacas.md).
- Der Entwurf ist noch nicht erprobt. Ein Teil des Beschriebenen hängt von den Tests der
  [Phase 1](../12-roteiro.md) ab.

## Über die Engine

Arauto spricht nicht selbst mit WhatsApp. Es steuert ein Programm eines Dritten, die Engine. Der
Entwurf wurde mit WAHA geprüft ([was geprüft wurde](../../referencia/waha-fatos.md)).

Arauto **baut die Engine nicht ein**: Sie bleibt das Programm eines Dritten. Kosten und Lizenz der
Engine sind Sache zwischen dir und ihrem Autor. Prüfe das vor der Installation.

Du bringst deine eigene Engine mit, oder du nutzt ein Rezept, das das Original-Image des Autors,
auf eine feste Version gesetzt, als eigenen Dienst neben dem Hub mitbringt
([Entscheidung 0052](../decisoes/0052-a-instalacao-traz-o-motor.md), ein Vorschlag; bisher gibt es ein solches Rezept, für
[Easypanel](../../deploy/easypanel/README.md), auf Easypanel noch nicht ausprobiert).

## Die Teile

| Teil | Was es ist |
|---|---|
| **Hub** | Der Server: das Panel, die Tür für die Connectoren und das Archiv der Unterhaltungen. Er steuert die Engine. |
| **Connector** | Ein kleines Programm neben Hermes. Für Hermes ist es ein lokaler Tool-Server. |
| **Engine** | Das Programm, das mit WhatsApp spricht. Es stammt von einem Dritten: Du bringst es mit, oder die Installation bringt es als eigenen Dienst mit. |

## Dokumente

| Um zu erfahren | Lies |
|---|---|
| Wie man es installiert | [deploy/](../../deploy/README.md) |
| Was es ist und was nicht | [docs/01-visao.md](../01-visao.md) |
| Den Weg der Nutzer | [docs/02-como-funciona.md](../02-como-funciona.md) |
| Die Teile und die Grenzen | [docs/03-arquitetura.md](../03-arquitetura.md) |
| Wie ein Hermes beitritt, zurückkommt und geht | [docs/04-seguranca-conexao.md](../04-seguranca-conexao.md) |
| Was schiefgehen kann | [docs/05-modelo-de-ameacas.md](../05-modelo-de-ameacas.md) |
| Die Tabellen | [docs/06-modelo-de-dados.md](../06-modelo-de-dados.md) |
| Die Bildschirme | [docs/07-telas.md](../07-telas.md) |
| Was jeder Hermes darf | [docs/08-permissoes.md](../08-permissoes.md) |
| Die Tools, die Hermes sieht | [docs/09-contrato-mcp.md](../09-contrato-mcp.md) |
| Zustände und Fristen | [docs/10-maquinas-de-estado.md](../10-maquinas-de-estado.md) |
| Den Connector | [docs/11-conector.md](../11-conector.md) |
| Die Reihenfolge des Aufbaus | [docs/12-roteiro.md](../12-roteiro.md) |
| Wie ein Hermes mit einem anderen spricht | [docs/13-conversa-entre-hermes.md](../13-conversa-entre-hermes.md) |
| Was zwischen Connector und Hub läuft | [docs/14-protocolo-do-canal.md](../14-protocolo-do-canal.md) |
| Das erste MVP: was dazugehört und wie man es startet | [docs/15-mvp.md](../15-mvp.md) |
| Den Namen jeder Sache | [docs/glossario.md](../glossario.md) |
| Den Grund für jede Entscheidung | [docs/decisoes/](../decisoes/) |
| Was an Hermes und an der Engine geprüft wurde | [referencia/](../../referencia/) |

Beginne mit der Vision und mit „So funktioniert es“. Das Glossar erklärt die Begriffe.

## Wie man die Dokumente liest

Jedes Dokument nennt seinen Stand in der ersten Zeile: **Planung** (*planejamento*) oder
**Vorschlag** (*proposta*). Darin gilt:

- eine **Tatsache** (*fato*) ist, was geprüft wurde, mit Version und Datum;
- ein **Vorschlag** (*proposta*) ist ein noch nicht erprobter Entwurf;
- eine **offene Entscheidung** (*decisão pendente*) ist, was noch gewählt werden muss.

Entscheidungen haben drei Zustände: entschieden, vorgeschlagen und offen.

## Lizenz, Meldung von Schwachstellen und Betreuung

- **Lizenz:** Apache-2.0 ([LICENSE](../../LICENSE),
  [Entscheidung 0015](../decisoes/0015-licenca.md)).
- **Meldung von Schwachstellen:** über die private Meldung von GitHub, sobald das Repository
  geöffnet ist ([SECURITY.md](../../SECURITY.md)).
- **Wer das Projekt betreut und wie man beiträgt:** wird festgelegt, bevor das Repository
  öffentlich wird.

## Das Projekt unterstützen

<p align="center">
  <img src="../marca/cafe.webp" alt="Das Maskottchen von Arauto mit einer Tasse Kaffee, winkend vor der Tür eines Cafés, neben einer Tafel mit der Aufschrift buy me coffee" width="600">
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../marca/em-breve-de-escuro.svg">
    <img src="../marca/em-breve-de-claro.svg" alt="demnächst" width="137">
  </picture>
</p>

<p align="center">
  Eine Seite bei Buy Me a Coffee ist in Vorbereitung.<br>
  Arauto ist kostenlos: Der Kaffee wird ein Dankeschön sein, kein Preis.
</p>

<p align="center">
  <img src="../marca/mascote-pixel-acenando.svg" alt="Das Pixel-Maskottchen von Arauto winkt" width="108">
</p>

<p align="center"><sub>„Arauto“ ist Portugiesisch für Herold: der, der die Nachrichten überbringt und verkündet.</sub></p>
