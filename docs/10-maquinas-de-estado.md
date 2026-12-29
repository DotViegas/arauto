# 10 — State machines

**Status: proposal.** The states of each thing, who changes each one and the deadlines. The numbers
are starting points, to be calibrated in the prototype.

## Summary

```
INVITE      issued -> used | expired | cancelled
DEVICE      pending -> approved -> active
            exits: denied, expired, quarantined, suspended, replaced, revoked
NUMBER      unpaired -> pairing -> connected <-> reconnecting
            detours: disconnected, number swapped, failed, removed
  (17/12/2026) DOWN INCIDENT  open -> alerted -> working again -> closed     (numbers and engine, section 4)
NOTICE      pending -> sent -> confirmed
            exits: expired, discarded
  (10/12/2026) SIGN-IN REQUEST  held -> approved | refused | expired            (in memory, section 12)
  (10/12/2026) GRANT   coded -> active -> ended                              (platform agents, section 12)
  (10/12/2026) EVENT NOTICE  pending -> leased -> done | expired          (platform agents, section 13)
  (10/12/2026) NOTE ALERT (OpenBot)  not set -> on -> stopped | off          (section 14)
  (10/12/2026) ORCHESTRATOR (OpenBot)  sender -> chosen -> lost -> sender    (section 14)
SETUP STEP  pending -> observed_ok | observed_failed | ticked      (official engine)
SILENCE     not silent -> silent -> ended                            (connector, approved replies mode)
```

Every deadline uses only the clock of the hub.

## 1. Invite

| From | To | Who triggers it |
|---|---|---|
| (nothing) | **issued** | The admin clicks "Connect Hermes" or "Reconnect". |
| issued | **used** | First valid enrollment. |
| issued | **expired** | 15 minutes with no enrollment. The hub deletes the digest of the invite. |
| issued | **cancelled** | The admin cancels, generates another invite for the same Hermes or revokes the Hermes; or the hub enters restored mode. |

- A Hermes has at most one issued invite at a time.
- Final states stay recorded. An invite never becomes valid again.
- In the hub, the digest is also deleted when the invite is cancelled, and not only when it expires
  ([14](14-protocolo-do-canal.md), section 12). An expired invite that an enrollment finds is
  closed right there.
- **The instruction page of the invite** ([14](14-protocolo-do-canal.md), section 1; proposal, not tried
  on a real Hermes) serves while the invite is **issued** and not expired, or **used** and its device
  is **pending** before the verification deadline. It stops, and its digest is erased in the same
  write, when the invite is cancelled or expires, and when the request is approved, denied, expires
  or is closed. A new invite for the same Hermes does either of those to the old one. Reading the
  page never changes a state.
- A used invite, presented by **another identity** while the request is pending: refusal and an
  **alert** in the panel.
- In any other case of an invite that is not valid: refusal and only a record in the audit. **It
  never brings down a connected Hermes.**

## 2. Device

| From | To | Who triggers it |
|---|---|---|
| (nothing) | **pending** | Valid enrollment ([04](04-seguranca-conexao.md), C3). |
| pending | **approved** | The admin types the right verification code. |
| pending | **denied** | Five wrong codes; the sixth enrollment; the admin denies, generates another invite for the same Hermes or revokes the Hermes; the device itself gives up (`leave`); or two waiting connections with the same identity. |
| pending | **expired** | 10 minutes with no code, counted from the first enrollment; or the hub enters restored mode. |
| approved | **active** | The first credential was confirmed. |
| approved | **expired** | 24 hours without confirming the first credential; or the hub enters restored mode. |
| approved, active | **quarantined** | The hub no longer trusts the credential: reuse, double connection or unreadable credential; or the admin does not recognize the last use of an active device when approving a reconnect. |
| active | **suspended** | The hub entered restored mode ([04](04-seguranca-conexao.md), C11). |
| active | **expired** | 30 days without connecting ([decisoes/0021](decisoes/0021-prazo-de-inatividade.md)). |
| active, suspended, quarantined | **replaced** | A new device of the same Hermes had its first credential confirmed (Reconnect). |
| approved, active, suspended, quarantined | **revoked** | The admin revokes the Hermes or deletes it; the admin generates another invite and the device did not have a confirmed credential yet; or the device itself asks for its closing (`leave`, or when it is swapped for another on the same machine). A closing asked by the device generates an alert. |

- A Hermes has at most one device in use (the one that has already confirmed a credential: active,
  suspended or in quarantine) and one request in progress (the one that has not confirmed yet:
  pending or approved, even if it went to quarantine).
