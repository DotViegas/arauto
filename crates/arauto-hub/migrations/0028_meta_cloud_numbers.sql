-- Arauto hub: the official engine, second part (decision 0057): numbers on Meta's Cloud API,
-- their archive of messages, the cache of templates, and the move of a number from WAHA.
--
-- number: a number of the official engine has the phone number id of Meta and no session of
-- WAHA. Exactly one of the two. Quality, messaging limit and the state of the display name are
-- what supervision last read from Meta: shown, never enforced. Four states are of the official
-- engine only: `restricted` (Meta restricted the number or its account), `keys_refused` (Meta
-- refused the keys of the engine), `payment_problem` (Meta refused a send for the payment of the
-- account) and `not_registered` (Meta says the number is not on the Cloud API).
ALTER TABLE number ALTER COLUMN session_name DROP NOT NULL;
ALTER TABLE number ADD COLUMN phone_number_id TEXT CHECK (phone_number_id ~ '^[0-9]{1,20}$');
ALTER TABLE number ADD CONSTRAINT number_one_engine_identifier CHECK (
    (session_name IS NULL) <> (phone_number_id IS NULL));
CREATE UNIQUE INDEX number_phone_number_id ON number (phone_number_id)
    WHERE phone_number_id IS NOT NULL AND removed_at IS NULL;
ALTER TABLE number ADD COLUMN quality_rating TEXT
    CHECK (quality_rating IN ('GREEN', 'YELLOW', 'RED', 'NA'));
ALTER TABLE number ADD COLUMN messaging_limit TEXT
    CHECK (messaging_limit IN ('TIER_250', 'TIER_2K', 'TIER_10K', 'TIER_100K', 'UNLIMITED'));
ALTER TABLE number ADD COLUMN name_status TEXT CHECK (name_status ~ '^[A-Z_]{1,32}$');
ALTER TABLE number ADD COLUMN limits_seen_at BIGINT;
-- When Meta last registered the number for this hub (the PIN is never kept).
ALTER TABLE number ADD COLUMN registered_at BIGINT;
ALTER TABLE number DROP CONSTRAINT number_state_check;
ALTER TABLE number ADD CONSTRAINT number_state_check CHECK (state IN (
    'unpaired', 'pairing', 'connected', 'reconnecting', 'disconnected',
    'number_swapped', 'failed', 'removed', 'restricted', 'keys_refused', 'payment_problem',
    'not_registered'));

-- chat: when the contact last wrote, as the hub saw it on an official number: the hint of
-- Meta's 24-hour window (`window_open_until`), never a promise.
ALTER TABLE chat ADD COLUMN last_inbound_at BIGINT;

-- message_archive: the messages of official numbers, the only place they can be read from
-- (Meta has no history API). Inbound from the webhook, outbound from the hub's own sends, the
-- delivery of each from the statuses. The content is third-party text, sealed with the key of
-- the organization; Meta's message id is kept only as a keyed digest and, sealed, to answer
-- and react. Purged with the retention of `message_archive`.
CREATE TABLE message_archive (
    id                  UUID   PRIMARY KEY,
    organization_id     UUID   NOT NULL,
    number_id           UUID   NOT NULL,
    chat_id             UUID   NOT NULL,
    id_digest           BYTEA  NOT NULL CHECK (octet_length(id_digest) = 32),
    meta_id_enc         BYTEA  NOT NULL,
    direction           TEXT   NOT NULL CHECK (direction IN ('in', 'out')),
    kind                TEXT   NOT NULL CHECK (kind IN (
                            'text', 'image', 'document', 'audio', 'video', 'sticker',
                            'location', 'contacts', 'reaction', 'template', 'other')),
    body_enc            BYTEA  NOT NULL,
    at                  BIGINT NOT NULL,
    hermes_id           UUID   REFERENCES hermes (id) ON DELETE SET NULL,
    delivery            TEXT   CHECK (delivery IN ('accepted', 'sent', 'delivered', 'read', 'failed')),
    delivery_at         BIGINT,
    error_code          TEXT   CHECK (error_code ~ '^AR-[0-9]{3}$'),
    created_at          BIGINT NOT NULL,
    purge_at            BIGINT NOT NULL,
    FOREIGN KEY (organization_id, chat_id) REFERENCES chat (organization_id, id),
    FOREIGN KEY (organization_id, number_id) REFERENCES number (organization_id, id),
    CHECK ((direction = 'out') = (delivery IS NOT NULL)),
    CHECK (error_code IS NULL OR delivery = 'failed')
);
CREATE UNIQUE INDEX message_archive_digest ON message_archive (number_id, id_digest);
CREATE INDEX message_archive_chat ON message_archive (chat_id, at DESC);
CREATE INDEX message_archive_purge ON message_archive (purge_at);

INSERT INTO retention (table_name, days) VALUES ('message_archive', 30);

-- meta_template: the templates of a Messaging account, as supervision last read them from
-- Meta. Business-written text, approved by Meta: data, shown to a Hermes as a tool result.
CREATE TABLE meta_template (
    organization_id     UUID   NOT NULL,
    engine_id           UUID   NOT NULL,
    name                TEXT   NOT NULL CHECK (char_length(name) BETWEEN 1 AND 512 AND name ~ '^[a-z0-9_]+$'),
    language            TEXT   NOT NULL CHECK (language ~ '^[a-z]{2,3}(_[A-Z]{2})?$'),
    category            TEXT   NOT NULL CHECK (category IN ('MARKETING', 'UTILITY', 'AUTHENTICATION')),
    status              TEXT   NOT NULL CHECK (status ~ '^[A-Z_]{1,32}$'),
    parameter_format    TEXT   NOT NULL CHECK (parameter_format IN ('positional', 'named')),
    header              TEXT   NOT NULL CHECK (header IN ('none', 'text', 'image', 'other')),
    usable              BOOLEAN NOT NULL,
    body                TEXT   NOT NULL CHECK (char_length(body) <= 1024),
    body_variables      INTEGER NOT NULL CHECK (body_variables BETWEEN 0 AND 64),
    variable_names      TEXT[] NOT NULL,
    footer              TEXT   CHECK (char_length(footer) <= 60),
    quality             TEXT   CHECK (quality IN ('GREEN', 'YELLOW', 'RED', 'UNKNOWN')),
    fetched_at          BIGINT NOT NULL,
    PRIMARY KEY (engine_id, name, language),
    FOREIGN KEY (organization_id, engine_id) REFERENCES engine_meta (organization_id, engine_id)
);
-- When the cache of templates of an engine was last refreshed, and last refreshed for a miss
-- (at most one such refresh per engine every 30 seconds).
ALTER TABLE engine_meta ADD COLUMN templates_at BIGINT;
ALTER TABLE engine_meta ADD COLUMN templates_miss_at BIGINT;

-- meta_event: handled now, in the transaction that records it. A handled event is purged with
-- its retention after it was handled; one never handled, after 14 days.
UPDATE retention SET days = 2 WHERE table_name = 'meta_event';

-- meta_setup_step: the test message of the guide (mission 8): sent from Meta's test number to
-- a telephone the admin types (never kept), done when the contact's answer arrives.
ALTER TABLE meta_setup_step DROP CONSTRAINT meta_setup_step_step_check;
ALTER TABLE meta_setup_step ADD CONSTRAINT meta_setup_step_step_check CHECK (step IN (
    'portfolio', 'app', 'app_secret', 'access_key', 'account', 'phone_number', 'template_key',
    'webhook', 'app_subscribed', 'signed_event', 'payment', 'display_name', 'app_live',
    'business_verification', 'test_message'));
