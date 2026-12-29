# 04 — Connection security

**Status: proposal v0.4**, to be validated with a prototype before implementing
([12-roteiro.md](12-roteiro.md), Phase 1). It specifies how a Hermes, or an OpenClaw agent through the same connector, enters, comes back to
and leaves the hub. The terms are in the [glossary](glossario.md).

This design has already gone through several rounds of critical reading, and each one found flaws
the previous one did not see. v0.4 gathers the corrections from the third round onward: the hub
restored from a backup, the reconnect, the leave, the repeated commands, the verification code and
the order of writes on the hub's side. It only deserves trust after the prototype with randomized
rounds.

## Summary

```
INVITE             15 minutes, 1 use     only serves to ASK for a connection
CODE               6 digits              the admin TYPES what the Hermes answered
IDENTITY           born in Hermes        the private part never leaves the machine
SEALED CREDENTIAL  born in the hub       to use the hub it has to be swapped for another
```

| Question | Answer |
|---|---|
| What goes through the chat? | Only the invite, which dies on the first use, and the verification code, which is not a secret. |
| Who creates the secrets? | The identity is born in the connector. The sealed credential is born in the hub's vault. |
| Does any person see a long-lived secret? | No. None appears on screen, in a log or in a tool response. The one secret the hub writes in its log is the installation code of a hub where no passkey was ever registered: it serves once, the first passkey spends it and each start replaces it. One more case is not born in Arauto: the access key and the app secret that a third-party platform issues for the official WhatsApp engine. The admin pastes each one once, into a write-only field of the panel or into a command of the server that reads it from standard input. From then on it is sealed and never shown again. |
| What if the credential is copied? | Whoever uses the copy is found out when the real device presents its own again. The limits are in section 6. |
| What does the design not solve? | A taken-over admin account, a breached hub server and an exposed engine. See section 6 and [05](05-modelo-de-ameacas.md). |

## 1. Pieces used

No invented cryptography. Each step uses a known piece.

| Use | Piece |
|---|---|
| Drawing of every secret | The operating system's generator. Nothing comes from date, time, name or counter. |
| Connector ↔ hub channel | Noise `XK_25519_ChaChaPoly_BLAKE2s`, inside the websocket. One fixed suite, with no fallback mode. Mutual authentication and forward secrecy. |
| Device identity and hub key | X25519. |
| Invite | 32 randomly drawn bytes. The hub keeps only the SHA-256 digest. |
| Verification code | HKDF-SHA-256 over the digest of the handshake and a number drawn by the hub, reduced to six digits without bias. |
| Seal of the credential | AEAD XChaCha20-Poly1305, with the organization key. |
| Signature of the connector's versions | Ed25519. |
| Panel login | Passkey (WebAuthn). |
| Swap of the credential | Rotation with reuse detection, the standard of credential renewal in OAuth (RFC 9700). |

The channel is encrypted inside the websocket so as not to depend on whoever terminates the TLS. In
real installations the TLS terminates at a proxy that is not the project's, and in an internal
network it may not even exist. With Noise, the security of the channel is the same in both cases.

## 2. Keys of the hub

| Key | Where it stays | What it is for |
|---|---|---|
| **Master** | A file outside the database and outside the backup of the database. | Encrypts the other keys and the secrets kept in the database. |
| **Organization** | In the database, encrypted by the master key. | Seals the credentials and encrypts the message archive. |
| **Hub** (X25519) | In the database, encrypted by the master key. | It is by it that the connector recognizes the hub. The public part goes in every block. |

Changing or losing the hub key forces every Hermes to be connected again. It is an accepted cost:
connecting is exactly what the project makes cheap. Before that, each Hermes needs a local leave,
done by a person (C10): the connector does not change hubs by itself.

The release key belongs to the project, not to the hub. It signs each published version of the
connector. The number a hub shows for the connectors it serves is the build number of those files.
A published version is one in the project's releases, signed with the release key. In the first
version of the project there is no automatic update: every installation
goes through the block, and the check is the digest that comes in it
([11-conector.md](11-conector.md), section 7).

## 3. Flow

### C1. Creating the invite

The admin clicks "Connect an agent", chooses Hermes and gives the name. The hub draws 32 bytes: that
is the invite (`arc1` + base32). It keeps **only the SHA-256 digest** of it, valid for 15 minutes.
The invite appears a single time, inside the block.

Whoever reads the database cannot use the invite. When it expires, the digest is erased: a clock
that is behind does not make it valid again.

### C2. The block

The block carries the name of the Hermes, the download address of the connector in an exact version,
the SHA-256 digest of that version, the address of the hub, the public key of the hub and the
invite. It does not use `curl | sh`. The proposed text is in
[02-como-funciona.md](02-como-funciona.md).

The invite goes as an argument of the connector. It does not appear in an address, so it does not
stay in a server log and is not read by a link preview. The download address is public and carries
no secret.

### C3. Enrollment

The connector:

1. Draws the device identity and saves it, in a folder only for that request, before talking to the
   hub. **New invite, new identity:** an identity is only reused when the same invite is presented
   again. The connector recognizes the same invite by its digest, kept in the folder of the
   request.
2. Opens the Noise XK handshake. The static key of the connector is the **device identity**; that
   of the hub is the one that came in the block. A fake hub does not complete the handshake.
3. Sends, already encrypted to the hub: the invite and the data of the device (machine name,
   connector version, Hermes version, system).

The hub looks up the digest of the invite and decides:

| Situation | Response |
|---|---|
| Invite issued and within the deadline | Creates the device as **pending**, marks the invite as used and responds with the confirmation deadline. |
| Invite used, same identity, request still pending | It is the same request. It changes neither the deadline nor the attempts. The code of this enrollment becomes the valid one (C4). On the sixth enrollment the request is denied. |
| Invite used, same identity, request already resolved | Tells the exact situation to whoever proved to be the same: already approved (AR-104), denied (AR-301) or expired (AR-302, AR-303). It changes nothing. |
| Invite used, another identity, request still pending | Refuses (AR-102) and **alerts the panel**: the block ended up somewhere else. The first request is not touched. |
| Any other case | A single refusal (AR-101), without saying why. It only produces a record in the audit. |

The invite only travels encrypted, inside a channel that only the real hub can open. In the same
handshake the connector proves that it has the identity it is enrolling.

A closed invite **never brings down a connected Hermes**.

**One request per Hermes.** There is only one request in progress per Hermes. Generating a new
invite for a Hermes cancels the issued invite and closes the request that is pending, or approved
and still without a confirmed credential. A request that went to quarantine before confirming the
first credential also counts as a request in progress: the new invite closes it in the same way. The
device in use is not touched.

### C4. Verification code

The two sides compute, each on its own, six digits from two things: the digest of the handshake and
a number that the hub draws and only sends, through the already encrypted channel, after the last
message of the handshake. Without that number, whoever enrolls would be able to choose their own
code, redoing the last message until it gives what they want. The hub **never sends or shows** the
code.

- The connector shows the code and ends.
- The Hermes says the code in the command channel.
- The admin types the code in the panel.

The panel only approves if what was typed matches the pending request **of that Hermes**, which is
only one (C3). Five errors close the request. The deadline is 10 minutes from the first enrollment.

If the command of the block runs again on the same Hermes, there is a new handshake and, with it, a
new code. **The most recent one is valid.** The connector says, in its response, that the previous
code is no longer valid. The hub accepts up to five enrollments per request: with the hub's draw in
each one, repeating does not help to reach a chosen code.

Why type instead of compare and click: whoever obtains the invite before its use can create a
request with the right name. If a click were enough, that request would be approved. By typing, only
the request whose code the real Hermes said is approved.