- Denied, expired, replaced and revoked are final. The line stays, as a record: if the same
  identity tries to come back, the hub recognizes it and answers its situation.
- Out of quarantine and out of suspended there is only Reconnect (it becomes replaced) or Revoke.
  There is no "release" and no "reactivate".
- "Incompatible" is not a state of the device. It is a label computed from the version of the
  connector recorded at the last accepted connection.

In the hub, on 11/11/2026:

- **An expired deadline applies at once.** Whoever finds an expired deadline before the sweep
  applies it there: the enrollment, the approval and the two writes of the swap. Those of the swap
  also apply the 30 days of inactivity.
- **Denying** through the admin command only applies to a pending request. An approved one with no
  credential leaves by revoke or by a new invite.
- **Deleting a Hermes** closes everything that is its own, like a revoke, and removes its links
  ([13](13-conversa-entre-hermes.md), section 7).
- **Expired with no reason that explains it** answers AR-507, the only code that never leads the
  connector to discard anything.

## 3. Hermes: what the screen shows

The label of the line is computed from the device and the channel.

| Label | When |
|---|---|
| No device | The line exists, with no issued invite and no live device. |
| Waiting for the Hermes | There is an issued invite. |
| Waiting for your code | There is a pending device. |
| Approved, waiting for the connector | Device approved, still without the first credential confirmed. |
| Connected | Active device with an open channel session. |
| Disconnected for X | Active device with no channel session. |
| Incompatible | The connector is below the minimum version. |
| In quarantine | The hub no longer trusts the credential. |
| Suspended | The hub came back from a backup. This Hermes needs to be reconnected. |
| Revoked | The line was connected before, and its last device was closed by the admin. The line offers Reconnect. |
| Left | The line was connected before, and its last device was closed at its own request. The line offers Reconnect. |
| Expired | The line was connected before, and its last device expired for inactivity. The line offers Reconnect. |

**Proposal, 19/11/2026 (decision 0053, built, tested without a real Hermes).** "Revoked", "Left" and
"Expired" are labels of a line with no device in use, no request in progress and no live invite,
whose newest closed device (not a replaced one, and not one closed by a newer invite) confirmed a
credential and is newer than the device in use, if there was one. A line that never connected says
"No device". All three have the neutral tone and are not counted in the line of counters. In the
connector column of a line with an active device the panel adds a mark, never a state: "Restart
pending" (the program that enrolled is a served one, but what runs is not; or the enrollment was
made on the current protocol and the connection still speaks an older one: in both cases the
gateway has not restarted since `join`), and the number of a connector that is older than what the hub serves in
the colour of waiting ("Outdated" is a mark on the connector, not a state of the line; the counter
line adds "Outdated: {n}" only when it is above zero).

The accesses belong to the line of the Hermes and apply to the active device. Changing devices does
not touch them. With the device in any other state, every call is denied.

The label of the device expired by inactivity is "Expired" since decision 0053 (19/11/2026); it was
"No device" before ([decisoes/0021](decisoes/0021-prazo-de-inatividade.md)).

## 4. Number

| From | To | Who triggers it |
|---|---|---|
| (nothing) | **unpaired** | The admin adds the number. |
| unpaired, disconnected, failed | **pairing** | The admin asks for the pairing code or the QR. From failed (17/12/2026, [decision 0069](decisoes/0069-aviso-de-numero-fora-do-ar.md), proposal), the hub stops the engine session first, so the pairing starts over. |
| pairing | **connected** | The phone confirmed, and the paired number is the expected one. |
| pairing | **number swapped** | The phone confirmed, but the paired number is another one. |
| pairing | **unpaired** | The pairing code or the QR expired unused, or the admin cancelled it in the panel. |
| connected | **reconnecting** | The engine lost the connection with WhatsApp. |
| reconnecting | **connected** | The connection came back. |
| connected, reconnecting | **disconnected** | Someone removed the linked device, on the phone, or the admin disconnected through the panel. |
| number swapped | **connected** | The admin confirms the new number. |
| number swapped | **unpaired** | The admin undoes the pairing. |
| failed | **disconnected** | The engine asks for a QR or a passkey: WhatsApp no longer takes the stored link, and the number needs a new pairing (17/12/2026, decision 0069, proposal). |
| connected, reconnecting | **failed** | The engine reported an error in the engine session. |
| failed | **reconnecting** | The admin restarts the engine session. |
| failed | **connected** | The engine reports the session working again by itself, on the expected telephone. |
| any | **removed** | The admin removes the number. |

