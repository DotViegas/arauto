-- Arauto hub: more than one official WhatsApp account in the same organization (decision 0061,
-- proposal).
--
-- engine: 0027 allowed one engine per organization and kind. WAHA keeps that rule, as a partial
-- unique index; the official engine (`meta_cloud`) may now have several rows per organization,
-- one per official account.
ALTER TABLE engine DROP CONSTRAINT engine_one_per_kind;
CREATE UNIQUE INDEX engine_one_waha_per_organization ON engine (organization_id)
    WHERE kind = 'waha';

-- engine_meta: an official account has a name the admin gives, in the format of an alias (1 to 32
-- lowercase letters, digits, hyphens and underscores, starting with a letter or a digit), unique
-- in the organization. The account a hub already has is named `main`.
ALTER TABLE engine_meta ADD COLUMN account_name TEXT;
UPDATE engine_meta SET account_name = 'main';
ALTER TABLE engine_meta ALTER COLUMN account_name SET NOT NULL;
ALTER TABLE engine_meta ADD CONSTRAINT engine_meta_account_name_format
    CHECK (account_name ~ '^[a-z0-9][a-z0-9_-]{0,31}$');
ALTER TABLE engine_meta ADD CONSTRAINT engine_meta_account_name_unique
    UNIQUE (organization_id, account_name);

-- Nothing is shared between accounts: two accounts cannot hold the same business portfolio, app
-- or Messaging account. Meta's ids are global, so the rule is too. A value not yet set is not a
-- value.
CREATE UNIQUE INDEX engine_meta_business_id ON engine_meta (business_id)
    WHERE business_id IS NOT NULL;
CREATE UNIQUE INDEX engine_meta_app_id ON engine_meta (app_id)
    WHERE app_id IS NOT NULL;
CREATE UNIQUE INDEX engine_meta_messaging_account_id ON engine_meta (messaging_account_id)
    WHERE messaging_account_id IS NOT NULL;

-- The steps of the guide (meta_setup_step), the templates (meta_template) and the events
-- (meta_event, meta_event_key) already belong to an engine, not to an organization: each account
-- has its own.
