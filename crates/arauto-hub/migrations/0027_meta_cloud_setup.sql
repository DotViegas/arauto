-- Arauto hub: the official WhatsApp engine (Meta's Cloud API), its guided setup (decision 0057,
-- proposal, 28/11/2026). This migration brings only what the setup needs: no number of this kind
-- is used yet, and no Hermes sees anything of it.
--
-- engine: a second kind, `meta_cloud`. One engine per organization and kind: the engine of WAHA
-- keeps its rule of one per organization, and every query of WAHA names its kind. The columns of
-- WAHA (where the engine is, where it reaches the hub, its two secrets) stay required for WAHA and
-- are empty for the official engine, whose secrets live in engine_meta.
ALTER TABLE engine DROP CONSTRAINT engine_kind_check;
ALTER TABLE engine ADD CONSTRAINT engine_kind_check CHECK (kind IN ('waha', 'meta_cloud'));
ALTER TABLE engine DROP CONSTRAINT engine_organization_id_key;
ALTER TABLE engine ADD CONSTRAINT engine_one_per_kind UNIQUE (organization_id, kind);
ALTER TABLE engine ALTER COLUMN address DROP NOT NULL;
ALTER TABLE engine ALTER COLUMN events_url DROP NOT NULL;
ALTER TABLE engine ALTER COLUMN events_secret_enc DROP NOT NULL;
ALTER TABLE engine ADD CONSTRAINT engine_waha_has_its_fields CHECK (
    kind <> 'waha'
    OR (address IS NOT NULL AND events_url IS NOT NULL AND events_secret_enc IS NOT NULL));
ALTER TABLE engine ADD CONSTRAINT engine_meta_has_no_waha_fields CHECK (
    kind <> 'meta_cloud'
    OR (address IS NULL AND events_url IS NULL AND events_secret_enc IS NULL
        AND api_key_enc IS NULL AND origin = 'admin'));

-- engine_meta: what the official engine of an organization needs. The ids Meta gives (the business
-- portfolio, the app, the Messaging account, formerly the WhatsApp Business Account, and the phone
-- number) are not secrets. The access key of the hub and the app secret are long-lived secrets born at Meta:
-- sealed by the vault with the master key, never shown again. The webhook handle is the random
-- part of the address Meta calls: sealed (the guide shows the address again) and kept as a
-- SHA-256, which is how a call finds its engine. The verify value is a short-lived secret: only
-- its SHA-256, until verify_until.
CREATE TABLE engine_meta (
    engine_id               UUID   PRIMARY KEY,
    organization_id         UUID   NOT NULL,
    business_id             TEXT   CHECK (business_id ~ '^[0-9]{1,20}$'),
    app_id                  TEXT   CHECK (app_id ~ '^[0-9]{1,20}$'),
    messaging_account_id    TEXT   CHECK (messaging_account_id ~ '^[0-9]{1,20}$'),
    phone_number_id         TEXT   CHECK (phone_number_id ~ '^[0-9]{1,20}$'),
    api_version             TEXT   NOT NULL CHECK (api_version ~ '^v[0-9]{1,3}\.[0-9]$'),
    access_key_enc          BYTEA,
    access_key_set_at       BIGINT,
    access_key_ok_at        BIGINT,
    app_secret_enc          BYTEA,
    app_secret_set_at       BIGINT,
    app_secret_ok_at        BIGINT,
    webhook_handle_enc      BYTEA  NOT NULL,
    webhook_handle_digest   BYTEA  NOT NULL UNIQUE CHECK (octet_length(webhook_handle_digest) = 32),
    verify_digest           BYTEA  CHECK (octet_length(verify_digest) = 32),
    verify_until            BIGINT,
    verified_at             BIGINT,
    signed_event_at         BIGINT,
    config_version          BIGINT NOT NULL CHECK (config_version >= 1),
    created_at              BIGINT NOT NULL,
    changed_at              BIGINT NOT NULL,
    CHECK ((access_key_enc IS NULL) = (access_key_set_at IS NULL)),
    CHECK ((app_secret_enc IS NULL) = (app_secret_set_at IS NULL)),
    CHECK ((verify_digest IS NULL) = (verify_until IS NULL)),
    FOREIGN KEY (organization_id, engine_id) REFERENCES engine (organization_id, id),
    UNIQUE (organization_id, engine_id)
);

-- meta_setup_step: the progress of the guided setup, one row per step that was ever checked or
-- ticked. `observed_*` is what the hub saw in a check; `ticked` is only for a step the hub cannot
-- observe, and the guide says so. result_key names a fixed sentence of the program, never a text
-- of Meta. No secret here: no key, secret, verify value, PIN or code.
CREATE TABLE meta_setup_step (
    organization_id     UUID   NOT NULL,
    engine_id           UUID   NOT NULL,
    step                TEXT   NOT NULL CHECK (step IN (
                            'portfolio', 'app', 'app_secret', 'access_key', 'account',
                            'phone_number', 'template_key', 'webhook', 'app_subscribed',
                            'signed_event', 'payment', 'display_name', 'app_live',
                            'business_verification')),
    state               TEXT   NOT NULL CHECK (state IN (
                            'pending', 'observed_ok', 'observed_failed', 'ticked')),
    result_key          TEXT   CHECK (result_key ~ '^[a-z][a-z0-9_]{0,63}$'),
    checked_at          BIGINT,
    ticked_by           UUID,
    ticked_at           BIGINT,
    CHECK ((state = 'ticked') = (ticked_by IS NOT NULL AND ticked_at IS NOT NULL)),
    PRIMARY KEY (engine_id, step),
    FOREIGN KEY (organization_id, engine_id) REFERENCES engine_meta (organization_id, engine_id)
);

-- meta_event: a call of Meta's webhook whose signature checked, as it came, sealed with the key
-- of the organization. Nothing reads it yet (the use of official numbers comes later): it is kept
-- 14 days. meta_event_key: the keyed digest of what makes an event one (a message, or a status
-- of a message), so a retry of Meta is one event; kept 8 days, longer than Meta retries.
CREATE TABLE meta_event (
    id                  UUID   PRIMARY KEY,
    organization_id     UUID   NOT NULL,
    engine_id           UUID   NOT NULL,
    body_enc            BYTEA  NOT NULL,
    event_at            BIGINT,
    received_at         BIGINT NOT NULL,
    processed_at        BIGINT,
    FOREIGN KEY (organization_id, engine_id) REFERENCES engine_meta (organization_id, engine_id)
);
CREATE INDEX meta_event_received ON meta_event (organization_id, received_at);

CREATE TABLE meta_event_key (
    organization_id     UUID   NOT NULL,
    engine_id           UUID   NOT NULL,
    key_digest          BYTEA  NOT NULL CHECK (octet_length(key_digest) = 32),
    seen_at             BIGINT NOT NULL,
    PRIMARY KEY (engine_id, key_digest),
    FOREIGN KEY (organization_id, engine_id) REFERENCES engine_meta (organization_id, engine_id)
);
CREATE INDEX meta_event_key_seen ON meta_event_key (organization_id, seen_at);

INSERT INTO retention (table_name, days) VALUES ('meta_event', 14), ('meta_event_key', 8);