**Down and its alert** (17/12/2026, [decision 0069](decisoes/0069-aviso-de-numero-fora-do-ar.md), proposal; built and tested against a fake engine, not tried on a real number). These are marks beside the state, not states:

- A number is **down** while it is failed, reconnecting, number swapped, restricted, keys refused, payment problem, not registered, or disconnected without the admin asking. The database keeps since when (`down_since`) across the states it passes through, and clears it when it leaves them. A disconnection the admin asked for is marked as such and is not down.
- A number the hub has as connected is also down while the supervision reads its engine session as stopped (`engine_stopped_since`). An engine is down while it does not answer the supervision (`silent_since`).
- Every minute, the watch of the hub turns these marks into **incidents**:

| From | To | Who triggers it |
|---|---|---|
| (nothing) | **open** | The number or the engine is down. The incident starts when it went down. |
| open | **alerted** | It stays down for 10 minutes: one alert in the panel and one note from the hub. Once per incident. |
| open | **closed** | It works again, is paired again, or the admin disconnects or removes it, before the alert. Nothing is said. |
| alerted | **working again** | The number is connected, or the engine answers. |
| working again | **alerted** | It goes down again within two minutes: the same incident, no new alert. |
| working again | **closed** | Two minutes working: one alert and one note say it is back, and the alert of the incident leaves the panel. |
| alerted | **closed** | The number is removed. Nothing is said. |

- A number being paired again, disconnected by the admin or left unpaired after an alert stays **alerted** until it connects or is removed.
- When the number already has an unseen alert of its own (number swapped, or a refusal of Meta), the panel shows that one, and only the note goes out.

- In **number swapped** the accesses stay stopped until the admin decides.
- The end of the pairing of one number never ends the pairing of another: each end names its number and its deadline (proposal, decision 0044).
- **Unknown state** is not a state of the number: it is what the screen shows when the engine does
  not answer.
- The hub checks the configuration of each engine session at startup and every 5 minutes. If it
  finds something different from what is expected (for example, an event destination that is not
  the hub), it corrects it and alerts.

- **The role of a number** is not a state of the number but a second mark, written only by an admin (01/12/2026, [decision 0058](decisoes/0058-numeros-que-recebem-ordens.md), proposal; fact, code, tested against a fake engine, not tried on a real Hermes). Orders alone was tried on 01/12/2026, in real use, on one real Hermes and a real WhatsApp; both uses and the steps were tested only against fakes. Change of 01/12/2026 (proposal; built, tested against fakes, not tried on a real Hermes): the role has a third value, public service and orders.

| From | To | Who triggers it |
|---|---|---|
| (nothing) | **public** | The number is added, or exists when migration 0029 runs: the default. |
| public | **orders** | The admin sets the role in the panel or with `arauto-hub admin number role`, on a number of WAHA, with a Hermes that has read, send and be woken there and no other Hermes with an access, and with at most 16 telephones. Refused with R1 on an official number and with the sentences of the window otherwise; nothing is written. |
| orders | **orders** | The admin changes the Hermes or the list: the same checks. |
| orders | **public** | The admin sets it back. The list and the Hermes of the number are cleared in the same write. |
| orders | (stays **orders**, no Hermes) | The Hermes of the number is removed. The number orders nothing until the admin chooses a Hermes or sets it back to public; it never becomes public by itself. |
| any | **removed** | The admin removes the number: its list goes with it. |

- A role write and a move of the same number to the official engine never run at the same time (they take the same lock), and the move refuses a number whose role is `orders` (R2) before Meta is called.
- A restored hub refuses role and list writes until the restoration is resolved ([decision 0029](decisoes/0029-hub-restaurado-todos-reconectam.md)).

## 5. Notice

