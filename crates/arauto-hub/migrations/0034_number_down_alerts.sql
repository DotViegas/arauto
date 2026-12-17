-- Number-down alerts (decision 0069): a number or the engine that stays out of "connected" for
-- longer than the limit raises one alert per incident, and a note goes to the lines the admin
-- chose; when it works again for two minutes, the hub says so. Only additions: a hub of the
-- version before ignores every column, table and trigger here.

-- What the watch reads of a number: since when it is down across the states it passes through
-- while down, whether a disconnection was the admin's own (that one is no incident), and since
-- when the engine says the session of a connected number is stopped.
ALTER TABLE number
    ADD COLUMN down_since BIGINT,
    ADD COLUMN admin_disconnected BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN engine_stopped_since BIGINT;

-- Every writer of a number keeps the three in step, whoever it is (an event of the engine, the
-- supervision, a command, the official engine): the rule lives with the row.
CREATE FUNCTION number_down_since() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF NEW.state <> 'disconnected' THEN
        NEW.admin_disconnected := FALSE;
    END IF;
    IF NEW.state <> 'connected' THEN
        NEW.engine_stopped_since := NULL;
    END IF;
    IF NEW.state IN ('failed', 'disconnected', 'reconnecting', 'number_swapped', 'restricted',
                     'keys_refused', 'payment_problem', 'not_registered')
       AND NOT NEW.admin_disconnected THEN
        NEW.down_since := COALESCE(OLD.down_since, NEW.state_since);
    ELSE
        NEW.down_since := NULL;
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER number_down_since BEFORE UPDATE ON number
    FOR EACH ROW EXECUTE FUNCTION number_down_since();

-- The numbers that are down now get their start: the state they are in, since when. A number
-- already disconnected before this version may have been disconnected by the admin, and nothing
-- in its row says which: it counts as the admin's own, so no deploy alerts a number on purpose
-- off. The next pairing clears the mark.
UPDATE number SET admin_disconnected = TRUE
    WHERE state = 'disconnected' AND removed_at IS NULL;
UPDATE number SET state = state WHERE removed_at IS NULL;

-- Since when the engine does not answer the supervision. NULL while it answers.
ALTER TABLE engine ADD COLUMN silent_since BIGINT;

-- One incident: a number, or an engine, out of "connected". It is open while ended_at is NULL;
-- alerted_at says the alert and the note went out (once); up_since is when it was seen working
-- again, for the two minutes before it is closed. Nothing here comes from a device.
CREATE TABLE down_incident (
    id                  UUID    PRIMARY KEY,
    organization_id     UUID    NOT NULL REFERENCES organization (id),
    number_id           UUID,
    engine_id           UUID,
    started_at          BIGINT  NOT NULL,
    alerted_at          BIGINT,
    alert_id            UUID,
    up_since            BIGINT,
    ended_at            BIGINT,
    FOREIGN KEY (organization_id, number_id) REFERENCES number (organization_id, id),
    CONSTRAINT down_incident_one_subject CHECK ((number_id IS NULL) <> (engine_id IS NULL)),
    CONSTRAINT down_incident_alert_and_time CHECK (alert_id IS NULL OR alerted_at IS NOT NULL),
    CONSTRAINT down_incident_ends_after CHECK (ended_at IS NULL OR ended_at >= started_at)
);

CREATE UNIQUE INDEX down_incident_open_number ON down_incident (number_id)
    WHERE ended_at IS NULL AND number_id IS NOT NULL;
CREATE UNIQUE INDEX down_incident_open_engine ON down_incident (engine_id)
    WHERE ended_at IS NULL AND engine_id IS NOT NULL;
CREATE INDEX down_incident_org ON down_incident (organization_id, ended_at);

-- The line of the hub: the sender of the alert notes. It only sends: it never has a device, an
-- invite, a sign-in, an access, a place in the org chart or orders, nobody links to it or writes
-- to it, and it is never removed. Its links to the recipients are written by
-- `admin alerts notify`, as security events.
ALTER TABLE hermes
    ADD COLUMN hub_line BOOLEAN NOT NULL DEFAULT FALSE,
    ADD CONSTRAINT hermes_hub_line_is_hermes CHECK (NOT hub_line OR kind = 'hermes');

