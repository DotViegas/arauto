-- Arauto hub: one number for both uses, and the steps of an order run (decisions 0058 and 0059,
-- proposals).
--
-- A number has one of three roles: 'public' (public service), 'orders' (orders for one Hermes
-- from the telephones of a list) or 'both' (the listed telephones give orders, everyone else is
-- served as the public). The Hermes of the number is kept for 'orders' and for 'both'.
ALTER TABLE number DROP CONSTRAINT number_role_check;
ALTER TABLE number ADD CONSTRAINT number_role_check
    CHECK (role IN ('public', 'orders', 'both'));
ALTER TABLE number DROP CONSTRAINT number_order_hermes_only_for_orders;
ALTER TABLE number ADD CONSTRAINT number_order_hermes_only_for_orders
    CHECK (role IN ('orders', 'both') OR order_hermes_id IS NULL);

-- Whether the steps of an order run are shown in the order chats of the number. Off by default;
-- only a number that takes orders can have it on.
ALTER TABLE number ADD COLUMN show_steps BOOLEAN NOT NULL DEFAULT FALSE;
ALTER TABLE number ADD CONSTRAINT number_show_steps_only_with_orders
    CHECK (NOT show_steps OR role IN ('orders', 'both'));

-- A notice that waits for a connector that can take it: it is judged again at its next recheck
-- and keeps its first expiry.
ALTER TABLE notice ADD COLUMN held BOOLEAN NOT NULL DEFAULT FALSE;

-- A notice that holds a message the hub itself sent: never an order. Once true it stays true.
ALTER TABLE notice ADD COLUMN sent_by_hub BOOLEAN NOT NULL DEFAULT FALSE;

-- What kind of message a recorded sending is: the tools of a Hermes, or a step message of an
-- order run.
ALTER TABLE sent_message ADD COLUMN kind TEXT NOT NULL DEFAULT 'tool'
    CHECK (kind IN ('tool', 'step'));