| From | To | Who triggers it |
|---|---|---|
| (nothing) | **pending** | A message arrived in a chat in which the Hermes may be woken, or a note from a peer that wakes it ([13](13-conversa-entre-hermes.md)). |
| pending | **sent** | The hub delivered it to the connector. |
| sent | **confirmed** | The connector confirmed after Hermes's local API accepted. |
| sent | **pending** | The connector did not confirm in time, or answered that it failed or that it reached its ceiling; the hub tries again. |
| sent | **pending** (24/11/2026, [decision 0054](decisoes/0054-uma-sessao-do-hermes-por-contato.md), proposal, being built) | The hub could not compute the key of the Hermes session because the engine failed (the question of the telephone of a hidden identifier). The lease is released and the notice goes back to pending **without counting a try** against the Hermes. After 5 consecutive engine errors for that notice, the hub uses the hidden key (`arauto-wh1-`) and sends it. A short failure of the engine therefore does not split a conversation. Change of 01/12/2026 (proposal; built, tested against fakes, not tried on a real Hermes): the same return holds for a number with both uses and for a chat of a record of 0051; after the fifth failure the telephone is unknown and the notice is data. |
| pending, sent | **expired** | 24 hours in the queue, or the queue of the Hermes went past 1,000 and this was the oldest. |
| pending, sent | **discarded** | The access or the link left before the confirmation, or the connector refused the notice for being out of format. For a WhatsApp notice (16/11/2026, [decision 0049](decisoes/0049-acordar-pelo-whatsapp-so-pelo-verbo.md)): the verb "be woken" is gone, on the access or on the line of the chat, or the number is not connected. Nothing about a switch of the Hermes discards it any more. |
| pending, sent | **discarded** (01/12/2026, [decision 0058](decisoes/0058-numeros-que-recebem-ordens.md), proposal, built) | On an order number, when the notice is judged at delivery: the number is no longer on WAHA or no longer takes orders, the notice is not for the number's Hermes, the telephone of the chat is not on the list (or is a hidden identifier the engine does not answer), or the Hermes lost read, send or be woken. Each writes `whatsapp.order_refused` with its reason and no telephone. A notice that leaves carries `order: true` and the `wc1` key. Change of 01/12/2026 (proposal; built, tested against fakes, not tried on a real Hermes): also, for the Hermes of a record of [0051](decisoes/0051-quem-da-ordens-a-um-hermes-no-whatsapp.md), a notice of the chat of that record; on a number with both uses, a listed telephone whose Hermes lacks read, send or be woken (an unlisted or unknown one is data); on both roles, a notice with a message a Hermes sent, or from a number of the hub within two minutes of being listed; and, on a number with a role that takes orders, a chat whose identifiers may be of different people is not an order. A message that a number showing steps sends to a listed number of the hub is discarded there. All is judged on one reading after the last answer of the engine. |
| pending | **pending** (01/12/2026, decision 0058) | The channel of the Hermes agreed a protocol below 5 and the notice is an order: it is not sent, not even as a data notice. It waits until the Hermes reconnects with a newer connector or the notice expires (24 hours); the panel shows the hint S3 and the event reason is `old_connector`. Change of 01/12/2026 (proposal; built, tested against fakes, not tried on a real Hermes): on a number with both uses the listed notice is **held** (`held`, retried after 10 minutes or on reconnect, with its expiry kept), never sent as data. |

- Delivery is at least once. The connector discards a repeated notice by its identifier.
- There is only one pending notice per target (the chat, or the sender Hermes): what arrives later
  adds to the count. After a delivered notice, the next one for the same target only leaves in 10
  seconds.
- A message sent by the number itself wakes no one.
- On an order number there is no wake for a message that is not an order: intake creates a notice only for the number's Hermes and for a contact chat (a group makes none and is audited at intake with the reason `group`, once an hour per Hermes, number and chat, with no notice created), and the delivery judges the rest ([08](08-permissoes.md), section 4). Change of 01/12/2026 (proposal; built, tested against fakes, not tried on a real Hermes): this holds for the role `orders`; with both uses, what is not an order wakes as data.

## 6. Connection and channel session

A channel connection starts at the handshake. The **channel session** starts when the swap of the
credential is confirmed ([04](04-seguranca-conexao.md), C7). Before that the connection only serves
for the waiting of the request or for the swap itself. The short connections of `join` and of
`leave` are not channel connections ([04](04-seguranca-conexao.md), C9).

| Reason for the end | What the connector does |
|---|---|
| Network drop, or missing heartbeat | Reconnects at once. If the attempt fails, it opens another, with a growing and random wait, from 1 to 60 seconds. |
| Taken for dead (the hub accepted another connection in its place; AR-208) | Reconnects at once. If someone took its place, that is where it shows. |
| The hub is stopping or out of resources (AR-205) | Reconnects after a random wait. |
| Attempt swapped for a newer one of the same device (AR-206) | Waits from 5 to 15 seconds, drawn at random, and tries again. |
| Protocol error or limit (AR-204) | Reconnects with a growing wait and does not repeat the same message. |
| The "saved" of the 24-hour swap did not arrive in 60 seconds | Reconnects and presents the credential it has. |
| Device replaced (AR-503) | Starts using the folder of the new device. If it has no new folder, it stops using the channel and shows the error. |
| Request denied or expired | If the folder of that request has no credential yet, it discards the folder and, if there is no other device, removes the registration. If it has one, it discards nothing and shows the error. |
| Incompatible | Stops using the channel and shows the version error in every tool. |
| Quarantine, suspended | Stops using the channel and shows the error. It deletes nothing. |
| Revoked | Stops using the channel and shows AR-502. It deletes nothing. |
| The hub does not recognize the device (AR-504) | Stops using the channel and shows the error. It deletes nothing. |
| Expired by inactivity (AR-507) | Stops using the channel and shows the error. It deletes nothing. |

