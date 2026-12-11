# Arauto on Easypanel

The hub and its database as one Compose service of Easypanel, set up on its screens: no terminal
on the server for the first access.

| File | What it is |
|---|---|
| [`compose.yaml`](compose.yaml) | The hub and PostgreSQL 16, with the volumes and the networks. |
| [`compose.engine.yaml`](compose.engine.yaml) | **Not tried yet.** The same, and the WhatsApp engine as a third service. See "The recipe that brings the engine" below. |
| [`defaults.env`](defaults.env) | The values the recipe starts with. What you set in Environment wins. |

## What is left to prove

**Followed from start to end on 14/11/2026, on Easypanel 2.38.0,** by the maintainer of the
project, on a server where the service and its volumes had been removed first: the service
created on the screens, the image built from the repository, the first access with the code of
the log, a passkey registered by a real browser, the password of the database replaced by the
hub, and two Hermes connected, one on Linux and one on Windows. Two things went wrong on the way
and are now in the steps below: the protocol of the destination of the domains, and the volumes
of an earlier install. One run, on one server and one version of Easypanel.

What was observed on the screens is in
[`referencia/easypanel-fatos.md`](../../referencia/easypanel-fatos.md): the Logs lines go from the
oldest to the newest and the viewer has no search; the Open button points to the primary domain,
and a "Make primary" star exists; a Console button exists. Nobody has seen yet:

- what the Console of a Compose service opens (the guide gives another way);
- whether the Logs screen colors lines;
- a template of Easypanel in JSON for this recipe.

Seen on 14/11/2026, on a service created from zero: Easypanel built the image from the repository;
the panel's domain was made the primary one and the Open button followed it; and a new Compose
service came with a domain of its own on port 80, already primary, which has to be edited or
replaced. Destroying the service left its volumes on the server.

The first use is the test.

## 1. Choose the two names

The hub answers on two addresses, and they have to be two different names:

- **The connectors' name** (`ARAUTO_PUBLIC_URL`): where the connectors arrive. The image behind it
  serves the connector for Linux x86_64, Windows x86_64 and macOS (arm64 and x86_64); the Windows
  and macOS files were compiled and linked and never run (14/11/2026).
- **The panel's name** (`ARAUTO_PANEL_URL`): where you open the panel in a browser.

**For real use, give the panel a name of your own,** such as `https://arauto-panel.example.org`.
A passkey is bound to the address of the panel: it stops working if that address changes, and
moving to another name means registering another passkey, with a code from the command.

The domain that Easypanel creates by itself for the service works for a test, but it binds the
passkey to the DNS of the provider of Easypanel and to the names of the project and of the
service: renaming either one is the same as changing the address.

## 2. Create the service

1. In a project of Easypanel, create a service of the type **Compose**.
2. In **Source**, choose **Git**: the address of the repository, the branch, and
   `deploy/easypanel/compose.yaml` as the path of the Compose file. Easypanel builds the image of
   the hub from the repository (a few minutes the first time).
3. In **Environment**, turn on **Create .env file** and set the two addresses, with `https://`
   and only the name:

   ```
   ARAUTO_PUBLIC_URL=https://arauto.example.org
   ARAUTO_PANEL_URL=https://arauto-panel.example.org
   ```

   Nothing here is a secret.