What the device declares (machine name, version) appears on the screen as "informed by the device,
not verified". It decides nothing.

### C5. Approval

With the right code, the device becomes **approved**. On a first connection, the Hermes has **no
access to any number**: the accesses are given afterwards, in the matrix ([08](08-permissoes.md)).
On a reconnect, the accesses the Hermes already had start to apply to the new device as soon as it
confirms the first credential (C10).

An approved device is at **generation zero**: it does not have a **confirmed** credential yet. It
stays at generation zero even after the hub issues the first one, until its "saved". It receives
the first one through the same swap as all the others (C7).

### C6. Registration in Hermes and waiting

At the end of the enrollment the connector registers itself in Hermes as a tool server, through the
official command (`hermes mcp add`). The entry contains no secret: only the path of the program and
the argument `mcp`. It is the only change that stays in Hermes's configuration, with two exceptions:

- when this Hermes has no key for its local API, the connector draws one from the system's
  generator and saves it with Hermes's own command (`hermes config set API_SERVER_KEY`);
- when Hermes's configuration limits the tools of the runs of its local API to an explicit list
  without `arauto` (`platform_toolsets.api_server`), the connector appends `arauto` to that list
  with the same command, keeping every other entry.

Both stay, also after `leave`, a denial or an expiry ([11](11-conector.md), section 6). (The second
exception approved by the maintainer on 18/11/2026.)

Hermes starts the connector in less than a minute. While the device is pending, the connector opens
the channel **waiting**: it proves the identity, has no WhatsApp tool at all and waits.

| What happens to the request | What the connector does |
|---|---|
| Approved | Does the first swap right there (C7). |
| Denied or expired | Shows the error code. If the folder **of that request** does not have a credential yet, it discards the folder and, if there is no other device, removes the registration. |
| A second waiting connection appears with the same identity, and the first one responds | The hub denies the request and alerts: the identity was copied before the approval. |

**The connector never discards, on information from the hub, a folder that already has a
credential.** It only discards a request that has not received any yet. The folders left over when
another device takes over are a separate case: they go by decision of the connector, after the new
one takes over and after the hub responds (C10).

If the enrollment worked and the registration in Hermes failed (AR-601), the request stays standing
in the hub. Repeating the command tries the registration again.

### C7. The swap of the credential

Every channel connection of an approved or active device begins with a swap. The channel session
only exists after it. The short connections of `join` and of `leave` are not channel connections
(C9).

```
connector -> hub    handshake (proves the identity) + the credential it has
hub                 checks that whoever presented is still on the line
hub                 saves the new one as pending
hub -> connector    NEW credential
connector           saves the new one, durably
connector -> hub    "saved"
hub                 saves: the new one comes into force; the previous one dies
                    only now does the session serve tools and notices
```

**Rules**

1. Every issued credential has a new generation and a randomly drawn identifier inside the seal.
   The seal binds the organization, the device identity and the generation.
2. The hub keeps, per device, the generation and the digest of the **current** one and of the
   **pending** one, and the highest generation ever issued, even after the device is closed. It
   compares the digest, not only the number: after a restoration of the hub, a generation number
   may repeat.
3. The hub only judges the credential of whoever proved the identity in the handshake **and**
   answered a check on the same connection. An abandoned attempt, which arrives late through the
   network, does not answer and is discarded without consequence. The connector closes one attempt
   before opening another.
4. **The session only serves tools and notices after the "saved".** Whoever wants to use the hub
   has to confirm the swap, and confirming kills the previous credential. That is what makes the
   use of a copy show up when the real device comes back. The limits are in section 6.
5. The connector only says "saved" after the write is guaranteed on disk, in the file and in the
   folder.
6. The hub only sends the new credential after saving, durably, the pending one and the highest
   generation. It only opens the session after saving the promotion.
7. A "saved" that does not refer to the pending one is refused, and the connection is closed.
8. **After generation zero, the hub never issues a credential on identity alone.**

**What the hub does with what the connector presents**

It applies to an approved or active device. In any other state the hub responds with the situation
of the device and swaps nothing. Two checks apply in all states:

- A valid seal of a generation higher than the database knows is a matter for C11: it may be proof
  of restoration.
- A device that was revoked, replaced or expired by inactivity and that presents a valid seal
  **older** than the last current one and the last pending one produces the alert "reuse after the
  closing": someone used a copy, and the device was closed before the real one came back.

| The connector presents | The hub |
|---|---|
| The current one (or nothing, if the device is at generation zero) | Accepts and issues a new one, which becomes the pending one. If there already was a pending one, it is discarded. |
| The pending one | Accepts, promotes the pending one to current, and the previous current one dies. Issues another. |
| Any other one already issued, or nothing when the device is already past generation zero | Quarantine and alert, with the reason "reuse" (C9). |
| A seal that does not open, or that belongs to another device | Quarantine and alert, with the reason "unreadable credential". |
| A valid seal, of a generation higher than all the ones the hub knows | It is proof that the hub came back from an old backup. Turns on restored mode (C11). |

The swap has two phases so that a drop in the middle does not lock the Hermes outside:

| Where it dropped | What the connector has | On the way back |
|---|---|---|
| Before saving the new one | The current one | Presents the current one and receives another. |
| On the first swap, before saving the first one | Nothing | Presents nothing. The device stays at generation zero and receives another. |
| After saving, before the hub hears the "saved" | The pending one | Presents the pending one, and the hub promotes it. |

A connection that ends without "saved" is recorded. Three in 24 hours from the same device produce
an alert, even with confirmed connections in between: it may be a bad network, it may be someone
testing a copy.

**The 24-hour swap.** Every 24 hours the hub repeats the swap inside the open session, without
bringing down the channel. The current one counts as presented. The session keeps serving while the
connector saves. The hub does not issue another while there is a pending one without confirmation:
if the "saved" does not arrive in 60 seconds, it closes the connection, and on the way back the
usual rows apply.

A Hermes that loses the credential file and keeps the identity falls into the third row of the
table: quarantine, and the way out is to reconnect.

### C8. Use

Through the channel pass tool calls (Hermes → hub), notices (hub → Hermes) and, for an order run,
its steps (connector → hub).

*Changed at the maintainer's request of 01/12/2026: wording approved by him on 01/12/2026.*

- **Authorization on every call.** The hub checks the state of the device and the access (Hermes,
  number, verb, chat) on every call and on every notice. Taking an access away applies on the next
  call.
