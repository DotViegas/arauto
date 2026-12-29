# 07 — Screens of the panel

**Status: proposal.** What each screen shows, what is done on it and how it looks empty or with an
error.

**Org chart, 14/11/2026** ([decision 0043](decisoes/0043-organograma-e-niveis.md), proposal): the hub has a fourth tab, T9, built and tried only in a desktop Chrome without a window (15/11/2026).

**Numbers in the panel, 15/11/2026** ([decision 0044](decisoes/0044-numeros-no-painel-sobre-o-motor.md), proposal): T4 has two buttons, "Connect WhatsApp (WAHA)" and "Connect WhatsApp (native · in test)" (the second only opens a window with a fixed text and does nothing), the actions on each line, and each action opens a window over the list. T5 is built as described below. It was written and covered by automatic tests against a fake engine only: **it was not tried in a real browser, nor from the panel against a real WAHA.** Where this note and the rest of the page differ about T4 and T5, this note wins. Disconnect and Remove ask for the alias typed and **not** the passkey again, because no step that asks for it exists (see the note on the session below and decision 0040, pending decision 2).

**In the hub, on 13/11/2026** ([decision 0040](decisoes/0040-painel-dentro-do-hub.md), proposal):
there are T1, T4 and T6, read-only, the alert banner, and T2 with T3, in a single guide, in a window
over the list: name, block, code and done. In T1 each line has the buttons to connect, continue or
reconnect, and the one to revoke, which asks first; delete is still only in the
command (15/11/2026, [decision 0045](decisoes/0045-a-marca-da-ligacao-basta-para-acordar.md) added the switch "woken by WhatsApp" to the access editor; 16/11/2026, [decision 0049](decisoes/0049-acordar-pelo-whatsapp-so-pelo-verbo.md) removed it). In T6 each cell opens the access editor, in a window; choosing the chats of the scope
"only chosen chats" is still only in the command. The other screens are still
design. T0 exists in part (see below): one gets in with a passkey, whose first registration is
opened by an installation code. **Times.** Every absolute time the panel shows is written by the hub as a `<time datetime="...Z">` element, in UTC and labelled (`2026-11-14 12:34 UTC`). With the script of the panel, the text is rewritten to the zone of the browser with its numeric offset for that instant (`2026-11-14 08:34 (UTC−04:00)`), and the UTC text stays as the title of the element; without the script (or without `Intl`) the labelled UTC stays. Lists show relative times ("3 h ago"). What a Hermes reads stays UTC (the connection message and the page of the invite), and the admin command and the output of the hub stay UTC, labelled. The window of an invite gives its deadline in both forms: the `<time>` element, and a plain line saying that the Hermes reads the deadline in UTC. The script writes text only (`textContent` and `title`). Built; **not tried in a real browser yet** (19/11/2026).

The panel session lasts 12 hours, or 30 minutes without use, and
it is the session that authorizes the actions: asking for the passkey again on every action is
not built.

## Summary

```
Menu:  AI agents (called Hermes before 10/12/2026) · WhatsApps · Accesses · Org chart · Audit · Settings

T0 First access         create the first admin and point to the engine
T1 Hermes               the list, with the state of each one
T2 Connect Hermes       the connection sentence and the wait
T3 Confirm connection   type the verification code
T4 WhatsApps            the list of numbers
T5 Pair WhatsApp        pairing code or QR
T6 Accesses             the Hermes x number matrix
T7 Audit                what happened, with no message content
T8 Admins               who has a login in the panel (in Settings)
T9 Org chart            levels, places and links of the Hermes, on a map
T10 Official WhatsApp   the guided setup of the official engine (Meta), in a window
T11 AI agents           connect an agent of another platform, its sign-in and its windows
```

## Rules that apply to all screens

| Rule | Reason |
|---|---|
| **The panel is the source of truth, not what the LLM says.** Each step lights up by a fact the hub observed. | A Hermes may say "done" without having done it. |
| **Every text coming from a device or from WhatsApp is treated as hostile**: validated on the way in, escaped on the way out. | Machine name, contact name and group subject are written by third parties. |
| **The panel states the limit of the protection.** Each Hermes shows "Basic protection: the LLM reaches the credential file" or "Shielded protection". | In quick mode the LLM reaches the credential file. |
| **Every action that changes something asks for the passkey on the spot.** With the panel session, alone, one only sees. | A session stolen from the browser cannot be enough to act. |
| **Invite, QR and pairing code appear once** and never go into a log. | They are short-lived secrets. |
| **The panel lists what goes through the hub.** Other linked devices on the same number only appear on the phone. | The hub does not see what does not go through it. |

Planned, with the means still to be defined ([decisoes/0025](decisoes/0025-aviso-por-fora-do-painel.md)):
every approval and every grant notifying the admin outside the panel.

Above the menu there is an alert banner, visible on any screen: another device tried to use an
invite, identity copied before the approval, Hermes in quarantine, connection taken by another,
closing requested by the device, reuse after the closing, three swaps without confirmation in 24
hours, new network or country, request waiting for the code, engine unavailable, engine
configuration corrected by the hub, number disconnected, hub restored from a backup.

Since 17/12/2026 ([decision 0069](decisoes/0069-aviso-de-numero-fora-do-ar.md), proposal; built and
tested against a fake engine, not tried on a real number), the band also says when a number stays
down for 10 minutes ("Number down": the alias, the last four digits, what is wrong now, since when,
"It receives and sends no messages." and what to do), when it works again ("Number back"), when the
WhatsApp Web engine does not answer for 10 minutes ("Engine not answering", with the count of its
numbers) and when it answers again ("Engine back"). One alert per incident; the alert of the
incident leaves the band two minutes after it works again. In the list of numbers, a number
disconnected without the admin asking shows "Disconnected — needs a new pairing", and a failed
number offers "Pair again" beside "Restart".

The panel session lasts 12 hours, or 30 minutes without use. The waiting screen updates by itself,
by periodic query to the hub.

The lists (Hermes, WhatsApps, Accesses) and the alerts above the menu refresh by themselves every 5
seconds, by asking the same page again and swapping only their content; there is no permanent
connection. That request does not count as use of the panel session, so a tab nobody touches still
ends at the idle time and then shows the entry page. It needs the script of the panel: without it
the page is as before. **Not tried in a real browser yet** (14/11/2026). A list is not swapped
while one of its controls has the focus; a browser that does not give the focus to a button on a
click could lose a click that lands in the instant of a swap.

## T0. First access

- **Shows:** three steps. (1) The installation code, which the hub writes in the output of its
  start until the first passkey. (2) The registration of the passkey of the first admin, at the
  address of the panel. (3) A window that checks the installation: the addresses of the panel and
  of the connectors, the address the hub sees, the password of the database, the connector, the
  data folder and whether an engine is set. The engine setup (address, API key, a "Test" button)
  is still a proposal (see below).
- **Rule:** without the installation code nobody creates the first admin. It works once. The one
  the hub writes in its log at the start has no deadline and is written again every 10 minutes
  while it is unspent; each start writes a new one, and the latest is the one that works. Typing
  it does not spend it: creating the passkey does. Once the first passkey is kept, the start no
  longer writes a code; a new one only comes out by a command on the server, valid for 10
  minutes, for when the only admin loses the passkey
  ([decision 0040](decisoes/0040-painel-dentro-do-hub.md)).
- **Errors:** wrong installation code (one sentence for every refusal, which does not say whether
  the code was wrong, spent, replaced or past its time); engine does not answer, key refused or
  version not tested. The engine setup may be left for later.