4. In **Domains**, point each name to the service `hub`:

   | Name | Port of `hub` | What arrives |
   |---|---|---|
   | the one of `ARAUTO_PANEL_URL` | `8445` | the panel |
   | the one of `ARAUTO_PUBLIC_URL` | `8443` | the connectors and the download of the connector |

   Port `8444` gets no domain: it is the internal one, for the WhatsApp engine.

   **Leave the protocol of the destination as HTTP,** on both domains. Easypanel serves the
   public side over HTTPS by itself; inside the server the hub speaks plain HTTP, and the channel
   of the connectors has its own encryption on top. With HTTPS chosen as the protocol of the
   destination, both addresses answer "Internal Server Error" while the hub is healthy (seen on
   14/11/2026).

   **Observed on Easypanel 2.38.0:** the **Open** button points to the primary domain of the
   service (the one with the filled star), and with two domains it pointed to the first one
   created. Create the panel's domain (`hub:8445`) first, or press its star ("Make primary"), so
   the button lands on the panel ("Make primary" asks for a confirmation). **If it does not,** open the address of the panel directly in the
   browser: it works the same. A connector's domain opened by mistake answers a short text that
   says it is for the connectors and that the panel has its own address. Until the change of that
   text is approved (decision 0040, pending decision 5), its last line says to point that domain to
   the port of the panel: **do not do it.** It takes the domain away from the connectors. Make the
   panel's domain the primary one, or open the panel's address directly.
5. **Deploy.**

## 3. First access

1. In the Overview of the service, choose `hub` in the logs (the **Logs** button in the header
   shows the same lines merged) and scroll to the bottom: Easypanel has no search in
   its Logs, and the latest block is the last one. Take the code of the block with the **latest
   time**. A new hub says "the database was empty: the hub installed
   itself" and then writes, and writes again every 10 minutes, a block like this one (the time
   is UTC):

   ```
   === ARAUTO FIRST ACCESS (YYYY-MM-DD HH:MM:SS UTC) ===
   Welcome! Your Arauto hub is installed and waiting for its first admin.
   INSTALLATION CODE: <the code>
   Open: https://arauto-panel.example.org
   Type the code there and create your passkey.
   The code has no time limit and works once.
   Each restart writes a new one: use the block with the latest time.
   === end of ARAUTO FIRST ACCESS ===
   ```

   The code has no time limit and works once: creating the first passkey spends it, and each
   restart of the hub writes a new one. It is a secret while it lasts: do not paste it in a chat
   or in a report.

   Cannot open the Logs? Run the same command (see "Lost the passkey?" below): its code cancels
   the one in the log.
2. **Open** the address of the panel. The page that comes is step 1 of 3: paste the code in the
   field and continue.
3. **Step 2: create your passkey.** The page shows the address the passkey will work at; the
   device asks for the fingerprint, the face or the PIN, or your password manager does. If you
   leave the page, type the same code again: it is only spent when the passkey is created.
4. **Step 3: check the installation.** The panel opens a window that shows how the hub saw its
   own installation, and changes nothing. The same rows come with `arauto-hub admin check`.

At the creation of the first passkey the hub also replaces the password of its database with one
nobody sees, kept in its data folder.

**Lost the passkey?** Run `arauto-hub admin panel code` on the server of the hub: it issues a
code valid for 10 minutes, which opens the registration of another passkey. It also cancels the
code that is in the log. Where to run it:

- **In the console of the service `hub`, if Easypanel offers one for a Compose service**
  (not checked);
- or **over SSH on the server**: find the container with `docker ps --filter name=hub` and run
  `docker exec -it <that container> arauto-hub admin panel code`.

## 4. The address of Meta's webhook (official WhatsApp engine, proposal)

Only for the official WhatsApp engine, Meta's Cloud API (decision 0057, a proposal). Without it
the hub works as before: the port stays closed.

Meta calls the hub at an address of its own, on a third name: never the connectors' name and never
the panel's. `compose.yaml` already names the port, `8446`; it opens only when its address is set.

1. In **Environment**, add the address, with `https://` and only the name:

   ```
   ARAUTO_WEBHOOK_URL=https://arauto-meta.example.org
   ```

2. In **Domains**, point that name to the service `hub`, port **`8446`**, with the protocol of the
   destination left as **HTTP**, like the other two.
3. **Deploy.** The log of `hub` says "the port of Meta's webhook is listening". Without the address
   it says the port is off until `ARAUTO_WEBHOOK_URL` is set.

