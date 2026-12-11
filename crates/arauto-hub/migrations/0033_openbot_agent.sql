-- OpenBot as a kind of agent: its line, the note alert the admin sets in the panel, and the list
-- of the agents of OpenBot with the one chosen to receive the notes (decision 0068).

-- The kind of line openbot, an agent that signs in with OAuth.
ALTER TABLE hermes DROP CONSTRAINT hermes_kind_known;
ALTER TABLE hermes DROP CONSTRAINT hermes_approver_only_oauth;
ALTER TABLE hermes DROP CONSTRAINT hermes_signin_only_oauth;
ALTER TABLE hermes
    ADD CONSTRAINT hermes_kind_known
        CHECK (kind IN ('hermes', 'openclaw', 'dot', 'grok', 'duet', 'openbot')),
    ADD CONSTRAINT hermes_approver_only_oauth
        CHECK (approver_hermes_id IS NULL OR kind IN ('dot', 'grok', 'duet', 'openbot')),
    ADD CONSTRAINT hermes_signin_only_oauth
        CHECK (signin_open_at IS NULL OR kind IN ('dot', 'grok', 'duet', 'openbot'));

-- The list of the agents of an OpenBot line and the one that receives the notes. The ids and
-- the text come from outside: they are only ever shown escaped in the panel.
ALTER TABLE hermes
    ADD COLUMN team_sender_id TEXT
        CONSTRAINT hermes_team_sender_id CHECK (team_sender_id IS NULL OR team_sender_id ~ '^[A-Za-z0-9_-]{1,64}$'),
    ADD COLUMN team_received_at BIGINT,
    ADD COLUMN team_orchestrator_id TEXT
        CONSTRAINT hermes_team_orchestrator_id CHECK (team_orchestrator_id IS NULL OR team_orchestrator_id ~ '^[A-Za-z0-9_-]{1,64}$'),
    ADD COLUMN team_lost_name TEXT
        CONSTRAINT hermes_team_lost_name CHECK (team_lost_name IS NULL OR (char_length(team_lost_name) BETWEEN 1 AND 80 AND team_lost_name !~ '[\u0001-\u001f\u007f-\u009f\u2028\u2029\u202a-\u202e\u2066-\u2069\U000e0000-\U000e007f]')),
    ADD COLUMN alert_off_at BIGINT;

ALTER TABLE hermes
    ADD CONSTRAINT hermes_team_only_openbot CHECK (kind = 'openbot' OR (team_sender_id IS NULL
        AND team_orchestrator_id IS NULL AND team_lost_name IS NULL AND alert_off_at IS NULL)),
    ADD CONSTRAINT hermes_team_sender_and_time CHECK ((team_sender_id IS NULL) = (team_received_at IS NULL)),
    ADD CONSTRAINT hermes_team_choice_needs_list CHECK (team_sender_id IS NOT NULL
        OR (team_orchestrator_id IS NULL AND team_lost_name IS NULL));

CREATE TABLE agent_team (
    organization_id     UUID    NOT NULL REFERENCES organization (id),
    hermes_id           UUID    NOT NULL,
    agent_id            TEXT    NOT NULL CHECK (agent_id ~ '^[A-Za-z0-9_-]{1,64}$'),
    name                TEXT    NOT NULL CHECK (char_length(name) BETWEEN 1 AND 80 AND name !~ '[\u0001-\u001f\u007f-\u009f\u2028\u2029\u202a-\u202e\u2066-\u2069\U000e0000-\U000e007f]'),
    title               TEXT    NOT NULL CHECK (char_length(title) <= 120 AND title !~ '[\u0001-\u001f\u007f-\u009f\u2028\u2029\u202a-\u202e\u2066-\u2069\U000e0000-\U000e007f]'),
    description         TEXT    NOT NULL CHECK (char_length(description) <= 300 AND description !~ '[\u0001-\u001f\u007f-\u009f\u2028\u2029\u202a-\u202e\u2066-\u2069\U000e0000-\U000e007f]'),
    position            INTEGER NOT NULL CHECK (position BETWEEN 0 AND 199),
    PRIMARY KEY (hermes_id, agent_id),
    UNIQUE (hermes_id, position),
    FOREIGN KEY (organization_id, hermes_id) REFERENCES hermes (organization_id, id)
);

-- The note alert of an OpenBot line: a subscription the admin sets in the panel, with the
-- address of a routine of OpenBot and its signing secret. It belongs to the line, not to a
-- sign-in, has no challenge and no end, and stops when the routine answers that it was deleted
-- or refused the signature.
ALTER TABLE event_subscription
    ADD COLUMN origin TEXT NOT NULL DEFAULT 'mcp' CHECK (origin IN ('mcp', 'panel')),
    ADD COLUMN stopped_reason TEXT CHECK (stopped_reason IN ('deleted', 'refused')),
    ADD COLUMN stopped_at BIGINT,
    ALTER COLUMN grant_id DROP NOT NULL;

ALTER TABLE event_subscription
    ADD CONSTRAINT event_subscription_grant_by_origin CHECK ((origin = 'panel') = (grant_id IS NULL)),
    ADD CONSTRAINT event_subscription_panel_address CHECK (origin = 'mcp'
        OR callback_url ~ '^https://signal\.openbot\.run/v1/webhooks/[A-Za-z0-9_-]{1,128}$'),
    ADD CONSTRAINT event_subscription_stop_only_panel CHECK (origin = 'panel' OR stopped_reason IS NULL),
    ADD CONSTRAINT event_subscription_stop_and_time CHECK ((stopped_reason IS NULL) = (stopped_at IS NULL));

CREATE UNIQUE INDEX event_subscription_one_panel_alert ON event_subscription (hermes_id)
    WHERE origin = 'panel';