- **The hub does not send free text.** The notice is a pointer: which number, which chat, how many
  messages and, for a WhatsApp chat, the key of the Hermes session of that contact, a SHA-256 digest
  of fixed format built from telephones and fixed words (decision 0054). The connector checks the
  format of every field and never puts the key into a sentence. The sentence that wakes the Hermes
  is fixed and stays in the connector. The key chooses which earlier turns of that Hermes a run
  loads: a compromised hub can point a run at the history of another contact of the same Hermes,
  and at nothing outside the prefixes of Arauto.

  *Changed at the maintainer's request of 24/11/2026 ("Começe implementando tudo. Você pode decidir
  como implementar para que tudo funcione."): wording by his assistant, approved by him on
  24/11/2026.*
  On a number the admin set to take orders, alone or besides public service, and only for a
  telephone the admin listed there,
  the notice also carries the boolean `order`, and the key the prefix `arauto-wc1-`; the connector
  accepts each only with the other and then wakes the Hermes with the fixed order sentence
  compiled into it (decision 0058). The hub still sends no text.

  *Changed at the maintainer's request of 30/11/2026: wording approved by him on 30/11/2026.*

  *Changed at the maintainer's request of 01/12/2026: wording approved by him on 01/12/2026.*

  *Approved word for word by the maintainer on 07/12/2026.*
  On 07/12/2026 (decision 0065, proposal) the notice of a note also carries `instruction`, a
  boolean, and `position`, one of four fixed words (`above`, `same`, `below`, `unplaced`). The hub
  puts no text in them; the connector chooses one of its fixed sentences from the two values. For
  an agent of another platform, which has no connector, the hub's MCP endpoint holds the fixed
  sentences and the descriptions of its tools, compiled into the hub, and the MCP event that wakes
  it is a pointer with the same fixed fields (`from`, `thread_id`, `count`, `instruction` and
  `position`; decisions 0062 and 0063, proposal). The hub still sends no free text, but with these
  two values it chooses which fixed sentence the LLM reads: a compromised hub can make the receiver
  read the sentence of an instruction from above for any note.

  On 17/12/2026 (decision 0069, proposal) the hub also writes the text of one kind of note: the
  alert that a WhatsApp number or the WhatsApp Web engine is down, and the note that it is back. It
  goes from `arauto-alerts`, a line of the hub that only sends, to the Hermes the admin chose with
  `arauto-hub admin alerts notify`, never through a WhatsApp number, always without the instruction
  mark and within the same ceilings as any other note; a note stopped by a ceiling or an error is
  not sent again, and the alert of the panel stands. Its words are fixed and compiled into the hub,
  and its only values come from the hub's own rows, in a strict format: the alias of the number,
  the last four digits of its telephone, times in UTC, a duration and a count of numbers; the
  situation of the number only chooses which of its fixed sentences the note says. The notice that
  wakes the receiver stays a pointer. The database refuses any link, message or answer to that
  line, and any device, sign-in or access for it; its only links go from it to the recipients,
  written and taken away by `admin alerts notify` as security events, and `admin links` shows
  them. A compromised hub could already write any note as any Hermes.
- **A step of an order run is a tool name and nothing else.** The connector names the notice, a
  sequence and the tool, in a strict format; the hub chooses the chat and judges the order again
  before each message or edit. A compromised connector or Hermes can put any name of that format in
  the chat of a person whose order it received, and nowhere else by this path.

  *Changed at the maintainer's request of 01/12/2026: wording approved by him on 01/12/2026.*
- **The descriptions of the tools stay in the connector.** The hub only says which names are
  allowed.
- **The connector does not execute a command from the hub.** There is no message from the hub that
  runs something on Hermes's machine, nor one that erases a device that has already worked. The
  first version has no update pushed by the hub.
- **The version is checked right after the handshake, before the swap.** A connector below the
  minimum version receives AR-401 and nothing else. The exception is the closing request (`leave`),
  accepted in any version. A message from whoever has not proved the identity yet changes no state
  at all in the hub.

### C9. When the hub stops trusting the credential

