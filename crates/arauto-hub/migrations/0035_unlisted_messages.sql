-- The messages WAHA keeps and leaves out of its list (decision 0070): a payment code sent as an
-- interactive message, a tap on a button. The hub keeps only what finds one again: its
-- identifier, sealed; the chat, as keyed digests; and the time. Never the text: a reading asks
-- the engine for it by the identifier. Only additions.
CREATE TABLE unlisted_message (
    id                  UUID PRIMARY KEY,
    organization_id     UUID   NOT NULL,
    number_id           UUID   NOT NULL,
    -- The identifier of the chat the message arrived under, and the other one the engine knows the
    -- same person by (a telephone and a hidden identifier), when it said it. Digests like
    -- chat_engine_id.id_digest: no row of `chat` is created for a message the number sent.
    chat_digest         BYTEA  NOT NULL CHECK (octet_length(chat_digest) = 32),
    other_chat_digest   BYTEA  CHECK (other_chat_digest IS NULL OR octet_length(other_chat_digest) = 32),
    -- Who wrote it (the number or not) and the identifier WhatsApp gave it.
    id_digest           BYTEA  NOT NULL CHECK (octet_length(id_digest) = 32),
    id_enc              BYTEA  NOT NULL,
    -- In milliseconds: the time of the engine, in whole seconds, and the arrival at the hub.
    sent_at             BIGINT NOT NULL,
    received_at         BIGINT NOT NULL,
    purge_at            BIGINT NOT NULL,
    FOREIGN KEY (organization_id, number_id) REFERENCES number (organization_id, id)
);
CREATE UNIQUE INDEX unlisted_message_one ON unlisted_message (number_id, chat_digest, id_digest);
CREATE INDEX unlisted_message_chat ON unlisted_message (number_id, chat_digest, sent_at);
CREATE INDEX unlisted_message_other_chat ON unlisted_message (number_id, other_chat_digest, sent_at)
    WHERE other_chat_digest IS NOT NULL;
CREATE INDEX unlisted_message_purge ON unlisted_message (purge_at);

INSERT INTO retention (table_name, days) VALUES ('unlisted_message', 30);