CREATE UNIQUE INDEX hermes_one_hub_line ON hermes (organization_id) WHERE hub_line;

CREATE FUNCTION hermes_hub_line_is_fixed() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF NEW.hub_line <> OLD.hub_line THEN
        RAISE EXCEPTION 'the line of the hub never changes';
    END IF;
    IF NEW.hub_line AND NEW.deleted_at IS NOT NULL THEN
        RAISE EXCEPTION 'the line of the hub is never removed';
    END IF;
    IF NEW.hub_line AND NEW.signin_open_at IS NOT NULL THEN
        RAISE EXCEPTION 'the line of the hub never signs in';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER hermes_hub_line_is_fixed BEFORE UPDATE ON hermes
    FOR EACH ROW EXECUTE FUNCTION hermes_hub_line_is_fixed();

-- The column named by the first argument must not point at the line of the hub.
CREATE FUNCTION hub_line_refused() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE
    target UUID := (to_jsonb(NEW) ->> TG_ARGV[0])::uuid;
BEGIN
    IF target IS NOT NULL AND EXISTS (SELECT 1 FROM hermes WHERE id = target AND hub_line) THEN
        RAISE EXCEPTION 'the line of the hub only sends alert notes';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER device_not_hub_line BEFORE INSERT OR UPDATE ON device
    FOR EACH ROW EXECUTE FUNCTION hub_line_refused('hermes_id');
CREATE TRIGGER invite_not_hub_line BEFORE INSERT OR UPDATE ON invite
    FOR EACH ROW EXECUTE FUNCTION hub_line_refused('hermes_id');
CREATE TRIGGER notice_not_hub_line BEFORE INSERT OR UPDATE ON notice
    FOR EACH ROW EXECUTE FUNCTION hub_line_refused('hermes_id');
CREATE TRIGGER access_not_hub_line BEFORE INSERT OR UPDATE ON access
    FOR EACH ROW EXECUTE FUNCTION hub_line_refused('hermes_id');
CREATE TRIGGER org_member_not_hub_line BEFORE INSERT OR UPDATE ON org_member
    FOR EACH ROW EXECUTE FUNCTION hub_line_refused('hermes_id');
CREATE TRIGGER hermes_whatsapp_phone_not_hub_line BEFORE INSERT OR UPDATE ON hermes_whatsapp_phone
    FOR EACH ROW EXECUTE FUNCTION hub_line_refused('hermes_id');
CREATE TRIGGER hermes_orders_outside_not_hub_line BEFORE INSERT OR UPDATE ON hermes_orders_outside_whatsapp
    FOR EACH ROW EXECUTE FUNCTION hub_line_refused('hermes_id');
CREATE TRIGGER oauth_grant_not_hub_line BEFORE INSERT OR UPDATE ON oauth_grant
    FOR EACH ROW EXECUTE FUNCTION hub_line_refused('hermes_id');
CREATE TRIGGER event_subscription_not_hub_line BEFORE INSERT OR UPDATE ON event_subscription
    FOR EACH ROW EXECUTE FUNCTION hub_line_refused('hermes_id');
CREATE TRIGGER number_orders_not_hub_line BEFORE INSERT OR UPDATE ON number
    FOR EACH ROW EXECUTE FUNCTION hub_line_refused('order_hermes_id');
CREATE TRIGGER approver_not_hub_line BEFORE INSERT OR UPDATE ON hermes
    FOR EACH ROW EXECUTE FUNCTION hub_line_refused('approver_hermes_id');
CREATE TRIGGER peer_link_not_to_hub_line BEFORE INSERT OR UPDATE ON peer_link
    FOR EACH ROW EXECUTE FUNCTION hub_line_refused('to_hermes_id');
CREATE TRIGGER peer_message_not_to_hub_line BEFORE INSERT OR UPDATE ON peer_message
    FOR EACH ROW EXECUTE FUNCTION hub_line_refused('to_hermes_id');