There is only one channel per device ([11-conector.md](11-conector.md) explains how this is
guaranteed on Hermes's side). The channel is the connection the leader keeps, waiting or in
session. The short connections of `join` (enrollment) and of `leave` (closing request) prove the
identity, carry a single request and close: they do not present a credential, do not become a
session and do not count as a double connection.

With that, two signs mean a copy:

| Sign | Response |
|---|---|
| **Reuse:** a credential arrives that was already swapped, or none when there should be one | Quarantine and alert. |
| **Double connection:** a presentation arrives that would be accepted (a credential, or nothing at generation zero) while another connection of the same device responds | Refuses the second one, quarantine and alert. |

Quarantine also comes without a copy, when the credential file is lost or damaged.

Before treating it as a double connection, the hub tests the old connection. If it does not respond
in 3 seconds, it is taken for dead: the old one is closed and the new one goes on. **Every time this
happens to a session that was serving, the panel alerts**: "the connection of {name} was taken by
another, coming from {address}". The test and the heartbeat travel inside the encrypted channel: a
proxy on the path does not answer for them.

The real connector notices that it was taken for dead in two ways: by the close the hub sends, or,
if its network is being held, by the lack of heartbeat, in up to 90 seconds. In both cases it
**reconnects at once**. If someone took its place, it shows up on that return: as reuse, if the
other one has already swapped the credential, or as a double connection, if it has not swapped yet.

Therefore: with the real Hermes on, in a version the hub accepts and reaching the hub, the copy is
stopped in seconds; in the worst case, when its connection was silent without it knowing, in up to
90 seconds. It is not so when whoever has the copy also holds the network of the real one: the copy
is found out when the real one talks to the hub again. And whoever holds the network can wait for
the connection of the real one to drop for lack of heartbeat before coming in: then there is no
taken connection, and the panel shows only a return coming from another address. It is also not so
when the real connector fell below the minimum version: it stops using the channel and no longer
presents its credential (section 6, item 3).

A new network or country produces an alert, never a block: residential and carrier addresses
change. This alert and the one for swaps without confirmation (C7) can be provoked by whoever
controls the network: alone, they are not a reason to revoke.

### C10. Quarantine, revoke, reconnect and leave

**Quarantine.** The hub stopped trusting the credential of that device. Channel closed, calls
denied, notices held. There is no "release": after a sign of a copy there is no way of knowing
which side is the real one. The way out is to reconnect or to revoke.

**Revoke.** Revoking a Hermes closes everything that is its own: the device, the request in progress
(pending or approved) and the issued invite. The device becomes revoked and the line is kept as a
record. The channel drops in seconds and the next call is already denied. The connector stops using
the channel and shows AR-502. It erases nothing; the cleanup is done by `leave` or by the next
`join`.

**Reconnect.** A new invite for the same Hermes, with an old device still in the folder:

1. Each device has its own folder, with identity, credential and data of the hub. The `join`
   creates the folder of the new request, without touching that of the current device.
2. While the new request is not approved, the current device goes on as it is. If the request is
   denied or expires, only the folder of the request is discarded.
3. When approving, the panel shows the last use of the current device, with date and address, and
   asks whether the admin recognizes it. If the Hermes was off and there was use, someone used a
   copy. If the admin does not recognize it, the copy alert goes out and the approval goes on. The
   old device, if it was active, goes to quarantine right there; if it was already suspended or in
   quarantine, it stays as it is. When the previous device expired by inactivity, the panel shows
   its last use in the same way, and it stays expired.
4. Once the first credential of the new device is confirmed, the hub makes it active and makes the
   old one **replaced** in the same write, whether it comes from active, from suspended or from
   quarantine. The connector starts using the new folder in a single rename.
5. **One machine, one device.** If the invite was from another line of the panel, the hub has no
   old device to replace. So, on taking over the new device, the connector asks for the closing of
   the old one, unless the hub has already given it as replaced, and of each other identity that
   is left over in the folder, such as a closed request that already had a credential. "Already
   closed" and "I do not know this device" count as confirmation. Each folder is only erased after
   the hub's response; until then, the leader repeats the request on every start and every time
   the channel comes back. The alert of that closing shows the last use of the old device, as in
   step 3. When nobody asks for the closing, the old device stays active in the hub with no
   machine, until the admin revokes it: that is the case of the local leave and that of the old
   folder lost (rebuilt machine) with an invite from another line of the panel.

The accesses belong to the Hermes, not to the device, and start to apply to the new device.

**Leave.** The `leave` command asks the hub for the closing of the device itself, waits for the
response and only then erases the files and removes the registration.

- The request applies to **each identity** there is in the folder: the current device and, if there
  is one, a request in progress. The connector only erases after all the responses.
- If the leader has the channel open, the request goes through it. If it does not (device in
  quarantine, suspended, revoked, or connector stopped), `leave` opens a short connection, proves
  the identity and asks.
- "Already closed" and "I do not know this device" count as confirmation.
- If the hub does not respond, the connector **does not erase the identity**: it warns with AR-505
  that the leave is pending and that the device needs to be revoked in the panel.
- **Every closing asked for by the device itself produces an alert in the panel**, with the address
  it came from and the last use of the device. Without that, whoever used a copy could close the
  device to erase the trail.

**Local leave.** `leave --local` erases the files and the registration without talking to the hub.
It exists for when the hub no longer exists or changed its key. It is for a person to run: the
device stays valid in the hub until it is revoked in the panel.

Whoever has the identity of a device can close it. It is denial of service, of the same kind as
presenting an old copy, and the alert shows where it came from.

### C11. Hub restored from a backup

A hub that comes back from an old backup forgets what happened after it: approvals, credential
swaps, quarantines, reconnections, revocations and access changes. To it, a credential that had
already died is valid again and a revoked device is active again.

**How it notices.** In two ways:

- A **mark outside the database**, beside the master key: the number of the last security event of
  the audit. It counts every event that changes who may do what: invite used or canceled, approval
  and denial, confirmed credential swap, quarantine, reconnection, revocation, access change and
  admin change. The mark only advances after the event is guaranteed on disk in the database: a
  drop between the two leaves the mark one event behind. This does not accuse a restoration for
  nothing; the cost is not noticing a restoration that loses only that last event. At start, a
  database behind the mark, or a database with data and a missing mark, means that it came back
  from a backup.
- A **valid seal the database does not explain**: of a generation higher than all the ones it knows
  for that device, or from a device it does not know. Only the hub creates credentials, and it
  saves the generation before sending (C7, rule 6). A valid seal the database does not know is a
  database that is behind. It does not apply to a device already marked by a previous restoration
  (below).

If the whole server is restored from an image, the mark comes back with it and only the second way
works: the hub only notices when a device connects that swapped its credential, or that was
connected, after the image.

**What it does: it turns on restored mode.**

- **All active devices become suspended**, and the open sessions are closed. The hub no longer
  knows which credentials are valid, which devices were replaced and which were revoked. A
  suspended device receives AR-506, stops using the channel and erases nothing.
- **Issued invites and requests in progress are closed**: the pending ones and the approved ones
  still without a confirmed credential. A request that was already in quarantine stays as it is. An
  invite already used after the backup would be valid again for the rest of the deadline.
- **Every device that already existed in the database is marked**, in any state. A marked device no
  longer serves as proof of restoration: a seal of a higher generation coming from it does not turn
  the mode on again, it only produces a record. The rest still applies to it: AR-504 with the
  listing (below) and the alert of reuse after the closing (C7).
- **The numbering of the audit continues from the mark.** The database is ahead of it again, and
  restarting the hub does not accuse the same restoration again. Turning on the mode is a single
  write in the database (suspensions, closings, markings and the first new event), and only then
  does the mark advance. If the mark was missing, the numbering goes on from the last number of the
  database and the hub recreates the mark.
- **There is no "reactivate".** Each Hermes leaves suspended by **reconnecting**, with a new invite,
  or is **revoked**. Reconnecting creates a new identity and credential, and with that any copy of
  the old files of the connector stops being of use, whether taken before or after the hub's
  backup.
- The panel shows, on any screen: "The hub came back from a backup of {date}. What was approved,
  revoked, reconnected or changed in the accesses after that was lost. Reconnect each Hermes and
  check the accesses and the list of admins."
- A device that the database does not know, or that in the database was a request closed by the
  restoration, and that presents a valid seal, is a Hermes connected or reconnected after the
  backup. It receives AR-504 and **erases nothing**; the panel lists it, with the time, the address
  and what it declares, and keeps its identity. Its path is also to reconnect.
- The mode ends when no suspended device is left.

**New restoration with the mode on.** A database behind the mark, or a database with data and a
missing mark, at a start, or a seal of a higher generation coming from a device created after the
beginning of the mode, is another restoration: the mode starts over and applies to all devices,
including the ones created during the previous one. A seal of a higher generation coming from a
marked device, or a seal from an unknown one already listed, does not start the mode over: it only
produces a record.

Even with the continuous backup of the control database ([03](03-arquitetura.md), section 8), in
which the loss is of minutes, everyone reconnects: the hub has no way of knowing what it lost. It is
a cost similar to that of changing the hub key, accepted for the same reason.

**Open.** After the mode has ended, a device the database does not know may still appear for the
first time, with a valid seal from the lost timeline. It would look like proof of a new restoration
and would suspend everyone once more. It remains to decide how to tell them apart: one idea is to
write the issue date in the seal and treat as a leftover what was issued before the end of the last
handled restoration. It is a deliverable of Phase 1.

### C12. Files by address, both ways (24/11/2026, [decision 0055](decisoes/0055-arquivos-por-endereco-nos-dois-sentidos.md), proposal, being built)

Changed at the maintainer's request of 24/11/2026 ("Começe implementando tudo. Você pode decidir como implementar para que tudo funcione."); wording by his assistant, approved by him on 24/11/2026.

**Proposal, not tried on a real Hermes or a real engine.** Two additions to what the hub serves and reaches:

- **The public listener serves `/v1/media/{token}`** (besides `/v1/download/`). The address is made by `whatsapp_media_link`, and it is a short-lived secret (principle 2): 32 bytes from the system's generator, written in 43 base64url characters, shown once in the answer of the tool, never logged or audited in the clear; the database keeps only its SHA-256 digest. It lasts **10 minutes** and gives **one file** (the one message it was made for), at most **10 MB**, with `Content-Disposition: attachment`. It is read-only: a `GET` or `HEAD` writes no row and spends nothing (principle 5), and the log line carries the status only. A token that is malformed, unknown or expired gets one identical 404. The permission to make it is checked on the call that makes it (principle 9); after that, the address is the permission, until its end.
- **The hub downloads from an address for `whatsapp_send_file` with `url`.** Only `https://`, at most 2,048 characters. The hub resolves the name with the system's resolver and refuses it if any resolved IP is not public (loopback, private, link-local, shared 100.64/10, unique local, multicast, unspecified, `0.0.0.0/8`, broadcast, the documentation ranges, and IPv4 inside IPv6). It connects to the IP it checked, never resolving the name again, with the name in TLS and in `Host`, and checks the certificate. At most 3 redirects, each `https://` and checked again after its own resolution. 37 MB cut while streaming (the most the engine takes), 20 seconds for the download plus 2 for each MB, and at most 8 such files sent at one time in the whole hub. Every refusal is AR-715 and no part of the address is logged.

What is not guaranteed is in section 6, item 22, and in [05](05-modelo-de-ameacas.md).

### C13. Agents of other platforms (07/12/2026, decision 0062, proposal)

*Approved word for word by the maintainer on 07/12/2026; the sentence about the 30 minutes, on
28/12/2026.*

**Proposal, not built, not tried on a real platform.** An agent that a person uses on another
platform, such as an agent on ChatGPT, joins as a line like a Hermes. It has no connector, so this
is the only other way into the hub besides the invite and the verification code, and only for this
kind of line.

- **The sign-in is OAuth, approved by the admin in a panel session.** The platform opens the
  authorization page of the hub; the admin, with a passkey, chooses the line and approves. That
  approval plays the role of the code the admin types in C4. The flow is the authorization code
  with PKCE S256, for a public client, known by a Client ID Metadata Document or by dynamic
  registration. There is one active authorization per line. The sign-in of a new agent stays open for
  30 minutes; after that, it has to be opened again in the panel.
- **The credentials are kept as digests.** The hub draws an OAuth access credential (1 hour) and an
  OAuth refresh credential from the system's generator and keeps only the SHA-256 digest of each.
  The refresh credential is rotated on every use, and a reuse revokes the whole family and alerts
  the admin: the rule of C7, following RFC 9700. No person sees them. OAuth calls them tokens; here
  they are not Arauto's sealed credential.
- **Revoking applies on the next call, and authorization is checked on every call** (the line is
  active, the authorization is not revoked, there is a link to the recipient), against the current
  state. Revoking also deletes the event subscriptions of the line.
- **The MCP endpoint has its own public HTTPS address behind the proxy's TLS.** The panel stays
  closed (decision 0028) and is not reached through it. Through the endpoint an agent does nothing
  of an admin. Opening the address is a deploy, only with the maintainer's yes.
- **The event callback goes through the hub's single HTTPS client** (C12): `https://` only, public
  IP addresses only, connecting to the address it checked, with redirects refused for this use. The
  signing secret of a subscription is born at the platform, arrives from machine to machine (except
  for the note alert of an OpenBot agent, C15), is sealed with the organization key (it must be read
  back to sign), and is never shown, logged, audited or returned (decision 0063).
- **Clients' data can go to the platform.** The product does not limit which Hermes such an agent
  is linked to: an admin may link it to a Hermes that serves clients, and it may serve clients
  itself. On such a link, a client's data, personal data included, can reach the platform in a note,
  a profile or a thread the agent reads, and the platform's rules apply to it. Which links exist is
  the admin's choice; the hub reads no note and filters no content (decision 0062).
- **A question that needs a person goes to a Hermes.** The agent is woken when its person is not
  there, so it passes the question as a note to the agent that asked or to the approver the admin
  named, a Hermes that asks its person on WhatsApp with the tools it already has. The hub adds no
  message of its own (decisions 0062 and 0065).

What is not guaranteed is in section 6, items 26 to 30, and in [05](05-modelo-de-ameacas.md).

### C14. OpenClaw agents through the connector (07/12/2026, decision 0067, proposal)

**Proposal, not built, not tried with a real OpenClaw.** An OpenClaw agent runs on its person's
machine, behind OpenClaw's gateway, and joins through the connector, as a Hermes does. The admin
clicks "Connect an agent", chooses OpenClaw and gives the name. From there C1 to C11 apply as
written, with "OpenClaw" where they say "Hermes", except for what follows.

- **Registration (instead of C6).** At the end of the enrollment the connector registers itself
  in OpenClaw as a local tool server, through OpenClaw's own command
  (`openclaw mcp add arauto --command <path> --arg mcp --no-probe`). The entry contains no secret:
  only the path of the program and the argument `mcp`. It stays in `mcp.servers.arauto` of
  OpenClaw's configuration. `--no-probe` is needed because the command does not check a server
  while the gateway runs; the first start of the connector by OpenClaw is the check.
- **The hook.** The connector wakes the agent through the gateway's own hook. When the hook is off
  or has no token, the connector turns it on and draws a hook token from the system's generator,
  saving both with OpenClaw's own command. The hook token is not the gateway's access token, and
  the connector never reads or changes that one. Both stay, also after `leave`, a denial or an
  expiry, like the exceptions of C6.
- **Only on the same machine.** The connector turns the hook on only when the gateway listens on
  the loopback address alone (`127.0.0.1`, the default). Otherwise it stops with an error that
  says why and changes nothing. The connector opens no port.
- **Use (C8).** To wake the agent, the connector calls `POST http://127.0.0.1:<gateway port>/hooks/agent`
  with the hook token in the `Authorization` header and, in the body, only the fixed sentence
  compiled into the connector, the same sentences it uses for a Hermes. The hub still sends no
  text. The connector asks the hook to wait for the end of the run (`waitForCompletion`) and sends
  an `Idempotency-Key`, so that a lost answer does not wake the agent twice.
- **Sessions of contacts.** OpenClaw takes the key of a session from the caller (`sessionKey`)
  only when `hooks.allowRequestSessionKey` is on, which is off by default, and the key's prefix is
  allowed by `hooks.allowedSessionKeyPrefixes`. Turning that option on, and adding Arauto's
  prefixes to that list when it is not empty, would be one more change in OpenClaw's
  configuration, made with OpenClaw's own command. Until it is proven that the key keeps the
  conversation of each contact apart (section 7), the connector leaves that option as it is and an
  OpenClaw agent is woken only for notes, never for WhatsApp chats.
- **No steps of an order run.** The hook tells how the run ended (`ok`, `error` or `skipped`) and
  nothing of what it did. The first version shows no steps of an order run for an OpenClaw agent.
- **Tools.** The woken run uses the tools the agent is set to have. If OpenClaw's tool profile
  hides MCP tools, the run does not see Arauto's tools; the connector says so in its status and
  does not change that setting. OpenClaw advises limiting the agent's tools and workspace on its
  own side; the connector does not do it.

What is not guaranteed is in section 6, items 31 and 32.

### C15. OpenBot agents (10/12/2026, decision 0068, proposal)

**Proposal, not built, not tried with a real OpenBot.** OpenBot is a desktop program that runs
many AI agents on its person's computer. It joins as an agent of another platform: from there C13
applies as written, with "OpenBot" where it says "platform", except for what follows.

- **The sign-in returns to this computer.** OpenBot is known only by its Client ID Metadata
  Document, at the fixed address `https://openbot.run/oauth/mcp-client.json`. Only for that
  client, the hub accepts a return address `http://127.0.0.1:<port>/<path>`, with a path of the
  document and any port, because OpenBot takes another port when its own is busy (RFC 8252,
  section 7.3). `localhost`, `[::1]`, other hosts and the program's own scheme are refused, and
  dynamic registration stays `https://` only. The approval page says that the sign-in returns to
  this computer, and the admin approves on the computer where OpenBot runs.
- **The note alert is set in the panel.** OpenBot does not subscribe to events. On an OpenBot
  line with an active authorization, the admin gives the address of an OpenBot routine, accepted
  only in the form `https://signal.openbot.run/v1/webhooks/<id>`, and its signing secret. The
  alert has no challenge and no deadline: it lasts until the admin turns it off or the line is
  revoked or removed. It goes through the hub's single HTTPS client (C12) and is signed as in C13.
  It is still a pointer: a fixed event type, the identifiers of the note and the identifier of the
  chosen agent, never the text.
- **The signing secret is pasted once by the admin.** It is born in OpenBot, which shows it once
  when the person regenerates it. The admin pastes it into a write-only field of the panel. From
  then on it follows C13: sealed with the organization key in the same request, never shown again,
  logged, audited or returned, replaceable but never readable. A refused signature or a deleted
  routine stops the alert, and the panel says why.
- **The list of agents is hostile text.** An OpenBot agent sends the list of OpenBot's agents
  (identifier, name, title, description) through a tool of the hub, in a strict format with fixed
  limits. The hub keeps it for the panel, where it is always escaped, and gives it to no other
  agent. The admin chooses in the panel which agent receives the notes; by default, the agent that
  sent the list. The hub only puts that identifier in the alert; OpenBot wakes the agent.
- **Asking for the list again** is one signed call from the hub to the routine, with a fixed event
  type and no text, outside the delivery queue.

What is not guaranteed is in section 6, items 33 to 35.

## 4. What each side keeps

**In the hub**

| Data | How |
|---|---|
| Invite | Only the SHA-256 digest, the deadline and the state. The digest is erased when the invite expires. |
| Device identity | Only the public part. |
| Sealed credential | Only the generation and the digest of the current one and of the pending one, and the highest generation issued. |
| Login of the admins | Passkeys, which are public keys. There is no password. |
| Panel session | Only the digest of the identifier. |
| Hub key, organization key, engine credential | Encrypted with the master key, which stays outside the database. |
| Access key and app secret of an official engine | Encrypted with the master key, in the same request that receives them. Never read back to a person: only the engine adapter opens them. The panel shows only "set" or "not set" and when the platform last accepted them. |
| Webhook verify value | Drawn by the hub when the admin asks for one in the guide's webhook step. Shown once, in that step, for the admin to paste into the platform's webhook screen. Kept only as a digest, valid for 15 minutes and spent by the first correct check. |
| OAuth credentials of an agent of another platform (proposal, 07/12/2026) | Only the SHA-256 digest of the access credential and of the refresh credential, with the family, the deadline and the state. Never read back to anyone. |
| Signing secret of an event subscription (proposal, 07/12/2026) | Encrypted with the organization key, because it must be read back to sign each delivery. Never read back to a person, shown, logged, audited or returned. Deleted when the subscription is cancelled, expires or the line is revoked. |
| Signing secret of the note alert of an OpenBot agent (proposal, 10/12/2026) | Pasted once by the admin into a write-only field and encrypted with the organization key in the same request, because it must be read back to sign each alert. Never read back to a person, shown, logged, audited or returned. Deleted when the alert is turned off or the line is revoked or removed. |
| List of the agents of an OpenBot agent (proposal, 10/12/2026) | The identifier, name, title and description of each agent, as OpenBot sent them, for the panel only. Replaced by each new list and deleted with the line. |
| Message archive | Encrypted with the organization key. |
| Outside the database | The master key and the audit mark. |

*Approved word for word by the maintainer on 07/12/2026.* The two rows of 07/12/2026 are proposals (decisions 0062 and 0063). The two rows of 10/12/2026 are proposals (decision 0068).

**In Hermes**, in the folder `~/.arauto`, which only the owner reads: for each device, the identity
and the most recent credential the connector received, and data with no secret. The complete list is
in [11-conector.md](11-conector.md), section 2.

**In OpenClaw** (proposal, 07/12/2026), in the same folder `~/.arauto`, the same data as for a
Hermes. In OpenClaw's configuration: the registration `mcp.servers.arauto`, with no secret, the
hook turned on, and the hook token, which the connector writes when there was none. The option
for the keys of sessions is changed only once WhatsApp chats are allowed for OpenClaw (C14).

## 5. What the design sets out to guarantee

It holds while the hub, the admin's account and the system's generator are intact. These are goals
of the design: they only become a guarantee after the tests of Phase 1 and Phase 4.

1. A chat or block leaked after the connection contains nothing that connects.
2. Leaked before its use, it gives no access without an authenticated admin typing the attacker's
   code.
3. The private part of the identity is born in Hermes and is never transmitted or shown.
4. No long-lived secret goes through the chat, appears on screen or goes into a log. The installation code of a hub where no passkey was ever registered goes into the output of its start until the first passkey: it serves once, and each start replaces it. The access key and the app secret of an official engine are born at the third-party platform, not in Arauto: the admin types each one once, into a write-only field of the panel (masked, never filled back, sent once and sealed in the same request) or into the command of the server that reads it from standard input, never from an argument. After that they follow the rule: sealed, never shown, logged or audited. The admin can replace them with the same field or command. The two-step PIN of a number of the official engine is the admin's own: the admin types it once, into a write-only field of the panel or into the command of the server that reads it from standard input, and the hub sends it to the platform in that one call and keeps it nowhere: not sealed, not shown, logged or audited. The verification code the platform sends to the number's telephone is short-lived and is handled the same way.
5. Whoever takes a copy of the connector's files outside and uses it is found out when the real
   device presents its credential again. If the real Hermes is on, with the connector in a version
   the hub accepts, and reaches the hub, this happens in seconds; in the worst case, in up to 90
   seconds. The hub alerts and the device stays stopped: in quarantine or, if whoever copied had
   already closed it, revoked.
6. A copy stops giving access after the first confirmed swap that comes after it.
7. Revoking and changing access apply on the next call.
8. A Hermes only reaches the numbers that were given to it. Through the channel, a device does
   nothing of an admin: at most it asks for its own closing.
   An agent of another platform also does nothing of an admin through the MCP endpoint (decision
   0062, proposal). *Approved word for word by the maintainer on 07/12/2026.*
9. On the channel between connector and hub, whoever terminates the TLS on the path only sees
   encrypted data.
10. Whoever only reads the hub's database cannot pass for a Hermes.

## 6. What is not guaranteed

1. **"The LLM does not reach the credential."** In quick mode, the LLM's terminal runs as the same
   user as Hermes: it reads and writes the connector's files. What holds: it does not open the
   seal, it does not need the secret, and whoever takes a copy outside is found out when the real
   device comes back. But a process that stays on the machine and writes in the folder can put the
   new credential back before the connector returns, and then there is no sign. The strong
   guarantee belongs to shielded mode.
2. **"Nobody has access."** Whoever administers Hermes's machine reads the files. The true meaning
   is: nobody needs to see, type or keep the secret.
3. **A copy used with the real Hermes off works until it comes back.** There is no time limit. If
   it never comes back, the copy is never found out. The inactivity period, of 30 days
   ([decisoes/0021](decisoes/0021-prazo-de-inatividade.md)), only catches the copy used for the
   first time after the period. A Hermes whose
   connector fell below the hub's minimum version counts as off: it stops using the channel, and a
   copy used with a current connector works until the admin reconnects that Hermes. On the
   reconnect, the use of the copy may not show up as a copy (item 4). It is decided that the hub
   will check the credential of that connector before refusing the version
   ([decisoes/0030](decisoes/0030-conector-desatualizado.md)); while Phase 1 does not fix how, this
   limit holds.
4. **If the real Hermes comes back as a new device, the use of the copy does not show up as a
   copy.** It happens when it reconnects on a rebuilt machine, without the old files. The copy
   loses access, and what is left is for the admin to recognize, at approval, the last use of the
   old device.
5. **Whoever has the copy and also holds the network of the real Hermes uses the hub for as long as
   they hold it.** If they come in with the connection of the real one still open, the panel
   alerts that it was taken. If they wait for that connection to drop before coming in, the panel
   only shows a return coming from another address. Quarantine only comes when the real one talks
   to the hub.
6. **Whoever has an old copy, or only the identity, can take the Hermes off the air.** They gain no
   access, but provoke the quarantine or the closing. That is why the connector's folder should
   stay out of the backups of Hermes's volume.
7. **After the hub comes back from an old backup**, everything that was revoked, swapped or taken
   away after it is lost. The hub suspends all active devices and each Hermes reconnects (C11). But
   a restoration of the whole server from an image is only noticed when a device connects that
   swapped its credential, or that was connected, after it: until then, a credential that had
   already died is valid again and a revoked device works again. An admin removed after the backup
   has access again until removed again. And, after the restoration has been handled, a device from
   the lost timeline that the hub never saw can still suspend everyone once (C11, Open).
8. A manipulated LLM uses the tools Hermes already has, without stealing anything. A connection
   protocol does not solve that; only minimal access, limits and audit do.
9. An LLM already manipulated at the time of the connection can lie about the code or run something
   else. Against that, only a person running the command, or shielded mode.
10. The copy of the credential can go out through the sending tool itself, with no network command
    that Hermes's guard sees.
11. A taken-over admin account or a breached hub server bring everything down.
12. In every installation through the block, the digest of the connector comes from the panel. A
    breached hub points to a fake program. That is why the digest is also published in the
    project's releases.
13. Whoever reads the chat in real time can disturb the connection. They cannot get in. Whoever
    controls the network path between Hermes and the hub prevents the connection for as long as
    they control it: the design protects who gets in and what passes, not availability.
14. Social engineering that leads the admin to type the code of another device.
15. Revoking a Hermes does not turn off a copy of the engine sessions. Whoever copied them is a
    linked device of the number, and only leaves through the phone.
16. The panel depends on the TLS of whoever installs. The channel encrypted on the inside protects
    the connector, not the admin's browser.
17. If the connector's folder is shared between two Hermes, or the file system has no lock, the hub
    treats the two as a copy and puts the device in quarantine.
18. A lost or damaged credential file leads to quarantine, even with no copy at all.
19. **A key the connector makes for Hermes's local API passes through the arguments of one
    process.** While Hermes's command saves it, the key sits in that command's arguments, which
    other processes of the machine can read: on Linux every local user unless `/proc` hides them, on
    Windows at least the same user and the administrators. It is then kept in plain text in Hermes's
    secrets file, with Hermes's rights. The connector shows it to nobody and writes it in no file of
    its own. On Docker the image makes a key at first boot (rehearsals of 16/11/2026, Hermes Agent
    v0.22.5 and v0.23.2), and in one rehearsal on v0.23.2 the step then stayed idle.
20. **A key the connector makes lets Hermes open a listener.** At its next restart, Hermes opens its
    own local API on `127.0.0.1:8642`. The connector makes the key only when the configuration of
    Hermes names no host for that API and nothing answers on that address; a host or a key that
    lives only in the environment of Hermes's gateway is not seen, and then the API may open
    elsewhere ([11](11-conector.md), section 6).
21. **A note on a link with the follow mark is presented as an instruction, whoever wrote it.**
    For the run its notice starts, the connector tells the receiver to do what those new messages
    ask without waiting for its operator, unless its operator's instructions forbid it. Whoever
    writes to the hub's database, or holds a panel session, can set the mark; an invaded hub, or
    whoever holds the database and the master key, writes a note as any Hermes and can make any
    note notice carry the mark; and a higher Hermes misled by a WhatsApp message or by a note
    passes the request down. The sentence is a reminder to an AI, not a control: nothing
    guarantees that the receiver follows, refuses, or tells a forged note from a real one, and
    what it did or kept in its memory is not undone when the mark is removed. The mark never
    widens what the receiver may do on numbers: its accesses are checked on every call
    ([decision 0050](decisoes/0050-etapa-b-marca-de-seguir.md)).
22. **A leaked media address gives its file to whoever has it for 10 minutes.** The address is not single-use (a read request does not change state), so it cannot be taken back before its end. A Hermes induced by a text it read can pass it to a tool or a person it should not; it could already send the file through WhatsApp. The checks of the download by address trust the system's resolver and the moment of the check; what a tool of another system does with a file is not seen. Nothing of this was tried on a real Hermes ([decision 0055](decisoes/0055-arquivos-por-endereco-nos-dois-sentidos.md), proposal; changed at the maintainer's request of 24/11/2026 ("Começe implementando tudo. Você pode decidir como implementar para que tudo funcione."); wording by his assistant, approved by him on 24/11/2026.)
23. **Replacing the keys of an official engine relies on the panel session.** The write-only fields accept a new access key and a new app secret from an authenticated panel session. The re-confirmation with the passkey for sensitive actions ([decision 0019](decisoes/0019-painel-com-passkey.md)) is not built yet, so whoever takes over an admin's open panel session can replace these keys, draw a new webhook verify value, subscribe the app to the WhatsApp account, add an official account, or remove one that has no numbers (its sealed keys are erased), until it is. The keys are never read back, so the same takeover does not reveal them. A secret that went through a person's clipboard or browser while being pasted is outside what Arauto can protect. The same session can also ask the platform for a verification code and register the number, or register it again, with a PIN it types; when the number has no PIN yet, the platform takes that PIN as the number's own (Meta's reference, not tried).
24. **A message from a listed telephone, on a number set to take orders (alone or besides public
    service), is presented to the Hermes as an order from that person.** For the run its notice starts, the connector tells the Hermes to do
    what those new messages ask, unless its operator's instructions forbid it. Whoever controls
    the WhatsApp of a listed person gives orders; whoever writes to the hub's database, holds a
    panel session, or invades the hub or the engine can list a telephone, change the role of a
    number or forge a notice with the mark. The hub trusts the sender that the engine reports
    and cannot tell a forwarded text from the person's own. The sentence is a reminder to an AI,
    not a control: nothing guarantees that the Hermes tells the person's request from a text the
    person quoted, and what it did or remembers is not undone when the telephone is removed. The
    order run has the tools that the Hermes gives to every run woken by Arauto, and its accesses
    are checked on every call. Another bridge on the same number wakes the Hermes a second time,
    and the hub cannot see it (decision 0058).

    *Changed at the maintainer's request of 30/11/2026: wording approved by him on 30/11/2026.*

    *Changed at the maintainer's request of 01/12/2026: wording approved by him on 01/12/2026.*

    On a number that also serves the public, one Hermes receives the orders of the listed people and the messages of everyone else, with the same tools and one memory: a text from the public can reach what an order run remembers, and the content of an order can be recalled in a conversation with the public. Arauto keeps their Hermes sessions apart and nothing more. A listed person whose telephone the engine does not tell is served as the public. In a chat recorded as a Hermes's own command channel, Arauto does not wake that Hermes; if its own channel is down, the message does not wake it at all. The exception is a message whose telephone is not known: it still wakes that Hermes, as data. An order comes from a person, never from a Hermes: while a number of the hub is on the list of a number that takes orders, Arauto refuses every Hermes writing from the first in the chat with the second, and does not present as an order a message it knows a Hermes sent, nor one from the telephone of a number of the hub, in any form Arauto matches, up to two minutes after that telephone was listed. Such a message wakes nobody there, and neither does one that waits in the same notice. It does not cover another link on that WhatsApp outside Arauto, nor a message sent before the telephone was listed that Arauto has no record of and that arrives late.

    *Changed at the maintainer's request of 01/12/2026: wording approved by him on 01/12/2026.*
