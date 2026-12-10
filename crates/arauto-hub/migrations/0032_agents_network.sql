-- Agents of other platforms (OAuth), event delivery, the directory and the profile, instruction
-- notes, and the end of the follow mark (decisions 0062 to 0067).

-- The kind of line and the directory fields of a line.
ALTER TABLE hermes
    ADD COLUMN kind TEXT NOT NULL DEFAULT 'hermes'
        CONSTRAINT hermes_kind_known CHECK (kind IN ('hermes', 'openclaw', 'dot', 'grok', 'duet')),
    ADD COLUMN title TEXT
        CONSTRAINT hermes_title_text CHECK (title IS NULL OR (char_length(title) BETWEEN 1 AND 60 AND title !~ '[\u0001-\u001f\u007f-\u009f\u2028\u2029\u202a-\u202e\u2066-\u2069\U000e0000-\U000e007f]')),
    ADD COLUMN specialty TEXT
        CONSTRAINT hermes_specialty_text CHECK (specialty IS NULL OR (char_length(specialty) BETWEEN 1 AND 120 AND specialty !~ '[\u0001-\u001f\u007f-\u009f\u2028\u2029\u202a-\u202e\u2066-\u2069\U000e0000-\U000e007f]')),
    ADD COLUMN profile TEXT
        CONSTRAINT hermes_profile_text CHECK (profile IS NULL OR (char_length(profile) BETWEEN 1 AND 2000 AND profile !~ '[\u0001-\u001f\u007f-\u009f\u2028\u2029\u202a-\u202e\u2066-\u2069\U000e0000-\U000e007f]')),
    ADD COLUMN profile_set_at BIGINT,
    ADD COLUMN approver_hermes_id UUID,
    ADD COLUMN signin_open_at BIGINT;

ALTER TABLE hermes
    ADD CONSTRAINT hermes_profile_and_time CHECK ((profile IS NULL) = (profile_set_at IS NULL)),
    ADD CONSTRAINT hermes_approver_fk FOREIGN KEY (organization_id, approver_hermes_id)
        REFERENCES hermes (organization_id, id),
    ADD CONSTRAINT hermes_approver_only_oauth CHECK (approver_hermes_id IS NULL OR kind IN ('dot', 'grok', 'duet')),
    ADD CONSTRAINT hermes_approver_not_self CHECK (approver_hermes_id IS NULL OR approver_hermes_id <> id),
    ADD CONSTRAINT hermes_signin_only_oauth CHECK (signin_open_at IS NULL OR kind IN ('dot', 'grok', 'duet'));

CREATE FUNCTION hermes_kind_is_fixed() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF NEW.kind <> OLD.kind THEN
        RAISE EXCEPTION 'the kind of a line never changes';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER hermes_kind_is_fixed BEFORE UPDATE OF kind ON hermes
    FOR EACH ROW EXECUTE FUNCTION hermes_kind_is_fixed();

-- One sign-in of a platform agent, approved by an admin in the panel. Only digests are kept.
CREATE TABLE oauth_grant (
    id                  UUID    PRIMARY KEY,
    organization_id     UUID    NOT NULL REFERENCES organization (id),
    hermes_id           UUID    NOT NULL,
    client_id           TEXT    NOT NULL CHECK (char_length(client_id) BETWEEN 1 AND 4096),
    redirect_uri        TEXT    NOT NULL CHECK (char_length(redirect_uri) BETWEEN 1 AND 2048),
    code_challenge      TEXT    NOT NULL CHECK (code_challenge ~ '^[A-Za-z0-9_-]{43}$'),
    state               TEXT    NOT NULL CHECK (state IN ('coded', 'active', 'ended')),
    code_digest         BYTEA   NOT NULL UNIQUE CHECK (octet_length(code_digest) = 32),
    code_until          BIGINT  NOT NULL,
    code_used_at        BIGINT,
    approved_by         UUID    NOT NULL REFERENCES admin (id),
    approved_at         BIGINT  NOT NULL,
    ended_at            BIGINT,
    end_reason          TEXT    CHECK (end_reason IN ('replaced', 'revoked', 'removed', 'code_refused',
                                    'code_reused', 'code_expired', 'refresh_reused', 'refresh_expired')),
    UNIQUE (organization_id, id),
    FOREIGN KEY (organization_id, hermes_id) REFERENCES hermes (organization_id, id),
    CONSTRAINT oauth_grant_end_reason CHECK ((state = 'ended') = (end_reason IS NOT NULL)),
    CONSTRAINT oauth_grant_end_time CHECK ((state = 'ended') = (ended_at IS NOT NULL)),
    CONSTRAINT oauth_grant_active_used_code CHECK (state <> 'active' OR code_used_at IS NOT NULL),
    CONSTRAINT oauth_grant_coded_unused CHECK (state <> 'coded' OR code_used_at IS NULL)
);