- **In the hub, on 13/11/2026** ([decision 0040](decisoes/0040-painel-dentro-do-hub.md)).
  *Built and tested by the automatic tests (13/11/2026):* the lifecycle of the installation code
  described in the rule above; the block the hub writes in its own output, with the code, at the
  start and every 10 minutes until the first passkey (its heading carries the date, `YYYY-MM-DD
  HH:MM:SS UTC`, and no line of fixed text is over 80 columns); the entry by state (step 1 with
  no passkey form before the first access; the page of who is back after it, with "Lost your
  passkey?" under the passkey, open when a code was refused); step 2 (the registration, which
  shows the address of `ARAUTO_PANEL_URL`); step 3 as a check window (`/installation`, also by
  `arauto-hub admin check`, which prints the same rows from the same function) with the addresses
  of the panel and of the connectors, the address the hub sees, the password of the database, the
  connector, the data folder and the engine; the same refusal page for every refused code; the
  ceilings of attempts per address and for everyone, in separate buckets for codes and for
  challenges. In the entry page, the command to read the log with Docker is
  `docker compose --env-file arauto.env logs hub`. The automatic tests ran against a test hub and
  a fake authenticator: no real browser, Easypanel or proxy has run them.
  *Still a proposal:* the engine step (address, key and a "Test" button): the check window only
  says whether an engine is set, and never shows its address or key.
  *Pending decision (the maintainer's approval of the text):* three English lines that only
  `arauto-hub admin check` prints, and that are outside the approved texts: "Not set in this
  environment.", "Only the running hub sees it: open the panel and the check window." and
  "Replaced when the first passkey is registered.". The window shows no sentence for the state
  "later" of the database password.
  The step 1 sentence that says which block to take is "Find the ARAUTO FIRST ACCESS block: the
  newest one is the last, at the bottom of the log. Copy its code." (approved on 13/11/2026): it
  asks for no search, since the Easypanel log viewer has none.

## T1. Hermes

- **Shows:** counters ("5 connected, 1 waiting, 0 in alert") and one line per Hermes: name,
  state ([10](10-maquinas-de-estado.md), section 3), numbers with access,
  connector version, last seen. (16/11/2026, [decision 0049](decisoes/0049-acordar-pelo-whatsapp-so-pelo-verbo.md): the column "Woken by WhatsApp" is gone; whether WhatsApp may wake a Hermes is read from the verb "be woken" of its accesses.)
- **Hermes card:** the limit of the protection; observed address, current and previous; what the
  device declared, marked as not verified; date of the connection; notices in the queue; latest
  events. Fixed text: "The tools appear on all of this Hermes's conversation platforms. Whoever can
  give it orders can use the granted numbers."
- **Who gives it orders (17/11/2026, [decision 0051](decisoes/0051-quem-da-ordens-a-um-hermes-no-whatsapp.md), part B, proposal: built and tested against a fake engine, not tried in a browser):** every line has the action "Who gives it orders", with its state in the muted style: "not recorded", "its own chat", "1 telephone" or "{n} telephones", or "outside WhatsApp" (18/11/2026, R3, proposal, not muted: it counts as recorded). It opens a window over the list, "Who gives {hermes} orders on WhatsApp", at `/hermes/whatsapp?name=`. (18/11/2026, option B of the window, proposal: built and tested against a fake engine, **not tried in a browser**.) The numbers of the hub are offered as choices, each by its alias with its telephone. "Its WhatsApp" is a radio: it has no WhatsApp, one of the numbers (a list box above 8 numbers; a number where another Hermes already takes orders cannot be chosen), or another telephone, typed. "Orders come from" is its own chat, "These telephones" or (18/11/2026, R3, proposal: built and tested against a fake engine, not tried in a browser) a third option, "Outside WhatsApp: another conversation platform, like Telegram", with the hint "Arauto then refuses nothing for {hermes}. The hub cannot check it: if {hermes} also takes orders on a WhatsApp, record that WhatsApp instead." Outside WhatsApp together with a telephone, a checked number or a typed line is refused: "Orders from outside WhatsApp take no telephone: choose It has no WhatsApp, and leave These telephones and Other telephones empty. Nothing was saved." A save to it asks nothing unless it unprotects chats (then the window that asks names them), and says "Saved. {hermes} takes its orders outside WhatsApp: Arauto refuses nothing for it." As for the list option: a box per number of the hub (the box of its own WhatsApp, marked "its WhatsApp", comes disabled unless it came back checked after a refusal, 18/11/2026), and "Other telephones", one per line, for telephones that are not numbers of Arauto, in a box tall enough for every telephone recorded (up to 12 lines); at most 16 telephones in all, counted as the command counts them (both forms of a Brazilian mobile once). The form sends aliases; the hub reads their telephones and saves telephones. A typed telephone that does not start with "+" stops the save once: the window comes back, with nothing saved, saying how the hub read each line (the telephone, the number of Arauto it is or that it is not one, a repeated line, a line that is not a telephone, "n of 16"); saving again with the same lines keeps them as read. The error is at the top of the window, tied to its field. Another Hermes taking orders on the chosen telephone is said before the window that asks. Its own chat together with a list is refused, as in the command. The window says that Arauto refuses every Hermes, the Hermes included, writing in that chat, and carries one fixed sentence about the risk **whatever is recorded**. Saving calls the same function as `arauto-hub admin hermes whatsapp` (same rules, same audit, same refusals). A save that leaves no chat protected (a first save with everything empty included) or that unprotects a chat first shows a window over the first one, "A Hermes could give {hermes} orders", naming the chats that stop being protected (alias first), with "Remove the protection" or "Save without protection" and "Go back"; its close button goes back too; "Go back" returns with every choice and what was typed, and **nothing is saved before the answer**. A save that protects more asks nothing. The window that asks for a telephone the connector reported (part E) is **not built**. Not built either: a Hermes removal in the panel (the panel only revokes; the line "Arauto stops refusing writes in the chat where {hermes} takes orders." is printed by `arauto-hub admin hermes remove` when the Hermes had a record). Change of 01/12/2026 (proposal; built, tested against fakes, not tried on a real Hermes): when the record names a chat, the window also says "Arauto does not wake {hermes} in these chats: its own channel answers them. The exception is a message whose telephone is not known: it still wakes {hermes}, as data."; its telephones are also what the role window of a number offers, once, when both uses are first chosen with an empty list.
- **Numbers and roles (01/12/2026, [decision 0058](decisoes/0058-numeros-que-recebem-ordens.md), proposal; same status as in T4):** the Hermes card has a "Numbers and roles" block that lists each number the Hermes reaches with its role (and, for orders, the count of telephones). When a number takes orders for a Hermes whose connector is older than protocol 5, the hint S3 ("Reconnect {hermes} to receive orders from {number}: its connector is older than this kind of number.") appears under the Hermes line and in its card. Change of 01/12/2026 (proposal; built, tested against fakes, not tried on a real Hermes): the block lists the third role, "Public service and orders for {hermes}", S3 holds for it too, and "Shows steps" appears on the card of a number that shows them.
- **One "Actions" button per line (19/11/2026, option 2 of the row actions: built, not tested, not tried in a browser):** the lists of Hermes (T1) and of WhatsApps (T4) show, in each line, one button, "Actions" (three dots and the word), a plain link to a window over the list: `GET /hermes/actions?name=` and `GET /whatsapps/actions?alias=`. The window has the name or alias as title, the state (and the numbers of a Hermes, or the telephone of a number) and the list of every action the line offered before, in its current state, each with an icon, its label, the value it has now (only "Who gives it orders") and one line that says what it does. The actions that end something (Revoke, Disconnect, Remove) come last, in a group of their own, and lead to the same questions as before; an action that posted a form still posts it. The window adds no question and changes nothing an action does; opening it writes nothing. "Who gives it orders" is a column of the Hermes list, its value a link to the window of T1; the tags of a number sit on a second line under its alias. An unknown name or alias goes back to the list.
- **The reason of an invite and the standing of the connector (19/11/2026, [decision 0053](decisoes/0053-a-reconexao-diz-o-motivo.md), proposal: built, tested without a real Hermes, not tried in a browser):** the window of the actions of a line previews the reason the message would give ("If you issue it now, the message tells the Hermes: Why: {reason}", only when the message has a Why line; the form carries the reason it showed in a hidden field, `reason_seen`). A line that was connected before and has no device offers "Reconnect" in that window, with nothing to revoke. A line whose label is "Disconnected" says that the connector has not reached the hub since a time, that a restart of its gateway comes first, and that a reconnect is only for a move to another machine or a lost .arauto folder. A line approved and waiting for the connector says that the connector confirms the approval when it runs, that its gateway must restart once if the Hermes said its program was replaced or a key was made, and that another invite cancels the approval (the same sentence is on the screen after the approval). On the screen that shows the message, when the state changed between the window and the write, a line says: "The state changed after you opened this window. The message gives the reason as it is now: {reason}". In the list, a connector that is older than what the hub serves shows its number in the colour of waiting and, when the hub knows its bundle number, a line says so ("{name} runs an older connector ({old}); this hub serves {new}. Reconnect it to update. Its Arauto tools keep working until its gateway restarts, and the new connector runs from that restart."); that line shows only with a known bundle (a hub built by the image whose served files match the digests compiled into it; proposal, the image was not built), and a development build has none. A connector whose gateway has not restarted shows "Restart pending", with a line that says no reconnect is needed; that line and the line of an older connector are drawn on the amber ground of waiting, with an amber bar at the left, so the admin sees that the line waits for a gateway restart or a reconnect (asked by the maintainer on 19/11/2026); a connector that is not one the hub serves has a line that says so. A connector that declares the number the hub bundles but another file (the hub was rebuilt after the install with the same number) has, since 10/12/2026, its own line, on the same amber ground and counted in "Outdated": "{name} runs a build of connector {version} that differs from the one this hub serves now, usually because the hub was updated after it was installed. Reconnect it to update." ({version} is the hub's bundle number, never the declared text; the line shows only with a known bundle). The line of counters adds "Outdated: {n}" when it is above zero. The labels are "Revoked", "Left", "Expired" and "Restart pending". The texts of the reason are in decision 0053.
- **Actions:** Connect Hermes; Accesses; Reconnect; Rename; Revoke (asks for the name typed;
  18/11/2026: built and tested against a fake engine, not tried in a browser); Delete (only with no
  invite issued and no device pending, approved, active, suspended or in quarantine). After revoke,
  deny or a save of who gives it orders, the list says what the Hermes is now, in the line between
  the heading and the table (same date and status).
- **Change of 10/12/2026 (proposal; built, tested against fakes, not tried in a browser): the tab is "AI agents".** The menu item, the title ("Your AI agents"), the columns ("Agent", "Connection"), the button ("Connect an agent") and the empty sentence ("No agent yet. Connect the first one with the "Connect an agent" button.") say "agent": the list now holds Hermes, OpenClaw agents and agents of other platforms. Each line has a small tile before its name and the kind under it. The kinds, the tiles, the OAuth rows and the new windows are in T11. Everything else in this section holds for a Hermes line.
- **Empty:** "No Hermes connected. You send a message to Hermes's command channel and type here
  the verification code it answers."
- **Quarantine:** "The hub no longer trusts the credential of {name}. Reason: a credential already
  swapped was presented | two connections at the same time | unreadable credential | the last use
  was not recognized on reconnecting. The access is stopped." Ways out: Reconnect or Revoke. There
  is no "release".
- **Connection taken:** "The connection of {name} was taken by another, coming from {address}." It
  appears whenever the hub takes for dead a session that was serving and another comes in its place.
- **Closed by the device itself:** "{name} asked for its own closing, from {address}. Last
  use: {date and time}, from {address}."
- **Reuse after the closing:** for a device that was revoked, replaced or expired by inactivity
  and that presents an old credential: "A copy of {name} was used before the closing."
- **Hub restored:** a banner on all screens: "The hub came back from a backup of {date}. What was
  approved, revoked, reconnected or changed in the accesses after that was lost. Reconnect each
  Hermes and check the accesses and the list of admins." The Hermes with an active device appear as
  suspended, each one with "Reconnect" and "Revoke". There is no "reactivate". The devices that
  presented a valid seal the database does not explain appear in a separate list, with time, address
  and what they declared.

## T2. Connect Hermes

```
Connect Hermes: Ana                   The invite is valid for 14:32 more · single use
┌──────────────────────────────────────────────────────────────────┐
│ (the connection sentence, read-only, in the language of the panel) │
└──────────────────────────────────────────────────────────────────┘
Send it as a new message, not as a reply to one of its notices. If it asks
you to confirm, answer in your own words.
Click the message to copy it.    Cancel invite
> Show the command instead      (the old block; send one or the other, not both)

1. Send it in the command channel of Hermes "Ana". Nowhere else.
2. It will answer a 6-digit verification code. Come back here.

[x] Invite issued                 14:02:11
[ ] A device used the invite      waiting...
[ ] Connector up
[ ] Code confirmed by you
[ ] First credential confirmed
```

- **The steps:** "Connector up" lights up on the first channel connection of the device, waiting or
  already in the swap. It and the one for the code light up in any order.
- **Name:** unique, 3 to 32 characters, only letters, numbers, space and hyphen. A short name with no
  symbols reduces what it manages to carry into the sentence.
- **The sentence only exists on this screen and in this tab.** The hub does not keep the invite.
  Reloading shows "The invite is valid for mm:ss more, but the message cannot be shown again". The
  instruction page it points to keeps serving until the request is decided or the invite expires
  ([14](14-protocolo-do-canal.md), section 1).
- **Status: proposal.** The sentence and the page were not tried on a real Hermes yet.
- *Built (18/11/2026, tested against a fake engine, not tried in a browser):* the waiting screen
  says that the message cannot be shown again and offers "Issue another invite", which cancels the
  one before. A form that issues an invite carries what it replaces; a resent or stale one (browser
  Back, reload, an old tab) issues nothing and leads to the waiting screen.
- **There is no "send by e-mail" or "send by WhatsApp".** A sentence or block that reached Hermes through
  a number of the hub would arrive as data, and must be refused.
- **If Hermes asks for approval to run the command,** the one who approves is you, in the command
  channel.
- **Timed help:** 90 seconds without an enrollment open "Nothing has arrived yet", with the three
  causes: Hermes is waiting for your approval; Hermes does not reach the hub; the message was sent
  somewhere else (built, same date and status; shown from 90 seconds after the invite was issued,
  also without script).

## T3. Confirm connection

```
A device used the invite of "Ana"                     confirm within 09:41

Seen by the hub       address 203.0.113.7 · 14:03:02
Said by the device    machine hermes-ana · connector 1.0.0 · Hermes 0.22.5
                      (the device may lie here; what decides is the code)

Type the verification code Hermes answered in the command channel:
        [ _ _ _ ] - [ _ _ _ ]

[ Approve ]      [ Deny ]      I received no code at all
```

- **The panel does not display the verification code.**
- **Approve** only with the right code, and it asks for the passkey.
- **"I received no code at all":** "If Hermes did not answer a code, do not approve. If it answered
  AR-102, another device used the invite: deny and generate another."
- **States:** wrong code ("attempt 2 of 5"); 10-minute deadline run out; another device
  tried the same invite (alert, and the current request stays valid); Hermes ran the command
  again ("the last code it answered is the one that counts").
- **On reconnecting,** before the code: "Last use of the current device: {date and time}, from
  address {address}. Do you recognize it?" If Hermes was off and there was use, someone used a copy.
  "I do not recognize it" raises the copy alert, puts the old device in quarantine if it was active
  (suspended or in quarantine, it stays as it is), shows its calls since then and lets the
  approval go on.
- **After approving:** "Ana was approved. As soon as the connector confirms, it appears as
  connected." On a first connection, it is followed by "It has no access to any number yet", with
  the button "Give access". On a reconnect, it is followed by "The accesses Ana already had are
  valid again for this device", with the button "See accesses".

## T4. WhatsApps

- **Shows:** one line per number: alias, paired number, state, Hermes with
  access, time of the last message received (no content), and an Actions column (built on
  15/11/2026; the other columns are as before).
- **Buttons of the tab:** "Connect WhatsApp (WAHA)" opens T5. "Connect WhatsApp (native · in test)"
  opens a window that says, in fixed text, that an engine built into Arauto is only being studied
  and is not part of this version, and that for now numbers connect through WAHA. It has no form
  and does nothing. A built-in engine is **not decided** (decision 0044).
- **The official engine (28/11/2026, [decision 0057](decisoes/0057-a-api-oficial-do-whatsapp-como-segundo-motor.md), proposal; built, covered by tests against a fake Meta, not tried on a real Meta account):** a third button, "Connect WhatsApp (official · Meta)", opens T10. While the official engine is being set up the list has one row for it: "Meta test number", the state "setting up" (or "Meta not set" before the first value), "Mission n of 18" and the link "Continue setup". Since 05/12/2026 ([decision 0061](decisoes/0061-mais-de-uma-conta-oficial.md), proposal, built, tested against a fake Meta, not tried on a real Meta account) "Connect WhatsApp (official · Meta)" opens the window of the official accounts (T10), and the row of an official number has a column with the account it belongs to. Since 29/11/2026 every row carries a tag, "WAHA" or "official · Meta"; an official number's row adds a line with its quality, the limit shared by its business portfolio and the state of its display name, the states below, and the Actions of T10; a WAHA row has the action "Move to the official API", which opens the guide at its last stage.
- **The role of a number (01/12/2026, [decision 0058](decisoes/0058-numeros-que-recebem-ordens.md), proposal; built, covered by tests against a fake engine, not tried on a real installation and not tried by the maintainer):** each line has a Role column: "Public service", "Orders for {hermes}" (with the count of telephones on the list, or "No telephone: nothing here is an order"), or "Orders: no Hermes" when the Hermes was removed. The first action of a number is **Role**; an order number has no "Orders" (decision 0051) and no "Move" action. The role window ("Role of {alias}") offers "Public service" (hint: "Anyone can write here. What people write is data, never an order.") and "Orders for one Hermes" (hint: "Only the telephones on the list give orders. Anyone else gets no reply and wakes nobody."), the chooser of the Hermes, and the field "Telephones that may give orders" ("One per line, with + and the country code. At most 16."), which counts the lines ("{n} of 16", "{n} of 16: remove {k}.", "16 of 16: the list is full.") and names a bad line ("Line {n} is not a telephone: start with + and the country code."). A confirm window ("Make {alias} take orders for {hermes}?") shows the count of telephones, the fixed risk sentence S2, the warning about another bridge on the same number, and the button "Yes, take orders for {hermes}"; going from orders to public says that every message is data again and that the list is cleared. The refusals of the window are fixed sentences that end "Nothing was changed.": an official number (R1), another Hermes with an access, a Hermes lacking Read, Send or Be woken, a number in a WhatsApp orders record of 0051, no Hermes chosen. The move chooser shows an order number with R2 instead of letting it be chosen. The panel has the sentences in 9 languages; the approved ones (S2, S3, R1, R2) are in the decision. A saved role says "Saved. {alias} takes orders for {hermes}. Telephones on the list: {n}." or "Saved. {alias} serves the public: every message is data again, and its list is cleared."
- **Both uses and the steps (change of 01/12/2026 (proposal; built, tested against fakes, not tried on a real Hermes), [0058](decisoes/0058-numeros-que-recebem-ordens.md) and [0059](decisoes/0059-passos-nas-conversas-de-ordens.md)).** Orders alone was tried on 01/12/2026, in real use, on one real Hermes and a real WhatsApp; both uses and the steps were tested only against fakes. What changes in the line above:
    - The Role column also shows "Public service and orders for {hermes}", or "Public service and orders: no Hermes". The role action says "Public service for anyone, orders for one Hermes from listed telephones, or both." A number that takes orders has no "Orders" and no "Move" action.
    - The role window has a third choice, "Public service and orders for one Hermes" (hint: "Listed telephones give orders, each in their own chat. Everyone else is served as the public, and so is a listed person whose telephone WhatsApp does not tell."). When it is first chosen with an empty list, the field comes filled with the telephones of the Hermes's record, with the note "Filled in with the telephones that give {hermes} orders in the AI agents tab. Check them: from here on this list is separate." (wording of 10/12/2026, after the tab was renamed); nothing is written before the confirm.
    - The confirm of both uses ("Make {alias} serve the public and take orders for {hermes}?") shows sentence S4, the warning about another bridge and "Yes, serve the public and take orders for {hermes}". From both uses to orders only, it also says "From now on only the telephones on the list are answered on {alias}. Anyone else gets no reply and wakes nobody." Going back to Public service now asks first, in a window titled "Role of {alias}" with a red "Save"; with its Hermes gone it shows the facts only.
    - The Hermes of a number that takes orders changes only through Public service, which clears the list and "Show steps".
    - A field "Show steps in the order chats" (hint: "While {hermes} works on an order, the person who gave it sees in that chat the name of each tool it starts. A step may be missing. The public never sees them."). Saving that field alone asks nothing. On a number that takes no orders it is refused: "Only a number that takes orders can show steps. Nothing was changed." With a connector older than protocol 6 the panel says "Reconnect {hermes} to show steps on {number}: its connector is older than this option." A number that shows steps has "Shows steps" on its line.
    - A confirm is valid only for the state it was drawn from (number, role, Hermes, list and "Show steps"). If one changed, nothing is written and the role window shows "{alias} was changed after you opened this window. Nothing was saved. The window now shows what is saved: make your change again."
    - Save stays off until the role, the Hermes, the list or "Show steps" differs from what is saved.
    - A saved role of both uses says "Saved. {alias} serves the public and takes orders for {hermes}. Telephones on the list: {n}." The new sentences are in 9 languages.
- **Actions on each line, by state** (built; a button that the state does not allow is not shown):
  Pair or Pair again (unpaired, disconnected, or pairing with no run in the hub); Continue pairing;
  Restart the engine session (failed); Disconnect from WhatsApp (connected, reconnecting); Decide
  (number swapped); Remove (any state). (17/11/2026, [decision 0051](decisoes/0051-quem-da-ordens-a-um-hermes-no-whatsapp.md): the "command" mark of a number, which the
  Add window offered and could not change afterwards, is gone. Who gives a Hermes orders is recorded
  per Hermes, by the command `arauto-hub admin hermes whatsapp` and, since part B (built and tested against a fake engine, not tried in a browser), by the window of T1. Each number that takes part in a record carries a tag, linked to the window of that Hermes: "gives orders to {hermes}" (the number is a telephone that gives it orders) or "{hermes} takes orders here" (the Hermes's own WhatsApp runs on it). Each line also has the action "Orders" (a number that is not removed), at any time after the number is in the list: a short form asks which Hermes (each with what the number is for it now) and whether the number gives it orders or is its WhatsApp, with nothing chosen beforehand, and opens that Hermes's window with the number already chosen (18/11/2026); the tags and this way in return to this tab after a save or a cancel. The address names the alias, never a telephone. That is only a fill: nothing is saved until the admin saves, and the window that asks first applies as in T1.)
- **The alert band (19/11/2026: built, not tested, not tried in a browser):** each alert of the band above the menu has a "Dismiss" button, a form that posts the id of the alert (never in an address) to `POST /alerts/dismiss`. It calls the function behind `arauto-hub admin alerts --ack`, which only marks the alert as seen; neither the command nor the button writes an audit event or treats a kind apart, so every listed alert has the button. The answer goes back to the list the admin was on (only `/`, `/whatsapps` or `/accesses`), else to `/`.
- **What a write says (18/11/2026: built and tested against a fake engine, not tried in a browser):** every form of a number ends on the list address, `/whatsapps?alias=` (with `&said=` and one fixed word when WAHA did not answer or the hub refused), so a reload or the refresh of the list never sends the form again. The line between the heading and the table takes the tone of what it says: the state of the number in its own color, a WAHA that did not answer in the amber band, a refusal in red, the command in it as code. A removed number is said removed.
- **Disconnect and Remove ask for the alias typed, and not the passkey again.** The passkey on every
  action (decision 0019) is not built (decision 0040, pending decision 2). The alias typed, the
  `POST` with the panel's `Origin` and the full panel session are the strictest check that needs no
  new mechanism. Remove also needs one choice, with none preselected: keep the history in the
  engine, or erase it there. The message archive is not built. The alias typed is shown as it is
  spelled; the label around it keeps its style. A refused Remove keeps the choice that was made;
  the alias is typed again only when it did not match (18/11/2026: built and tested against a fake
  engine, not tried in a browser).
- **First number:** acceptance recorded in the audit: "The engine is an unofficial WhatsApp
  client. WhatsApp may block the number. Use numbers you can afford to lose." In the panel it is
  asked only for the first number the organization ever had (removed ones count) and is recorded
  as `risk_accepted` on `number.added`. The command does not ask for it.
- **Errors:** the window says plainly when no engine is set (and points to `arauto-hub admin
  engine ...`: the engine key is a long-lived secret and is never typed on a screen), when the
  engine has no key, does not answer, refuses the key or answers something unexpected. The
  sentences below are older design text: "Engine unavailable: the hub has not talked to the engine since HH:MM. The Hermes stay
  connected and read what is already in the message archive; they do not send or receive new
  messages."; "Disconnected: the linked device was removed on the phone"; "This number sends, but
  the hub is not receiving its messages",
  with the Reconfigure button.

## T5. Pair WhatsApp

Built in the hub on 15/11/2026, in windows over the list (decision 0044, proposal).

- **Step 1:** alias and number with country code (the box "command" was removed on 17/11/2026, [decision 0051](decisoes/0051-quem-da-ordens-a-um-hermes-no-whatsapp.md)). For the first number the
  organization ever had, also the acceptance sentence of T4, which must be ticked.
- **Step 2:** the choice of QR or pairing code. It says the number is already in the list; its way
  out is "Pair later", which leaves the number unpaired and says so on the list (18/11/2026: built
  and tested against a fake engine, not tried in a browser).
- **Step 3:** the QR, drawn by the hub as an image in the page, which renews itself in the window,
  or the pairing code with the path on the phone and the time left (the hub's deadline, 3 minutes;
  the validity on WhatsApp's side is not known). Then "Paired: +00 00 00000-0000." If the paired
  number is another one: "The phone that paired belongs to a number different from the one given.",
  then the telephone given and the telephone that paired, side by side. "Keep this one | Undo…";
  neither is the main button. Undo needs a checkbox that confirms erasing the engine session's
  history. (18/11/2026: built and tested against a fake engine, not tried in a browser.)
  While the admin does not decide, the state is "number swapped" and the accesses stay stopped.
  A pairing that ends without pairing keeps the path on "Phone"; only a paired number reaches
  "Done" (18/11/2026: built and tested against a fake engine, not tried in a browser).
- **Cancel the pairing** stops the engine session and puts the number back to unpaired. **Closing
  the window does not cancel**: the pairing runs until its deadline, and the line offers "Continue
  pairing" to the session that started it. Another panel session sees that a pairing is running
  but never its QR or code.
- **Ceilings:** one pairing per number and three at a time per organization.
- **The QR and the code** are short-lived secrets: shown only in the panel, to the full panel
  session that started the pairing, in answers that are not cached, never logged, never audited and
  never written to the database. The hub drops them when the pairing ends.
- **Without script** the window reloads itself every 3 seconds and each reload carries the current
  QR; the countdown moves only on a reload. With script, each QR value travels once per window.
- **Not guaranteed:** see decision 0044. In short, nothing was tried in a real browser or against a
  real WAHA; after a hub restart a running pairing is lost and the row stays "pairing" for up to
  about 8 minutes; a stolen panel session can pair, keep, disconnect and remove numbers.

## T6. Accesses

The Hermes are in the rows; the numbers, in the columns.

```
Accesses          [ by Hermes | by number ]            filter: ________

                  Counter           Purchasing        Front desk
                  +00 ..0001        +00 ..0002        +00 ..0003
Hermes Ana        R S - W  all      - - - -           R S - W  all
Hermes Bento      R - - -  3 chats  R S M W  all      - - - -
Hermes Old        in quarantine (accesses preserved)

R read · S send · M modify · W be woken
(!) Counter: 2 Hermes are woken in the same chats
```

- **Cell:** scope (all | only chosen chats), the four verbs, "may start
  chats", chat lines. The screen writes the resulting sentence: "Hermes Bento may read in 3
  chats of the number Counter. It does not send, does not modify and is not woken."
- **Save** applies on the next call, without restarting anything.
- The editor holds no switch of the Hermes: the checkbox "Woken by WhatsApp" added by [decision 0045](decisoes/0045-a-marca-da-ligacao-basta-para-acordar.md) is removed (16/11/2026, [decision 0049](decisoes/0049-acordar-pelo-whatsapp-so-pelo-verbo.md)). "Be woken" is the only checkbox for waking by WhatsApp; its hint says: "the hub gives notice when a message arrives (requires reading). Turning it off also turns it off in the chats of this access that have their own rule." Turning it off removes the verb from those chat lines in the same write; turning it on does not touch them. Notes do not depend on it.
- **Warnings that do not block:** two Hermes woken or sending in the same chats; a restrictive chat
  line under the scope "all". (The warning for **send** on a number marked "command" went with the mark, 17/11/2026, [decision 0051](decisoes/0051-quem-da-ordens-a-um-hermes-no-whatsapp.md).)
- **Empty:** "Connect a Hermes first"; "Add a WhatsApp first"; "Nobody has access to
  anything. Click a cell to grant."

## T7. Audit

- **Shows:** timeline, from the most recent to the oldest: when, who (admin, Hermes,
  system), what, where (Hermes, number, chat), result, AR code, address.
- **Events:** invite issued, used, expired, cancelled and refused (AR-101); attempt by another
  device; verification code right and wrong; approval and denial; connection opened and closed;
  credential swapped;
  connection that ended without confirming the swap; connection taken by another; quarantine;
  revocation; closing requested by the device; reuse after the closing; use not recognized;
  two waiting connections with the same identity; new network or country; device replaced; access
  changed, with before and after; login; admin added and removed; passkey created and removed;
  number added, paired,
  removed; tool call; denial for lack of a verb; notice confirmed, expired and
  discarded; engine configuration corrected by the hub; hub restored from a backup; device
  suspended; unknown device with a valid seal.
- **Never contains:** message content, invite, credential, QR, pairing code. The end of a pairing (expired, failed or cancelled) is not audited, as today in the command; the start of a pairing is, and so is the add of a number.
- **Actions:** filter, open the detail, export (asks for the passkey). There is no edit or delete.

## T8. Admins

It is in Settings.

- **Shows:** the admins and the passkeys of each one, with the date of creation and that of the last
  use.
- **Actions:** add admin (the new one registers their own passkey), remove admin, remove passkey.
  All ask for the passkey of whoever does it. The last admin cannot be removed.
- **After the hub comes back from a backup,** the banner tells to check this list: an admin removed
  after the backup appears here again.

## T9. Org chart

**Proposal, built in the hub on 14/11/2026, tried only in a desktop Chrome without a window (15/11/2026).** Decision [0043](decisoes/0043-organograma-e-niveis.md). The menu has it after Accesses.

- **Shows:** a map with one band per level, the top one first, and a card per Hermes (state dot, name, the numbers it has and whether it answers or only reads, "not placed yet" when it has no place). Arrows mark the links. Their kind comes from the levels: from a higher level to a lower one, instruction; lower to higher, request; same level, note. The kind is only shown here; it gives no permission. A list view shows the same data (levels, Hermes, links) and is the way for the keyboard: it does what the map does. Every line of the network is on the chart, the agents of other platforms included (10/12/2026).
- **Actions (all on a draft):** add, rename, reorder and remove (when empty) levels, from 1 to 12; drag a Hermes to another level or place; draw a link by dragging from the card's handle to another card; click an arrow for its kind, the wake mark (the window says the mark is enough to wake by a note), the way back and removal; write a role text of up to 280 characters per Hermes, for the admin's own reading; undo.
- **Publish:** shows a summary of the changes, with the warning that links are security rules and that a link crosses numbers, and writes everything in one go. Nothing is written before it. The links, with their wake mark, go through the same code as the command `admin link add|remove`. Since 10/12/2026 there is no follow mark: the summary and the warnings of 0050 are gone and `admin link add` takes no such mark.
- **Stale:** if the chart changed meanwhile (another admin, a command, a Hermes created or removed), nothing is published, the page shows the fresh state and keeps the draft to apply again.
- **Empty:** "No agent yet. Connect the first one in the AI agents tab." (Change of 10/12/2026: the sentence names the tab by its new name.) With no level, the draft starts with one level holding every Hermes.
- **Without script:** three read-only lists (levels, Hermes, links) and a sentence saying that editing needs the script.
- **Live refresh:** the tab refreshes the states like the others, but pauses while there is a draft.
- **Narrow screens:** the view starts as a list; the map scrolls sideways.
- **Does not do:** edit accesses to numbers (the card shows them and points to Accesses); show or edit any WhatsApp waking setting (the drawer no longer has a line for it; 16/11/2026, [decision 0049](decisoes/0049-acordar-pelo-whatsapp-so-pelo-verbo.md), which removed the switch and the command `admin wake`); put people on the chart; put a Hermes in two levels; tell any agent the level names, the roles or the kinds (since 10/12/2026 the stage text of the tab says what the hub does tell it: only where each other agent sits, and the instruction mark of a note; see the change below). The command twin is `arauto-hub admin org show` and `org publish`.
- **Not guaranteed:** the draft is lost if the panel session ends before Publish; Publish does not ask for the passkey again (the note on top of this file covers it).
- **Change of 10/12/2026 (proposal; built, tested against fakes, not tried in a browser): the intro text of the tab.** The stage text under the title is now exactly: "The levels and the roles are shown here. The hub tells an agent only where each other agent sits: above, at the same level or below. When a note comes marked as an instruction, its notice says so too. A note without that mark is data. Only a link lets one agent send a note to another." The admin command `org show` prints the same text without the last sentence. The follow box, the follow lines of the publish summary and their warnings are gone with the follow mark ([06](06-modelo-de-dados.md), section 12). A draft that still carries a `follow` key is accepted and the key is ignored. The empty sentence of the tab still says "the Hermes tab", which is now called "AI agents" (T11).

## T10. Connect WhatsApp (official · Meta)

**Proposal, built in the hub (missions 0 to 12 on 28/11/2026; 8 and 13 to 18 on 29/11/2026), covered by automatic tests against a fake Meta, never tried on a real Meta account.** Decision [0057](decisoes/0057-a-api-oficial-do-whatsapp-como-segundo-motor.md). The layout follows the prototype the maintainer approved; where the build differs it is said below. It opens in a window over the list of T4, at `/whatsapps/official` (`?m=N` for a mission), and does the same as the command `arauto-hub admin whatsapp official ...`, with the same checks and the same sentences.

**What it is for.** To take an admin who has never used Meta's developer screens through the whole setup, one short mission at a time: the exact Meta screen (a button opens it in a new tab), the click path, what to copy, where to paste it in Arauto, and a check with Meta that answers in plain words. The admin may stop at any mission: Arauto keeps what was done and the same admin, or another one, continues from the first mission not done.

**Layout.** On top, seven circles with one short word each (Start, Meta, Keys, Connect, Test, Ready, Move), then one bar per mission, 0 to 18, and a line such as "Mission 4 of 18 · Keys · 3 done · 15 left". Mission 0 is "Before you start"; missions 1 to 18 fall in six stages, A to F. The window has "Stop here" and "Close: your progress is kept", and Esc closes it. Meta's own labels are written as Meta shows them, in the page language, with the English label in brackets; where the panel has no translation of a Meta label for a language, it shows the English label without brackets. Each mission shows "Screens checked on" with the date the screens were walked (28/11/2026), a link to Meta's page for the step, and a "This screen looks different?" line, which says that the value is the same wherever Meta moves it: paste it and "Check" says whether it is right.

| Mission | Goal | What the hub does |
|---|---|---|
| 0 | Before you start | Nothing: says what the admin needs (admin access to the company's business portfolio at Meta, a computer, their own phone for the test message). |
| 1 | Find the company's business portfolio | The admin pastes its ID. Checked with the key: the Messaging account must belong to this portfolio. The admin may tick it only if Meta did not show it. |
| 2 | Create a new app, only for Arauto | The admin pastes the App ID. The text says to create a new app even if the company has one, because an app sends its WhatsApp events to one address only. Checked with the app secret and the key. |
| 3 | Find the WhatsApp account and the test number Meta made | The admin pastes two IDs in one form: Messaging account ID (formerly WhatsApp Business Account ID) and Phone number ID. Checked once the key is there. |
| 4 | Create the key Arauto uses to send messages | A write-only field for the Meta access key (see below). Counts as done once saved; the hub then reads the accounts, which lights missions 1 and 3. |
| 5 | Copy the app secret | A write-only field for the app secret. Meta judges the key only together with it, so this check judges both: valid, permanent, with the permissions Arauto needs. |
| 6 | A separate key for the system that creates the templates | Nothing is pasted in Arauto: the key goes to the team of that other system, and the admin ticks it. The mission says never to paste it in Arauto. |
| 7 | Connect Meta to Arauto | The address to copy, "Make a verify value", the steps in Meta's webhook screen, "Subscribe the app", and "Check". |
| 8 | Send a test message and answer it | The admin types their own phone, which must be on Meta's test list (the mission says where to add it); "Send test message" sends one text from Meta's test number. The phone is used for that one call and kept nowhere. The mission is done when the admin's answer arrives at the hub, signed by Meta. A phone not on the list gets a fixed sentence (AR-721). |
| 9 | Add a payment method to the account | Ticked by the admin: the hub cannot see it. |
| 10 | Publish the app, so real messages arrive | Ticked by the admin: the hub cannot read the app's mode. |
| 11 | Choose the name people will see | Ticked by the admin now; the hub reads the name and Meta's review after the number is added (mission 16). |
| 12 | Check that the company is verified by Meta | "Check" reads the status. "Not verified" lets the admin go on (Meta limits how many people can be written to per day until it is verified). Ticked only while Meta showed nothing. |
| 13 | Have the campaign template approved | Lists the templates Meta has for the account with their state (Approved, Approved but this version cannot send it, Meta is reviewing, Rejected, Paused, Disabled) and "Refresh from Meta". Done when one is approved. The text says another system creates the template and Meta reviews it. |
| 14 | Check that everything is ready, and confirm the move | A list of what the setup saw, in the guide's colours (green: Arauto saw it at Meta; ring: you said it is done; amber: a notice that does not stop you), then the choice of the WAHA number to move. The move needs the box ticked, the alias typed, and the confirmation that the Hermes that send on this number have stopped. The move does not refuse for an order record: the ready check and the confirm window name each Hermes that is affected and how ("its own WhatsApp runs on this number" or "this number gives it orders"), and the confirmed move, after Meta registered the number, ends those WhatsApp command chats **in the same write**: a Hermes whose own WhatsApp runs on the number loses its whole record, and a Hermes that the number gave orders to loses only that telephone, with one audit line per Hermes (`hermes.whatsapp_orders_changed`, reason `number_moved`). "Go back" removes nothing. This is the maintainer's decision for the move ([0051](decisoes/0051-quem-da-ordens-a-um-hermes-no-whatsapp.md)); it was built on 29/11/2026 and covered by tests against a fake Meta. |
| 15 | Delete the WhatsApp account on the phone | The path on the phone (WhatsApp's own menus, which may differ), a tick "I deleted the WhatsApp account" and a wait of 5 minutes, advisory, with the time left. |
| 16 | Add the number in Meta | The path in WhatsApp Manager, then the number's ID is pasted and checked: another telephone than the number's, or a display name Meta declined, blocks; a name still in review is a notice. Meta's code goes to the phone by SMS or call and is typed in the panel (never kept). |
| 17 | Register the number for Arauto | A write-only field for the two-step PIN (6 digits): typed once, sent to Meta, kept nowhere. The hub checks that the move is allowed, registers the number at Meta and only then moves it: a refusal by Meta moves nothing. A box chooses whether the WAHA session is erased with its history or only stopped. The mission also says the way back. |
| 18 | A real message both ways | The admin writes a word to the number from their phone; the hub shows that a signed message arrived, and "Send an answer" replies. |

- **The two keys (missions 4 and 5).** Each is a masked field, `autocomplete` off, in a form sent once with the panel's `Origin` check; the hub seals the value in the same request and never writes it back to any page, not even masked. After saving the page says only "{label} set {date} · Meta accepted it {date}" and offers "Replace". The text says: "Paste it only here. Do not send it in a chat or e-mail. Arauto keeps it sealed and never shows it again." A value pasted in the wrong field (an ID that looks like a key, a key that looks like an ID, the same ID in two fields) is refused with a fixed sentence and is kept nowhere. This is the exception that [04](04-seguranca-conexao.md) (sections 4, 5 and 6) and `CLAUDE.md` principle 2 state.
- **The verify value (mission 7).** "Make a verify value" draws a new value and shows it **once**, in the answer to that request, with a "Copy" button and the minutes left (15). It is never stored in the clear; a page opened later says a value was made and is shown only once, and offers to make another. If the hub has no webhook address (the two variables are not set), the mission says so and tells whoever installed Arauto to set `ARAUTO_LISTEN_WEBHOOK` and `ARAUTO_WEBHOOK_URL` on the hub's server.
- **"Subscribe the app" asks first.** The first press only reads what the Messaging account lists and shows what the write changes at Meta, a warning when another app already receives the account's events ("if it is another system's, leave it"), and a box to tick. Only with the box does the hub write at Meta; without it nothing is sent. Mission 7 opens with "Use only the app made for Arauto in mission 2."
- **Checks.** Opening the guide, or any page of it, never asks Meta: only the "Check" buttons do, so a reload sends nothing. Every answer is one sentence from a closed table in the 9 languages; Meta's own text, a trace id and a raw error are never shown. Where a refusal has a fix, the sentence says it ("This key is not of a system user. Make the key in the screen of the system user."). A step the hub saw is "checked"; a step the admin ticked is shown as "You said this is done. Arauto cannot check it."; and a tick never stands in for a check the hub already made.
- **Where it differs from the prototype.** Mission 7 has no one-click "Connect the webhook": Meta does not let an app's WhatsApp webhook be set by an API call, so mission 7 is the "by hand" path only. Mission 4 does not turn green by what Meta says, because Meta reads a key only with the app secret. The result sentences are the command's. Mission 3 is one form with one Save. Ticks are a box and a Save. The line about the messaging limit, in mission 12, is left out.
- **The Actions window of an official number** (since 29/11/2026): the state and what to do about it, the quality and the shared limit, the display name state, all templates with their state and "Refresh from Meta", "Register again" (the PIN is typed again, as Meta asks after a new display name is approved), "Replace keys" (opens mission 4 with an empty field; mission 5 does the same for the app secret) and "Setup guide".
- **States and alerts.** The list shows the states Restricted, Keys refused, Payment problem and Not registered ([10](10-maquinas-de-estado.md), section 9), and the alert band gets six alerts: four that name the alias (WhatsApp restricted the number; Meta refused its keys; Meta refused a send for a payment problem; the number is not registered on the Cloud API) and two more since 29/11/2026: the quality Meta gives a number dropped (to medium or low, named by alias, once per change) and Meta paused or disabled a template (named by the template, once per change).
- **Where the build differs from the prototype (second part).** No "Delivered to your phone" line in mission 8 (the hub cannot know it); mission 14 drops the paragraph about a Hermes that could give orders and the line about the connector (the confirm window names each affected Hermes instead); the PIN form stays after a refusal by Meta, to try again; the 5-minute wait is advisory; the sending-speed fact is not in the Actions window.
- **Empty and error.** Before any value the mission says what to do; a Meta refusal, a timeout or no answer from Meta gives a fixed sentence ("Arauto could not reach Meta. Check the internet connection of the server and try again.") and changes nothing already stored.
- **Not guaranteed.** The click paths and labels were read on Meta's screens on 28/11/2026 and Meta changes them: [meta-cloud-fatos](../referencia/meta-cloud-fatos.md) holds the dated table. Nothing was tried on a real Meta account. The Meta labels in Spanish, French, German, Russian, Hindi, Chinese and Japanese are partly left in English, and the ones translated were not checked against Meta's screens; the other sentences in the nine languages were written by a model, with no native review. Replacing the keys, registering again and moving a number rely on the panel session (the passkey on every action is not built).

**Several official accounts (05/12/2026, [decision 0061](decisoes/0061-mais-de-uma-conta-oficial.md), proposal; built, covered by automatic tests against a fake Meta, not tried on a real Meta account or in a real browser).**

- **The window "Official accounts"** (`/whatsapps/official/accounts`) is what "Connect WhatsApp (official · Meta)" opens. It lists each account with its name, its state (Ready, Setting up, Keys refused), its numbers and the next step, and an "Actions" button per line. It also adds an account: mission 0 names a new account. An account of another organization is "not found", never shown.
- **Ready** means the keys were accepted and a template is approved; **Setting up** names the mission where the guide resumes; **Keys refused** appears when a number of the account was refused by Meta or the check of the key failed. The command says "ready" by the same rule ([10](10-maquinas-de-estado.md), section 10).
- **Every guide names its account**, and the account is in every route and form of the guide. With a single account an address with no account serves it; with several, it opens the window of the accounts.
- **The Actions window of an account** holds the guide, "Replace keys" and "Remove". Removal asks for the name of the account typed, as the removal of a number asks for the alias. It is refused, with a sentence, when any number, a removed one included, belongs to the account; otherwise it erases the sealed keys and everything the account kept, and says that Meta keeps the portfolio, the app, the Messaging account and the webhook subscription. The command twin is `official account list|add|remove`, and every other command takes `--account NAME` (needed when there is more than one).
- **The last stage, Number.** Mission 14 asks how to add the number: **a new number** (missions 14 to 17: ready and the alias; the number's ID in Meta; register; a real message both ways, 17 in all) or **move one from WAHA** (14 to 18, the missions of the table above, 18 in all). The count in "Mission n of 17" turns to 18 when the move is chosen. The choice, and what a way has asked so far, stay in the address until the number row is written.
- **A new sentence:** "This test number already belongs to the account {account}. Nothing was saved."
- **The alert "keys refused" of an account** is raised once, while unseen, when the setup check or the supervision finds that Meta refuses the keys of that account.
- **Not guaranteed.** Meta's screens for a second portfolio were not walked. A Meta id that another organization of the hub holds is refused with a generic sentence, which tells the admin that the id is used elsewhere in the hub.

## T11. AI agents: connect an agent of another platform

**Proposal, built in the hub on 10/12/2026, covered by automatic tests against fakes, never tried in a browser with a real platform.** Decisions [0062](decisoes/0062-agentes-de-outra-plataforma.md) to [0064](decisoes/0064-diretorio-e-perfil-do-agente.md) and [0067](decisoes/0067-openclaw-pelo-conector.md). The live tests of 08/12/2026, with a ChatGPT agent and a Claude agent, ran against a throwaway test plugin, not against this screen or this code. Every screen here needs a full panel session, and every `POST` checks the origin, as the other screens do. Texts are in the nine languages of the panel; the product names (ChatGPT, Grok, Claude) stay as written.

**The list (T1).** One line per agent, with a tile, the name and the kind under it: "Hermes", "OpenClaw", "Dot · ChatGPT", "Grok Bot", "Claude Duet" or "OpenBot" (hint: "AI agents on your computer"). **Every kind shows its logo**: Hermes, Dot and Claude Duet a picture that fills the tile, OpenClaw and Grok Bot a drawing on it (Grok Bot has a second one for the dark theme). The column "Connection" shows the connector for a Hermes or an OpenClaw agent and "OAuth sign-in · {platform}" for the others, whose columns of numbers and of who gives orders show a dash (an agent of another platform has no WhatsApp access in this version). The state of an OAuth line: "Connected" (an active sign-in); "Waiting for sign-in" with a "Continue sign-in" button beside "Actions"; "Sign-in closed" (nobody signed in within 30 minutes of its opening); or "Sign-in revoked". A connected Dot line that has no subscription to new notes shows an amber row saying that a note to it waits until it calls the hub, and to ask it on the platform to subscribe. An OpenBot line that is connected adds a line under its name: "Notes go to: {agent}" (the alert is on or stopped and a list arrived) or "Note alerts: off". Under the row, an explanation: on the amber ground, "Note alerts are not set up: a note waits in the thread until OpenBot calls the hub." (the row also gets a "Set up note alerts" button beside "Actions"), or, when a new list no longer holds the chosen agent, "{lost}, the agent you chose, is not in OpenBot's latest list. Notes now go to {sender}, the agent that sent the list." with a "Choose again" link; on the red ground, for a stopped alert, one of the two stop sentences of the alert window (below) with a "Note alerts" link, and the state of the row turns from "Connected" to the red "Note alerts stopped". Two lines above the list: "Removed {name}." and "Revoked the sign-in of {name}. {platform} is refused on its next call."

**"Connect an agent".** The button opens a window over the list: "Which kind of agent?" with six choices in three groups, "On your server · with the connector" (Hermes, OpenClaw), "On another platform · with OAuth sign-in" (Dot · ChatGPT, Grok Bot, Claude Duet) and "On your computer · with OAuth sign-in" (OpenBot, hint "AI agents on your computer"), each with its tile and a one-line hint. Without the agents port (the hub has no `ARAUTO_LISTEN_AGENTS` and `ARAUTO_AGENTS_URL`), the four OAuth choices, OpenBot included, are disabled and say "Not available yet". OpenClaw is always disabled and says the same, until its connector side exists (27/12/2026, [decision 0071](decisoes/0071-a-porta-dos-agentes-aceita-os-documentos-reais.md)). Hermes leads to the Name screen of T2. The kinds that sign in by OAuth lead to a form (OpenBot's is described with it, below) with a short how-to, the name (32 characters), the title (60) and the specialty (120), both optional and one line each; "Create the line" creates it and goes to the sign-in. A title or specialty that is too long or has a line break, a name already taken or a name retired each get their own sentence.

**The sign-in guide.** A page over the list that refreshes every 3 seconds. It shows this hub's MCP address (the address of the agents port plus `/mcp`) in a box with a Copy button, and the steps: the line is created; the platform opened the sign-in page (done when the hub has seen a request of that platform waiting, otherwise "Waiting for {platform} to open the sign-in page…"); and "Waiting for your approval on that page…". When the sign-in is complete it shows "{name} is connected." with what to do next (ask the agent to subscribe to new notes, place it in the org chart and create its links: without a link no note reaches it) and stops refreshing. A line with no sign-in open and none active goes to its Actions window. "Continue sign-in" on a line that waits, and "Sign in again" on a revoked or closed one, open the guide again; the second starts another 30 minutes.

**"Add to Claude" (Claude Duet only).** The guide of a Claude Duet line has a personal link, opened in a new tab, to Claude's page that adds a custom connector with the name "Arauto" and this hub's MCP address already filled in. Under it: "Owner of a Claude organization?" and a link to add it for the whole organization, and "Or copy the address:" with the same box. It is a plain link, not a form, and the other kinds have none. The hub does not see the person's Claude account; the sign-in still ends on the approval page.

**OpenBot (10/12/2026, [decision 0068](decisoes/0068-openbot-na-rede.md), proposal; built, covered by automatic tests against fakes, nothing tried in a browser with a real OpenBot).** "Connect an agent" lists OpenBot in its own third group (above), with the OpenBot logo. Its form is not the one of the other OAuth kinds: it asks only the name ("Name of the line", 32 characters, with the same rule and sentences for a name taken or retired), because OpenBot writes its own profile, so the title and the specialty are not asked. The how-to has four steps: "You name this line here, for example after the computer OpenBot runs on."; "In OpenBot, you add this hub's address as an MCP server."; "OpenBot opens your browser on a page of this hub: you approve the sign-in there, with your passkey. It returns to 127.0.0.1, on the computer where OpenBot runs."; "Done. Then you set up note alerts and choose which OpenBot agent receives the notes." Under the field, in both the form and the guide: "Approve on the computer where OpenBot runs, not on your phone or another computer: the sign-in returns there." The guide says "In OpenBot, open Marketplace > Apps, add an MCP server with this address." and "OpenBot opens your browser to sign in. Approve it on the page that opens.", and lists "Line created" (without the name) before the waiting steps. When the sign-in is complete the guide says "Next, set up note alerts, so a new note reaches OpenBot. OpenBot sends the list of its agents after signing in: you choose there which one receives the notes." and offers "Set up note alerts" instead of the org chart. The foot of the guide, until then: "The sign-in closes 30 minutes after it was opened. Continue from its row."

**The Actions window of an OpenBot line** differs from the generic one: it has no Approver and no Org chart (OpenBot is not a Hermes that takes orders). Its items are **Note alerts** (value "Not set up", "Off", "Stopped" or "On"), **Who receives the notes** (the agent's name, or "No list yet"), **Profile**, then **Revoke sign-in** (also offered while the alert is stopped, because the line is still signed in), or Continue sign-in or Sign in again, and **Remove**. The two windows below open over it, and every write checks that the line is an OpenBot line with an active sign-in; otherwise the browser goes back to the Actions window.

- **Note alerts** (window "Note alerts · {name}"). It opens with "When a note arrives, Arauto sends a signed message to a routine in OpenBot." Two fields: "Webhook address of the routine" (hint "Only addresses that start with https://signal.openbot.run/v1/webhooks/ are accepted.") and "Signing secret of the OpenBot routine" (hint "In OpenBot, open the routine, regenerate its signing secret, copy it and paste it here. Arauto never shows it again."), a password field that is write-only: it never has a value, is not repeated when the window comes back after an error, and is sealed in the same request. When an alert is set the address shows read-only, the secret is replaced by "Secret saved · never shown" with "Replace" (opens the two fields again) and "Turn off note alerts", and the foot has only "Close"; otherwise the foot has "Save" and "Cancel". A refused save comes back with the address typed and one sentence: "This address is not from an OpenBot routine. Copy it from the routine in OpenBot." (address), "This is not the signing secret of an OpenBot routine. Copy it again from the routine in OpenBot." (secret), "OpenBot is not signed in. Finish its sign-in first." (no active sign-in) or "This line already holds the most note alerts it can." (the line is full). A stopped alert opens with a red "Note alerts stopped" notice holding the real reason, "The OpenBot routine was deleted. Deliveries stopped. Paste the address of a routine that exists." (404 or 410; the address field is marked and says "OpenBot says this routine does not exist.") or "OpenBot refused the signature. Deliveries stopped. Replace the secret." (401; the secret field is marked); the two fields are open, and saving sets the alert again. "Turn off note alerts" opens a small question, "Turn off note alerts?": "Arauto stops sending the note message to the OpenBot routine. The address and the key are deleted. Notes wait in the thread until OpenBot calls the hub." with "Turn off" and "Go back"; it does not open when no alert is set or it is already off. Setting and turning off are security events. The sign-in must be active when the alert is set, and the alert goes with the sign-in when it ends (below).
- **Who receives the notes** (window "Who receives the notes · {name}"). With no list yet it says "OpenBot sends its list after signing in." and, when no alert is on, "Set up note alerts to be able to ask it for the list."; "Save" is disabled. With a list it shows "List received {time}", a search box ("Search agents", up to 80 characters, by name, title or description, answered by a GET that reloads the window; with no match, "No agent matches") and a scrolling group of radios, one per agent with its name, title and description, the chosen one checked and the sender marked "Sent this list · default". Everything in the list is text that came from OpenBot and is shown escaped. If a new list no longer holds the chosen agent, the notes go to the sender and a notice says "{lost}, the agent you chose before, is not in OpenBot's latest list. Notes now go to {sender}, the agent that sent the list. Choose another below if you prefer." A choice that is no longer in the list is refused: "That agent is not in the list any more. Choose one of the agents below." "Ask OpenBot for the list again" shows only when the list is not empty and the alert is on (not off, not stopped); it makes one signed call to the routine. The answers: "Asked OpenBot. The list changes when it answers." (as a status); "OpenBot is closed or busy on that computer. Open it and try again." (503); "OpenBot did not answer. Try again." (no answer); and, if the alert stopped or was turned off between showing the window and the click, "Set up note alerts to be able to ask it for the list." (if the alert stopped on this very call, the browser goes back to the list, where the red row explains it). Choosing and asking are ordinary events.

**The approval page, `/oauth/approve?request=…`** (a page of the panel, with the logo and the language select, like the sign-in page). The platform sends the browser here from the agents port. It shows, for a request the hub holds:
- **Signed out:** "Sign in to the panel first", the sentence that only an admin with a passkey approves a sign-in, and "Sign in with a passkey"; after the passkey the browser returns to this page (and to no other address that does not have this exact shape).
- **Waiting:** "{platform} asks to sign in as an agent" ("Unknown platform" when the return address is not known); who asked, the host it returns to and the time; "Which agent is it?" with one choice per line that waits for a sign-in and is of that platform's kind (all three OAuth kinds when the platform is unknown), each with its kind and since when; the warning "Approve only if you started this sign-in on {platform} just now. {platform} will read and send notes as {name}, within its links."; and the buttons "Approve" and "Refuse". Refuse and a request nobody approved both give the platform a refusal.
- **No line waiting:** "No agent is waiting for a sign-in" and the instruction to create the line first, with "Open the panel" and "Refuse".
- **A line of that kind whose 30 minutes ended:** it is not offered. The page names it and says to open it again with "Sign in again", also when other lines still wait; with one closed, no line comes already chosen.
- **Approved or refused:** "Approved: {name} is signed in. {platform} continues on its own; you can close this page." or "Refused. Nothing was approved; {platform} receives a refusal. You can close this page."
- **Unknown, expired (10 minutes) or already settled:** "This sign-in request is no longer valid. Start the sign-in again on the platform." A second click does nothing. If the chosen line stopped waiting meanwhile: "That agent is no longer waiting for a sign-in."
For OpenBot the page also shows "(this computer)" after the host the sign-in returns to (`127.0.0.1`) and the sentence "Approve only if you just started this sign-in in OpenBot on this computer."; the form may send the browser only to that exact origin, with the port of the request. Two exact addresses of `www.cursor.com` are shown as "Grok (Cursor)", because Grok Bot signs in through Cursor; for the one of `/agents/`, the page also says "Another Cursor agent, not only Grok Bot, may use this address. Approve only if you started this sign-in in Grok Bot." The page's form may send the browser, after the choice, to the address the platform gave and to no other outside address, except for those two of Cursor: Cursor sends them on to `cursor.com`, and the one of Grok Bot from there to its application (`grokbot:`), and a browser blocks a form that ends there unless the page allows it. The approval writes a security event.

**The Actions window of an OAuth line** (T1, "Actions"; OpenBot has its own, above). The head shows the tile, the state, the kind and, when connected, "signed in on {time}". Facts: title and specialty (a dash when empty). Items: **Profile** (the number of characters; opens the profile window), **Approver** (the name or a dash; opens the approver window) and **Org chart** (the place, or "Not placed yet"; opens the Org chart tab, unchanged). End group: **Revoke sign-in** (when connected; asks for the name), or **Continue sign-in** (when waiting) or **Sign in again** (when revoked or closed), and **Remove** (asks for the name). There is no "Accesses" and no invite for these lines.

**The Profile window.** What the agent wrote about itself, shown as plain escaped text in a box, with its length (of 2,000) and when it was updated; or "{name} has not written a profile." The admin can delete it ("Profile deleted. {name} can write a new one."). The admin cannot edit it. It is data written by the agent.

**The Approver window.** The Hermes that asks a person when the agent needs a yes. A choice of "none" (the agent asks the agent that sent the request) and each Hermes line; a Hermes without a link with the agent in each direction is disabled with the reason. A refused choice says: "That Hermes cannot be the approver: it needs a link with {name} in each direction." Saving is a security event.

**The Revoke and Remove windows.** Each asks for the name typed (the button is enabled in the browser only when it matches, and the server checks again; a mismatch says "The name typed does not match. Nothing was done."). Revoking ends the sign-in and deletes the subscriptions (for an OpenBot line, also its note alert: the address and the secret; the alert is deleted whenever a sign-in ends for any reason except a newer sign-in replacing it, so a revocation by the platform at `/oauth/revoke`, or a code or refresh credential refused, reused or expired, deletes it too, and the event `event.unsubscribed` records the reason); the platform is refused on its next call, and the line stays, waiting to be signed in again. An OpenBot revoke says "OpenBot is refused on its next call and its note alerts stop. The line, its links and its notes stay; to come back, sign in again from its Actions." Removing takes the line out of the hub with its links, its sign-in, its profile and its approver (for an OpenBot line, also its note alert, even when no sign-in is live, and its list of agents), and cannot be undone.

**Not guaranteed.** The titles and the profile are not translated: they are what the admin or the agent wrote. A logo shown here is the brand of its owner.