25. **The steps of an order run show that tools started, and nothing more.** A step may be missing: its absence does not say that the run ended, failed or did nothing, and what a subagent or a background task does makes no step. The name of a tool is chosen by whoever installed it: a compromised or misled Hermes can put a text of that format, up to 64 characters, in the chat of a person whose order it received, where it can already write. The local API of the Hermes gives the connector more than the name (pieces of arguments and the text of the answer, where a secret may appear in clear); an intact connector takes only the name, and a compromised one can read all of it. A person removed from the list keeps the steps already received, and one that had already gone to the engine is not taken back. A reading of the chat may show a step as sent outside Arauto, after the record of sent messages ends or when the engine gave no identifier (decision 0059).

    *Changed at the maintainer's request of 01/12/2026: wording approved by him on 01/12/2026.*
26. **The third-party platform holds the OAuth credentials of an agent and sees what the agent
    reads.** The text of every note the agent reads, and of every profile, goes to the servers of
    that platform, and its rules apply to it, not Arauto's. Whoever controls the person's account
    there controls the agent within its links, until the line is revoked. A leaked access credential
    works until it expires or the line is revoked, and a copied refresh credential is found out
    only when the other copy is used. The approval is only as safe as the admin's panel session,
    since the passkey confirmation of [decision 0019](decisoes/0019-painel-com-passkey.md) is not
    built. Opening the public address creates a door that can be attacked. Clients' data can reach
    the platform: on a link with a Hermes that serves clients, when the agent serves clients itself,
    and even through a Hermes that serves none but holds such data from before, from another
    agent's note or from a tool outside Arauto; the hub does not read notes (decision 0062,
    proposal). *Approved word for word
    by the maintainer on 07/12/2026.*