That port answers only `GET` and `POST /v1/meta/{handle}`: every other address gets an empty 404.
The guided setup of the panel (or `arauto-hub admin whatsapp official webhook`) shows the whole
address to paste into Meta. Not checked on Easypanel yet: the third domain and its port were
written from the steps of the other two.

## 5. The address of the agents of other platforms (Dot, Grok Bot, Claude Duet; proposal)

Only for the agents that live on another platform and sign in to the hub by OAuth (decision 0062).
Without it the hub works as before: the port stays closed, and the panel shows those three kinds as
"Not available yet".

The platforms call the hub at an address of their own: never the connectors' name, the panel's or
Meta's. Use one more name under the same domain as the other names of this installation, like
`arauto-agents.example.org` beside `arauto-panel.example.org`. `compose.yaml` already names the
port, `8447`; it opens only when its address is set. With `compose.engine.yaml`, add
`ARAUTO_LISTEN_AGENTS=0.0.0.0:8447` in **Environment** too: without it the hub does not start.

1. In **Environment**, add the address, with `https://` and only the name:

   ```
   ARAUTO_AGENTS_URL=https://arauto-agents.example.org
   ```

2. In **Domains**, point that name to the service `hub`, port **`8447`**, with the protocol of the
   destination left as **HTTP**, like the others. When the name is under the domain Easypanel
   gives the server, nothing is needed in DNS; under a domain of your own, its name must reach the
   server first, as for the other names.
3. **Deploy.** The log of `hub` says "the port of the agents of other platforms is listening".
   Without the address it says the port is off until `ARAUTO_AGENTS_URL` is set.

Then, in the panel, **AI agents** > **Connect an agent** offers Dot, Grok Bot and Claude Duet. A
Claude Duet line has an "Add to Claude" link with this address already filled in; every sign-in
still ends on the approval page of the panel.

To close the port again: remove the line from Environment, **Deploy**, and remove the domain. The
lines, their sign-ins and the audit stay: to end a sign-in for good, revoke it or remove the line in
the panel. Not checked on Easypanel yet: the fourth domain and its port were written from the steps
of the others.

## Installing again from zero

Destroying the service on its screen does **not** remove its two volumes, the one of the data
folder and the one of the database. A service created again with the same name in the same project
takes them back: the hub comes up with the old database, the old passkey and the old key of the
hub, and the welcome page of the first access does not appear.

To start from zero, after destroying the service and before creating it again, remove the two
volumes on the server (seen on 14/11/2026; the names carry the project and the service):

```
docker volume ls | grep arauto
docker volume rm <project>_<service>_arauto-data <project>_<service>_arauto-postgres
```

This erases the database and the data folder for good: the passkeys, every Hermes, the audit and
the master key. A Hermes that was connected to the old hub keeps a connector that only trusts the
old key: it has to leave first (`arauto-connector leave`, or `leave --local` when the hub is
already gone) and be connected again with a new invite.

## The recipe that brings the engine (not tried yet)

[`compose.engine.yaml`](compose.engine.yaml) is a second recipe, written for
[decision 0052](../../docs/decisoes/0052-a-instalacao-traz-o-motor.md). It has **never run on an
Easypanel**: it is a proposal until a manual run on a test server, with a test number, records
what it does. `compose.yaml` is not changed by it and stays the recipe where you bring your own
engine.

Use it by typing `deploy/easypanel/compose.engine.yaml` as the path of the Compose file in
**Source**; everything else in "Create the service" is the same. It adds:

- A service `engine`: the image of the engine's author, pinned by tag and digest
  (`devlikeapro/waha:gows-2026.10.1@sha256:1f7f...`, amd64 only), with no published port and no
  domain. Give it no domain in Domains.
- The key of the engine is drawn by the hub. The engine gets only its SHA-512 digest, in a file
  of a volume the hub writes and the engine mounts read-only (`arauto-engine-digest`). The key
  itself never appears on a screen or in a log. The hub variables `ARAUTO_ENGINE_URL`,
  `ARAUTO_ENGINE_EVENTS_URL` and `ARAUTO_ENGINE_DIGEST_DIR` are set by the recipe, all three
  together; do not set them in Environment.