"Stopping using the channel" does not end the connector: it keeps answering Hermes, with the error,
and keeps serving `join` and `leave` through the local socket.

## 7. Deadlines and limits

| Item | Value |
|---|---|
| Validity of the invite | 15 minutes |
| Deadline to type the verification code | 10 minutes from the first enrollment |
| Code attempts | 5 |
| Enrollments per request | 5 |
| Approved without confirming the first credential | 24 hours |
| Channel heartbeat | Every 30 seconds; 90 seconds with no answer end the connection |
| Check of whoever presents a credential | 5 seconds |
| Test of the old connection in a double connection | 3 seconds |
| Connection that has not become a session yet, apart from the waiting of the request | 90 seconds |
| Credential swap inside the session | Every 24 hours |
| Deadline of the "saved", in any swap | 60 seconds |
| Connections without confirming the swap that generate an alert | 3 in 24 hours |
| Notice queue per Hermes | 24 hours or 1,000 notices |
| Interval between notices of the same target | 10 seconds |
| Wake ceiling of the connector | 30 per minute and 300 per hour |
| Sweep of the hub: connected devices and queues | Every 2 seconds, through a set of database connections only for it |
| A frame that does not leave the hub | 30 seconds close the connection |
| Orderly stop of the hub | Up to 8 seconds for the calls in progress, and 2 more for the last `closing` |
| Check of the engine configuration | Every 5 minutes |
| Revocation: time until the channel drops | Under 5 seconds |
| Inactivity that requires reconnecting | 30 days |
| Send ceiling per Hermes and per number | 20 per minute |
| Step messages of order runs (01/12/2026, proposal) | At most 10 of the 20 places in any 60 seconds |
| Edits of step messages | 1 each 3 seconds per message; 20 in any 60 seconds per Hermes and number |
| Order notices a channel session remembers for their steps | 64, for up to 60 minutes |
| Runs a connector follows at once | 8, each for up to 60 minutes |

The limits of the channel, per phase and per origin, are in [14-protocolo-do-canal.md](14-protocolo-do-canal.md),
section 4. The note ceilings, in [13-conversa-entre-hermes.md](13-conversa-entre-hermes.md), section 6. The
retention periods, in [15-mvp.md](15-mvp.md), section 2. To be defined: the default retention period of
the message archive.

## 8. Step of the guided setup (official engine)

**Proposal, built on 28/11/2026, covered by tests against a fake Meta, not tried on a real Meta account** ([decision 0057](decisoes/0057-a-api-oficial-do-whatsapp-como-segundo-motor.md), [07](07-telas.md) T10). One row per step that was ever checked or ticked, in the table `meta_setup_step` ([06](06-modelo-de-dados.md), section 4). The 14 steps are: portfolio, app, app secret, access key, account, phone number, template key, webhook, app subscribed, signed event, payment, display name, app live, business verification.

| From | To | Who triggers it |
|---|---|---|
| (no row) | **pending** | The first check or tick of the step, when the check could not be made (a value of an earlier step is missing, or Meta did not answer). |
| pending, observed failed, ticked | **observed ok** | A check of the admin saw the step done. A check replaces a tick: what the hub saw wins. |
| pending, observed ok, ticked | **observed failed** | A check saw it not done, or wrong (for example, a key Meta revoked turns an observed step back). |
| (no row), pending | **ticked** | The admin says it is done. Only for a step the hub cannot observe (the separate key for templates, the payment method, the app in Live mode), and for a step Meta may not show to the hub (the business portfolio, the display name, the business verification), only while the hub saw nothing of it. |
| observed ok | **no row** | The value the step depended on changed: a new ID deletes the steps observed with the old one, and a new key or app secret clears the proofs it gave. |