27. **The sentences about an instruction are reminders to an AI, and asking a person depends on the
    models.** An instruction is accepted by default on every link: the fixed sentences chosen by
    `instruction` and `position` tell the receiver to do it unless its operator forbids it or it
    judges it dangerous, and they do not make it refuse what is dangerous or ask a person before
    acting. A misled agent can now reach every agent it is linked to with an instruction that is
    done. The sender says whether a note is an instruction, and a position is a label that the
    admin drew. A compromised hub, or whoever writes to the database, can change the chart or the
    two values. For an agent of another platform, the question goes through a Hermes, whose answer
    the agent cannot tell from one that Hermes wrote on its own. The agent acts with all its own
    tools and its whole context, and what it did is not undone (decision 0065, proposal). *Approved word for word
    by the maintainer on 07/12/2026.*
28. **The event callback is an outbound call to an address the platform chose.** The hub refuses an
    address that is not public and does not follow redirects, but the check has the limits of item
    22: it trusts the system's resolver and the moment of the check. The platform may not call back
    at all, may deliver late or twice, or may limit or stop the woken run, and the hub does not see
    it. The signing secret is readable by the hub by design: whoever holds the hub and the master
    key can sign events as the hub (decision 0063, proposal). *Approved word for word by the maintainer on 07/12/2026.*