- Two more volumes, so four in all: `arauto-engine-digest` and `arauto-engine-sessions`. The
  second one holds the WhatsApp sessions of the paired numbers.
- A network `engine` shared only by the hub and the engine, with no fixed name, so two
  installations never share it. It is not internal: the engine has to reach WhatsApp.

How the engine starts: it waits for the digest file. Until the hub has written it, the engine
container is up and only a line in its log says it is waiting; the engine itself is not started
and its port is not open. When the file appears and has exactly the format of a digest, the
engine starts. A file that is there and is not a digest of that format, a link instead of a file,
or one of the switches that let calls in without a key (`WAHA_NO_API_KEY`,
`WHATSAPP_API_KEY_EXCLUDE_PATH`) makes the container exit, and Easypanel restarts it. The engine
service waits for the health of the hub (`depends_on`), without restarting when the hub does.

### Upgrading, and an installation that already has an engine

- **Do not switch an installation that already has an engine typed by an admin.** The hub never
  replaces an engine address an admin set, and writes no digest for it: the new `engine` service
  would wait for ever, after a download of about 0.7 GiB. Switching the Source file also takes the
  hub off the fixed network `arauto-engine` of the old recipe, so the engine you brought would
  stop being reachable by the hub.
- **A version with a new migration:** a Deploy of a version that needs a migration leaves the hub
  restarting until `arauto-hub migrate --i-have-a-backup` is run (see "What is not guaranteed").
  The engine service waits for a healthy hub, so with this recipe it is probably created and not
  started on that Deploy: run the migration, then Deploy again. Not checked.
- **Raising the pinned version** needs a backup of the sessions volume first (engine stopped);
  a rollback after the engine migrated its store was not checked. The copy holds the credentials
  of the numbers: keep it like the master key.

### What is not guaranteed in this recipe

- **Not tried on a real Easypanel.** Nothing below was observed there: the shared volume between
  two services, the `entrypoint:` override, the ownership of the new volume, the start order, and
  the engine reading the digest file are all proposals. The wrapper was only read through by hand
  and run in a shell on a Windows machine, not in the image.
- **The engine is an unofficial WhatsApp client.** Its author's terms and WhatsApp's apply, and
  a number can be banned.
- **A root container of a third party runs beside the hub.** The image has no `User`. It can
  reach the internal ports of the hub (8443, 8444 and, here, 8445 of the panel) without going
  through the proxy.
- **The engine is reachable although no port is published:** from the host through its bridge
  address, and from every container on its network. The key is still required. Whether Easypanel
  also attaches the engine or the hub to its shared network is not known; if it does, other
  projects' containers could reach the engine, and the name `engine` could resolve to a container
  that is not this one. Before real use, check from inside the hub that `getent hosts engine`
  gives one address, and from the engine that `getent hosts hub` gives one.
- **Memory and disk.** The author recommends at least 2 CPU and 4 GB of memory for the engine,
  even for one session. On a throwaway container of the image (18/11/2026), idle, without a
  number paired, it used about 417 MiB; the image is about 3.2 GB on disk and about 0.7 GiB to
  download. The recipe sets no memory limit. The memory of the hub and of PostgreSQL was not
  measured.
- **arm64 was not tested.** The pinned digest is the amd64 image.
- **Restart and Stop on Easypanel act on every container of the service,** the engine included.
  The engine reads its key only when it starts, so after the hub draws or changes the key the
  engine has to be restarted.
- **A kept sessions volume carries sessions the hub does not know.** Destroying the service
  keeps its volumes; a service created again with the same name takes them back, and the engine
  restarts the WhatsApp sessions it finds there. Their numbers stay connected and the new hub
  does not see them. Log the numbers out in the panel before destroying, and remove the four
  volumes (`arauto-data`, `arauto-postgres`, `arauto-engine-digest`, `arauto-engine-sessions`)
  to start from zero. Nothing in the recipe detects this.