-- At most one sign-in in course or active per line.
CREATE UNIQUE INDEX oauth_grant_one_live ON oauth_grant (hermes_id) WHERE state IN ('coded', 'active');

-- The access and refresh credentials of a grant, by the SHA-256 of the whole text.
CREATE TABLE oauth_credential (
    digest              BYTEA   PRIMARY KEY CHECK (octet_length(digest) = 32),
    organization_id     UUID    NOT NULL REFERENCES organization (id),
    grant_id            UUID    NOT NULL,
    kind                TEXT    NOT NULL CHECK (kind IN ('access', 'refresh')),
    state               TEXT    NOT NULL CHECK (state IN ('live', 'used', 'revoked')),
    expires_at          BIGINT  NOT NULL,
    created_at          BIGINT  NOT NULL,
    used_at             BIGINT,
    FOREIGN KEY (organization_id, grant_id) REFERENCES oauth_grant (organization_id, id),
    CONSTRAINT oauth_credential_used_is_refresh CHECK (kind = 'refresh' OR state <> 'used'),
    CONSTRAINT oauth_credential_used_time CHECK (state <> 'used' OR used_at IS NOT NULL)
);

CREATE INDEX oauth_credential_grant ON oauth_credential (grant_id);

-- A subscription of a platform agent to the event note.received. The secret is sealed with the
-- key of the organization; it is never shown, logged, audited or returned.
CREATE TABLE event_subscription (
    id                  UUID    PRIMARY KEY,
    organization_id     UUID    NOT NULL REFERENCES organization (id),
    hermes_id           UUID    NOT NULL,
    grant_id            UUID    NOT NULL,
    callback_url        TEXT    NOT NULL CHECK (callback_url LIKE 'https://%' AND char_length(callback_url) BETWEEN 9 AND 2048),
    secret_enc          BYTEA   NOT NULL,
    created_at          BIGINT  NOT NULL,
    refreshed_at        BIGINT  NOT NULL,
    expires_at          BIGINT  NOT NULL,
    UNIQUE (hermes_id, callback_url),
    FOREIGN KEY (organization_id, hermes_id) REFERENCES hermes (organization_id, id),
    FOREIGN KEY (organization_id, grant_id) REFERENCES oauth_grant (organization_id, id),
    CONSTRAINT event_subscription_life CHECK (expires_at > created_at)
);

CREATE INDEX event_subscription_expiry ON event_subscription (organization_id, expires_at);

-- Instruction notes. The position is computed at delivery, never stored on the notice.
ALTER TABLE notice
    ADD COLUMN instruction BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN thread_id UUID,
    ADD COLUMN event_done UUID[] NOT NULL DEFAULT '{}';

ALTER TABLE notice
    ADD CONSTRAINT notice_instruction_is_peer CHECK (kind = 'peer' OR (NOT instruction AND thread_id IS NULL));

ALTER TABLE peer_message
    ADD COLUMN instruction BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN outcome TEXT CHECK (outcome IN ('yes', 'no', 'done', 'not_done'));

-- The follow mark is absorbed by instruction notes (0065).
ALTER TABLE peer_link DROP CONSTRAINT peer_link_follow_needs_wake;
ALTER TABLE peer_link DROP COLUMN follow;

-- A platform agent is an actor of the audit.
ALTER TABLE audit DROP CONSTRAINT audit_actor_kind_check;
ALTER TABLE audit ADD CONSTRAINT audit_actor_kind_check
    CHECK (actor_kind IN ('admin', 'device', 'system', 'agent'));

-- The hub's list of instructions received (0064) and the chain (0066) read the audit.
CREATE INDEX audit_instruction_received ON audit
    (organization_id, (details->>'to_hermes_id'), at DESC)
    WHERE action = 'note.sent' AND details->>'instruction' = 'true';

CREATE INDEX audit_caused_by ON audit
    (organization_id, (details->>'caused_by'))
    WHERE action = 'note.sent' AND details ? 'caused_by';