- A step counts as done when it is observed ok or ticked. The guide opens at the first step in its fixed order that is not done, and a later check can turn an observed step back to failed.
- Only a check the admin asks for, a tick or a changed value changes a step: opening the guide, or reloading it, never asks Meta (a read changes nothing).
- Each row keeps the step, the state, the name of a fixed sentence of the program (never a text of Meta), the time of the check, and who ticked it and when. No key, secret, verify value, PIN or code.
- The verify value has its own small life, not a step: **made** (the hub draws it, shows it once, keeps only a digest, valid 15 minutes) -> **spent** (the first correct verify call from Meta) or **expired** (15 minutes; it is replaced by making another). Outside its time every verify call gets the same empty answer and changes nothing.
- **Per account** (05/12/2026, [decision 0061](decisoes/0061-mais-de-uma-conta-oficial.md), proposal, built, tested against a fake Meta, not tried on a real Meta account): the rows of this table belong to an engine, so each official account has its own steps, its own verify value and its own progress. Another account starts at its first step.
- **The stage Number.** After the setup (missions 1 to 13), mission 14 is a choice between two ways: a new number (missions 14 to 17, 17 in all) and the move of a WAHA number (14 to 18, 18 in all). The count is 17 until the move is leaned to, and 18 after. Reaching a mission is checked again on every request: no mission past 14 without the setup done and the facts it carries (the alias, the number added, the time of the move). **Where each way's state lives:** in the address of the page, not in the database, until the number row is written (at mission 15 or 16 of a new number, at mission 17 of the move); an address cannot skip a mission.
- The states of an official **number** are in section 9.

## 9. Official number (29/11/2026)

**Proposal, built, covered by tests against a fake Meta, not tried on a real Meta account** ([decision 0057](decisoes/0057-a-api-oficial-do-whatsapp-como-segundo-motor.md)). An official number is a number whose engine is of the kind `meta_cloud`. `pairing` and `reconnecting` do not exist for it: Meta keeps no session that drops. Besides `connected` and `removed` it has four states, all set by what Meta answers:

| From | To | Who triggers it |
|---|---|---|
| connected | **restricted** | Meta refused a call with 131048, 368 or 131031 (the number or its account is restricted), a failed delivery status carried one of them, or the supervision read the number's status as restricted, flagged or banned. AR-722 to the Hermes. |
| connected | **keys refused** | Meta refused a call with 190, 200 or 10: the keys expired, were revoked or lack a permission. AR-702. |
| connected | **payment problem** | Meta refused a send with 131042. AR-702. |
| connected | **not registered** | Meta refused a call with 133010. AR-702. |
| any of the four | **connected** | The supervision, every 5 minutes, read the number well (Cloud API registered, and the keys accepted). After a restriction or a payment problem met by a send, the supervision waits 1 hour before it can bring the number back. |
| any | **removed** | The admin removes the number. |