29. **The profile of an agent is hostile text and can hold what should not be published.** The
    hub filters no content (principle 8), so a client's data or a secret in a profile is not
    stopped; every agent of the organization reads it, and for an agent of another platform it goes
    to that platform. An agent misled by a note may write something false or try to instruct whoever
    reads it. The admin can see and delete a profile, after the fact (decision 0064, proposal).
    *Approved word for word by the maintainer on 07/12/2026.*
30. **The chain of requests depends on what the agent declares.** The hub records, without text, who
    asked what of whom, and checks that the sender received the note or the notice it names as the
    cause; an agent that leaves it out or names another one it also received breaks or bends the
    chain, and a cause outside Arauto is not seen. The record does not show what was asked or done
    (decision 0066, proposal). *Approved word for word by the maintainer on 07/12/2026.*
31. **The hook token lets a caller in and does not say who it is.** In OpenClaw's own words, hook
    tokens "grant ingress access, not an authenticated sender identity", and the content must be
    treated as untrusted. Whatever reads the token on that machine can wake the agent with a text
    of its own, outside Arauto. OpenClaw wraps the text of a hook as data by default, but that
    does not take away the agent's tools or workspace. OpenClaw's pages do not say where the token
    is kept on disk; when the connector writes it, it sits in OpenClaw's configuration with
    OpenClaw's rights, and while OpenClaw's command saves it, it may sit in that command's
    arguments, as in item 19. The hook stays on after `leave` (decision 0067, proposal).
