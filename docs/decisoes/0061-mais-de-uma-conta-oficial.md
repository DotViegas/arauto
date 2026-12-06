# 0061 — More than one official account in the same organization

**Status:** proposal, built · **Date:** 05/12/2026. Asked by the maintainer: a second official account (another business portfolio at Meta) beside the first, in the same hub. The design was proposed by his assistant and approved by him as part of the plan; the prototype of the screen was approved by him. **Built on 05/12/2026 and covered by automatic tests against a fake Meta; not tried on a real Meta account.** No hub version is claimed for it.

## Why it exists

[0057](0057-a-api-oficial-do-whatsapp-como-segundo-motor.md) allowed one engine per organization and kind, so one official account. A second business needs its own portfolio, app, keys, billing and limits, and its numbers must never use the first account's keys.

## Decision

1. **An official account is an engine of kind `meta_cloud`** with an `account_name` the admin gives (same format as an alias: 1 to 32 lowercase letters, digits, hyphens and underscores, starting with a letter or a digit), unique in the organization. The account the installation already has is named `main`. WAHA keeps one engine per organization.
2. **Nothing is shared between accounts.** No two official accounts of the hub, in any organization, hold the same business portfolio, app or Messaging account: Meta's ids are global, so the rule is too. The phone number id of Meta's test number is held by one account of an organization only: the guide refuses to save it in a second account of the same organization, and says which account holds it. Each account has its own access key, app secret, webhook address, verify value, setup steps, events and template cache.
3. **A number uses only its account.** Every send, read, file, template and check of a number takes the key of the engine the number belongs to, never "the" engine of the organization.
4. **A path that names no account serves the only account.** The command without `--account`, and a guide address with no account, serve the only account. With more than one, the command refuses without `--account`, and the panel opens the window of the accounts. Inside the hub, the repository functions that are organization-wide serve the account `main`, else the oldest; a path that has a number always uses the number's account.
5. **Supervision and limits per account.** The messaging limit and the templates are read per account. An account is shown as "ready" when its keys are accepted and a template is approved, as "setting up" or as "keys refused".
6. **Panel and command.** The panel lists the accounts in a window, "Official accounts", opened by "Connect WhatsApp (official · Meta)"; the account is in every route and form of the guide, and each guide names its account. The last stage, Number, brings a number either as a new number (17 missions in all) or by moving one from WAHA (18). The command takes `--account NAME` (needed when there is more than one) and has `official account list|add|remove`.
7. **Removal.** An account is removed only when no number, not even a removed one, ever belonged to it (a removed number still names its account, by a foreign key). Its sealed keys, webhook handle, setup steps, templates and events are erased, and one security event is recorded. Meta keeps the portfolio, the app, the Messaging account and the app's webhook subscription.
8. **Upgrade, migration 0031.** Take the backup first, as for every migration. The migration creates unique indexes on the three Meta ids over the whole hub, so on a hub where two organizations already hold the same id the migration fails and the hub does not start. Before upgrading, check:

   ```sql
   SELECT business_id FROM engine_meta WHERE business_id IS NOT NULL GROUP BY 1 HAVING count(*) > 1;
   ```

   and the same for `app_id` and `messaging_account_id`. If a query returns rows, clear the id in one of the organizations before upgrading. **Rollback** is restoring the backup taken before 0031: migrations only go forward, and an older build refuses a database that has 0031. Restoring loses everything written after the backup, accounts added since included.

## What is not guaranteed

- Meta's screens and rules for a second portfolio were not walked; the guide's paths are the ones checked for the first account.
- The webhook of every account arrives at the same address of the hub, told apart only by the random part of the address.
- Meta ids are unique across the whole hub. An admin who pastes an id that another organization already holds learns that it is used elsewhere in the hub, from a generic refusal. The first organization to paste an id holds it, so an admin can block another organization by claiming its id first.
- Not tried on a real Meta account.

## Alternatives considered

- **A second organization in the same hub.** It would split the panel, the admins and the Hermes.
- **Several Messaging accounts under one app and one key.** It would keep the businesses under the same portfolio, billing and limits, which is what the second account is meant to avoid.
- **Unique per organization only.** One app has one webhook address, so two organizations could not both receive its events.

## Consequences

Migration 0031 (backup before it; going back means restoring that backup, [03](../03-arquitetura.md), section 8); dated notes on [0057](0057-a-api-oficial-do-whatsapp-como-segundo-motor.md) and [0014](0014-traga-o-seu-motor.md); docs [03](../03-arquitetura.md), [05](../05-modelo-de-ameacas.md), [06](../06-modelo-de-dados.md), [07](../07-telas.md), [10](../10-maquinas-de-estado.md) and [12](../12-roteiro.md); the index of the decisions. `docs/04` is not changed by this decision: it speaks of the keys of an official engine.