- **One alert on entering a state** (`official_restricted`, `official_keys_refused`, `official_payment_problem`, `official_not_registered`), with the number and the AR word in its details, and none while an unseen alert of that kind about that number exists.
- **The same refusal is applied in three places:** on the call of a tool, on a failed delivery status (in the write that records the event) and in the supervision. A refusal the supervision meets that names none of the four changes no state (it is only logged).
- **Two more alerts that are not states** (29/11/2026): `official_quality_dropped` (the quality goes from green to yellow or red, or from yellow to red; once per change, with the number and the quality) and `official_template_paused` (a cached template becomes paused or disabled; once per change, with the template's name, language and state).
- **The move** is not a state: it is one audited write that gives the number row to the official engine and keeps its alias, accesses and chat lines; in the same write it ends the WhatsApp command chats of the Hermes whose record names the number ([07](07-telas.md), T10). It happens after Meta registered the number, so a refusal by Meta moves nothing ([07](07-telas.md), T10, mission 17).
- **Not guaranteed.** The codes and what each one means were read in Meta's documentation, not seen on a real account ([meta-cloud-fatos](../referencia/meta-cloud-fatos.md), section 8). The state a number has in the hub can lag Meta's by up to the 5 minutes of the supervision.

## 10. Official account: the labels (05/12/2026)

**Proposal, built, covered by tests against a fake Meta, not tried on a real Meta account** ([decision 0061](decisoes/0061-mais-de-uma-conta-oficial.md)). An official account has no stored state: three labels are computed each time they are shown.

| Label | When |
|---|---|
| **Keys refused** | A live number of the account is in the state `keys refused` (section 9), or the step `access_key` was observed failed. |
| **Ready** | Not the one above, and the guide resumes at the choice of the number: missions 1 to 13 are done, a template Meta approved included. |
| **Setting up** | Otherwise, with the mission where the guide resumes. |

- The command and the panel say "ready" by the same rule: the steps are done and a template Meta approved is in the cache.
- **The alert "keys refused" of an account** is raised once, while unseen, by the setup check or the supervision when Meta refuses the keys of that account.

## 11. Silence of a chat in the connector (05/12/2026)

**Proposal, built, covered by tests against a fake hub and a fake Hermes, not tried on a real Hermes** ([decision 0060](decisoes/0060-modo-de-respostas-aprovadas.md); the file in [11](11-conector.md), section 2). The state lives in the connector, in `silence.json`, one entry for each chat: the chat identifier, when the silence started and when the chat last had a message. It exists only in the approved replies mode.

| From | To | Who triggers it |
|---|---|---|
| not silent | **silent** | A hand-over after its reply went out, or the goodbye reply sent without error. The end is `silence_days` after now. |
| silent | **silent**, later end | A notice of that chat of the file's number arrives: it is swallowed, confirmed to the hub as handled, and the end moves to `silence_days` after it. |
| silent | **ended** | Now is past the end. The entry is dropped on the next write. |
| silent | **not silent** | Only by editing the file by hand, or `leave`, which erases it. |

- A send to a silent chat is refused with AR-705. The dedupe of notices comes before the silence.
- Writes go one at a time in a process and the file is read again at each use, so a new leader sees what the old one wrote.
- **Fails closed.** A file that is corrupt or cannot be read refuses every approved reply and hand-over (AR-701), and `arauto_status` says so. A notice of the file's number is then not swallowed.
- **Cap.** At most 10,000 chats, after the ended ones are dropped; above it, a call that would start a silence is refused (AR-709) before anything is sent.
- **Not guaranteed.** Whoever can write in the connector's folder can end a silence; a notice swallowed during a silence is lost for the Hermes.

## 12. Agents of other platforms: sign-in request and grant (10/12/2026)

**Proposal, built, covered by tests against fakes, not tried on a real platform agent** ([decision 0062](decisoes/0062-agentes-de-outra-plataforma.md)). The live tests of 08/12/2026 ran against a throwaway test plugin, not this code. Times use the clock of the hub.

**The line.** Besides the labels of section 3, a line of kind Dot, Grok Bot or Claude Duet has these, shown in the list ([07](07-telas.md), T11): "Waiting for sign-in" (no live grant; the admin opened the sign-in, `signin_open_at`, less than 30 minutes ago), "Sign-in closed" (the 30 minutes ended with nobody signed in), "Connected" (an active grant) and "Sign-in revoked" (the last grant ended by revoke). It has no device and no channel session, so none of the sections 1, 2 and 6 apply to it.

**The sign-in request** is the authorization request of the platform. It lives only in the memory of the hub, so a restart forgets it and the platform starts again.

| From | To | Who triggers it |
|---|---|---|
| (nothing) | **held** | `GET /oauth/authorize` with every parameter valid (S256 challenge, a redirect address that matches the client, `response_type=code`). Up to 1,024 at once; 10 minutes. |
| held | **approved** | A panel session with a passkey presses "Approve" on `/oauth/approve` for a line of the right kind that waits for a sign-in. The grant is made (below) and the browser returns to the platform with a code and `iss`. |
| held | **refused** | "Refuse", or "Approve" with no line to approve. The browser returns with `access_denied`. |
| held | **expired** | 10 minutes. The page says it is no longer valid. |

A request is single use: a second answer to the same request does nothing.

**The grant** (`oauth_grant`). At most one live (`coded` or `active`) grant per line.

| From | To | Who triggers it |
|---|---|---|
| (nothing) | **coded** | Approval. The code (60 seconds, single use) is kept as a digest. A grant that was live before for the line is ended as `replaced` in the same write. |
| coded | **active** | `POST /oauth/token` with the code and the right verifier. The pair of credentials is made. |
| coded | **ended** | `code_expired` (the code is good for 60 seconds; the sweep ends the grant a minute after that); `code_refused` (a wrong verifier or client); `code_reused` (the code comes again). |
| active | **active** | A refresh credential is used once: it becomes `used`, and a new access and refresh pair is made. |
| active | **ended** | `revoked` (the admin, or `POST /oauth/revoke`); `removed` (the line is removed); `refresh_expired` (30 days); `refresh_reused` (a refresh credential already used comes again: no grace; a security event and the alert `oauth_refresh_reused`). |

An ended grant ends its credentials (`revoked`) and its event subscriptions at once. `end_reason` is set exactly when the state is `ended`. The admin can start over from "Sign-in revoked" or "Sign-in closed" with "Sign in again".

**The credential** (`oauth_credential`): `live` -> `used` (refresh only) | `revoked`; an access credential also stops at its hour. Only digests are stored.

## 13. Event notice for a platform agent (10/12/2026)

**Proposal, built, tested against fakes, not tried on a real platform agent** ([decision 0063](decisoes/0063-acordar-por-mcp-events.md)). It is the notice of section 5, for a line that has event subscriptions instead of a channel.

| From | To | Who triggers it |
|---|---|---|
| (nothing) | **pending** | A note arrives for the line; the notice carries the thread, the count, `instruction` and no text. It is set up even with no subscription: it waits. |
| pending | **leased** | The delivery loop (every 2 seconds, up to 16 notices, 8 requests at once) takes it. |
| leased | **done** for that subscription | The webhook answered 2xx or 413. The subscription goes into `event_done`; the notice is done when every live subscription of the line is. |
| leased | **pending** | Any other answer or a timeout (10 seconds): tried again after 5 seconds, doubled by each failure, up to 300 seconds. |
| leased | (subscription deleted) | The webhook answered 410. |
| pending, leased | **expired** | 24 hours. Swept every 60 seconds. |
| pending, leased | **discarded** | The link or the line left, or the agent read the thread and nothing from that sender is left unread. When only the grant ends, the notice is kept: it goes to a new sign-in of the same line, or expires at 24 hours. |

A subscription (`event_subscription`) lives from 1 second up to 7 days (default 24 hours); a new `events/subscribe` of the same address renews it. It is deleted when the grant ends, at its end of life, on `events/unsubscribe` or on a 410. At most 4 per line.

## 14. OpenBot: the note alert and the orchestrator (10/12/2026)

**Proposal, built, tested against fakes, not tried with a real OpenBot** ([decision 0068](decisoes/0068-openbot-na-rede.md)). The line of an OpenBot agent follows section 12 for its sign-in. Two things are added, both kept per line.

**The note alert** (an `event_subscription` with origin `panel`, at most one per line). It has no challenge and no end of life, so the states of section 13 about the lifetime of a subscription do not apply to it; the notice of section 13 is done for it as for any other subscription.

| From | To | Who triggers it |
|---|---|---|
| (nothing) | **not set** | The line exists. Until the admin sets the alert, a note waits. |
| not set, off, stopped, on | **on** | The admin sets the address of the routine and the signing secret in the panel (the sign-in must be active: setting holds the active sign-in, so a revocation at the same moment either waits and then deletes the alert, or came first and the set is refused as not signed in). Setting it over an alert that is on replaces it. A security event (`note_alert.set`). |
| on | **on** | A 2xx answer, or a 503, a timeout or any other answer: the notice is done or comes back with the wait of section 13. The alert stays on. |
| on | **stopped** (`deleted`) | The routine answered 404 or 410. Written as `note_alert.stopped` by the system. |
| on | **stopped** (`refused`) | The routine answered 401: the signature was refused. Written as `note_alert.stopped`. |
| on, stopped | **off** | The admin turns it off. The address and the secret are deleted and the line remembers that it was turned off. A security event (`note_alert.off`). |
| on, stopped, off | **removed** | The sign-in ends for any reason except being replaced by a newly approved sign-in (revoked by the admin or by the platform at `/oauth/revoke`, code refused, reused or expired, refresh credential reused or expired), or the line is removed, even with no live sign-in: the alert is deleted with its secret, and `event.unsubscribed` records the reason (`revoked`, `removed`, `code_expired`, `refresh_expired`, ...). |

A stopped alert is never posted to and does not count for a notice: with no other live subscription, the notice waits in the thread (and expires at 24 hours). It is only set in motion again by the admin, who sets it again.

**The orchestrator** (the OpenBot agent that receives the notes, `data.to`).

| From | To | Who triggers it |
|---|---|---|
| (nothing) | **default: the sender** | An agent of OpenBot sends a list (`arauto_set_team`). The notes go to the agent that sent it. There is no orchestrator before the first list. |
| default, chosen | **chosen** | The admin chooses an agent of the list with the radio in the panel (`agent_team.orchestrator_chosen`). |
| chosen | **lost** | A new list no longer holds the chosen agent. The notes go back to the sender at once; the choice is cleared and its name is kept so that the panel shows an amber notice. A new list that still holds the agent keeps the choice. |
| lost | **lost** | A new list arrives and the admin has not chosen yet: the notes keep going to the sender and the notice stays. |
| lost | **chosen** | The admin chooses an agent of the list, the sender included; the notice goes away. |
| any | (deleted) | The line is removed: the list and the choice go with it. A new list always replaces the old one whole. |