- **The engine's settings are pinned:** its dashboard, swagger, apps, metrics, debug endpoints
  and QR in the log are off, and its access log is set to `debug`, so that the lines that carry
  phone numbers do not appear at the default `info`. That last effect is a reading of the
  engine's source, not observed in this recipe.
- Beyond that, everything in "What is not guaranteed" below holds here too.

## What to check

The window of step 3 (`/installation` in the panel) and the command `arauto-hub admin check`
show most of this by themselves: the addresses, the password of the database, the connector, the
data folder and the engine. What they cannot see from inside:

| What | How |
|---|---|
| The connectors do not reach the panel | `https://` + the name of the connectors + `/sign-in` answers 404. |
| The panel does not answer on another name | The panel opened by any other address answers 421. |
| The address of each connector is the real one | The window of step 3 shows the address the hub sees you at. If it is not yours, or the log of the hub has the line "a connection that is not from a trusted proxy brought X-Forwarded-For", put the address it shows in `ARAUTO_TRUSTED_PROXIES`, in Environment, and deploy again. |
| The database has no port outside | Nothing in Domains points to `postgres`. |

## What is not guaranteed

- **Proposal, not checked on Easypanel:** the console, the templates and
  the colors of the Logs screen (see "What is left to prove"; the rest is in
  [`referencia/easypanel-fatos.md`](../../referencia/easypanel-fatos.md)).
- Until the first passkey, the database has the password written in `compose.yaml`, the same for
  every installation. Only what is on the network of this composition reaches the database in
  that interval.
- Before the first passkey, the installation code has no time limit: whoever reads the output of
  the start of the hub, in any copy (the log storage, a log shipper, a picture, a pasted excerpt),
  can register the first passkey until you do. Whoever can read those logs inside Easypanel
  usually controls the service already; a copy taken outside does not.
- The hub writes the code again every 10 minutes, so the log storage keeps many copies. They all
  die together at the first passkey or at the next start of the hub.
- Between typing the code and creating the passkey the code still serves: whoever sees it in that
  interval can open a registration too, and the first passkey registered wins.
- The entry page tells an anonymous visitor whether the hub already had its first access.
- A restart cancels the code in force; a code copied before it is refused, and the refusal does
  not say why.
- The ceilings of attempts are per address (30 a minute) plus a larger one for everyone together
  (600 for codes, 120 for passkey challenges), tested on 13/11/2026 against a test hub. Behind a
  proxy that is not trusted every request carries the address of the proxy and the ceiling is
  shared again; and enough addresses together can still fill the ceiling for everyone: a flood
  can delay the entry while it lasts.
- **Two versions of the hub must not serve the same database at once.** To upgrade, stop the old
  hub and then start the new one. The mark of the first access is written by the newer version; if
  an older one kept a passkey meanwhile, the start of the newer one repairs the mark by itself, but
  an overlap is still not supported.
- The first access ends with a person: creating a passkey needs a phone or a computer with a fingerprint, a
  face or a PIN.
- The panel is open to the internet at its address. It is entered with a passkey, but the passkey
  is asked at the entry and not again on each action: whoever has the panel session open acts
  while it lasts ([decision 0040](../../docs/decisoes/0040-painel-dentro-do-hub.md)).
- The data folder now holds the password of the database beside the master key. Losing that
  volume loses both; the backup of the database still does not carry them.
- A migration is never applied by the start. To update a hub that has data: back up the
  database, and run `arauto-hub migrate --i-have-a-backup` in the console of the service (not
  checked for Compose) or with `docker exec` over SSH, before the new version serves.
- While it is valid, the code lives in the memory of the hub process.
- A passkey is bound to `ARAUTO_PANEL_URL`: on a name in the Easypanel zone it depends on the DNS
  of the provider of Easypanel and on the names of the project and of the service; moving to
  another name means registering another passkey with a code from the command. For real use, a
  name of your own.