32. **The end of a run is a status, not a report.** Asked to wait, the hook says whether the run
    ended `ok`, `error` or `skipped`, and never what it did or wrote; if the connection drops, the
    connector learns the end only by calling again with the same `Idempotency-Key`. OpenClaw keeps
    that replay only for 5 minutes after the end of the run and loses it when the gateway restarts.
    OpenClaw may stop the run, or run it without Arauto's tools when its tool profile hides them. An
    OpenClaw agent gets no steps of an order run. Once keys of sessions are used, a compromised hub
    can point a run at the history of another contact of the same agent, as in C8 (decision 0067,
    proposal).
33. **Another program on the same computer can sign in as OpenBot.** A desktop program cannot
    keep a secret, so OpenBot's client identifier is public, and the return to `127.0.0.1` goes to
    whatever listens on that port of the computer where the browser runs (RFC 8252, section 8.6).
    A program of that computer that starts a sign-in with OpenBot's identifier, or takes the port
    first, receives the authorization if the admin approves it. The page shows the name and the
    logo of OpenBot's document and cannot tell the two apart: the only defense is that the admin
    approves only a sign-in they just started in OpenBot (decision 0068, proposal).
34. **The signing secret of the alert went through a person.** While it is copied from OpenBot and
    pasted, it passes through the admin's clipboard and browser, outside what Arauto can protect,
    as in item 23. Whoever holds it, or holds the hub and the master key, can send the routine an
    alert as the hub, and the routine runs with the tools of its agent; it stops only when the
    secret is replaced in OpenBot and in the panel. The alert reaches the computer through
    OpenBot's own relay (`signal.openbot.run`), outside Arauto: when the computer is off, the
    alert is retried for one day and the note stays in the thread.
35. **The list of agents is what OpenBot's agent declares.** The hub does not check that the
    agents exist or that names and descriptions are true: a misled agent can send a false list,
    and a name can try to instruct whoever reads it. Whether the chosen agent is woken depends on
    OpenBot, because the hub only puts its identifier in the alert (decision 0068, proposal).

## 7. To be proven before implementing

The single list of what needs to be proven is in [12-roteiro.md](12-roteiro.md), Phase 1. On it
depend, in this document: the registration of the connector in Hermes (C6), the swap of the
credential with drops, delays and a connector that never confirms (C7), the reconnect with a drop
in the middle (C10), the restoration of the hub (C11) and the size of the channel's messages, which
in Noise is 64 KB each. For an OpenClaw agent (C14): the registration with `--no-probe` while the
gateway runs, the command that turns the hook on and saves its token, where the token is kept, the
check that the gateway listens only on loopback, the wait for the end of a run with a repeated
`Idempotency-Key`, and whether the key of a contact's session, with `hooks.allowRequestSessionKey`
on, keeps each contact's conversation apart. They are proven with a fake OpenClaw in the tests and
with a real one on a test machine, never in production.
For an OpenBot agent (C15): the sign-in on a port other than 28417, the delivery of a signed alert
through `signal.openbot.run` with the computer on and off, the refusal of a wrong secret and of a
deleted routine, and whether the chosen agent is woken. They are proven with a fake OpenBot in the
tests and with a real one only with the maintainer's yes.

Not yet written, and deliverables of Phase 1: the format of the channel's messages, the check of
rule 3, the exact content of the seal, the exact function of the verification code and the handling
of the credentials left over from an already handled restoration (C11). Also left for Phase 1 is the
way the hub checks the credential of a connector below the minimum version before refusing it: the
rule is decided ([decisoes/0030](decisoes/0030-conector-desatualizado.md)), the order of the
messages is missing (section 6, item 3).

## 8. Alternatives considered

**TLS 1.3 with a signed challenge, without Noise.** It is simpler to implement and is enough when
the proxy belongs to whoever installs. It is weaker in two common cases: an internal network without
TLS and a third-party proxy that terminates the TLS. It stayed as plan B, recorded in
[decisoes/0012-canal-cifrado-por-dentro.md](decisoes/0012-canal-cifrado-por-dentro.md).

**The device flow Hermes already has** (OAuth, RFC 8628). It installs nothing and puts no secret in
the chat. But the credential would be kept by Hermes without a swap with reuse detection, there is
no way to wake Hermes through it, and the hub would have to be an authorization server. It may
serve, later on, agents that only query.
Since 07/12/2026 (decision 0062, proposal), OAuth is the sign-in of agents of other platforms, not
of Hermes: for them the admin's approval in a panel session plays the role of the typed code, and
the credentials are kept as digests, rotated with reuse detection. *Approved word for word by the maintainer on 07/12/2026.*
