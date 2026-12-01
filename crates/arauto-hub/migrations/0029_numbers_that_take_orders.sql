-- Arauto hub: numbers that take orders (decision 0058, proposal, 30/11/2026).
--
-- Every number has one role: 'public' (public service: what people write is data, as it always
-- was) or 'orders' (orders for one Hermes, from the telephones of a list). Every existing number
-- becomes 'public', so the upgrade changes nobody's behaviour. Only an admin sets the role, and
-- 'orders' only on a number of WAHA (the rule of the maintainer): the one admin function
-- refuses it on an official number, and the row is checked again at every delivery.
--
-- The Hermes that takes the orders goes to NULL when its row is deleted: an order number
-- without a Hermes orders nothing and stays 'orders'; it never falls back to 'public'.
ALTER TABLE number ADD COLUMN role TEXT NOT NULL DEFAULT 'public'
    CHECK (role IN ('public', 'orders'));
ALTER TABLE number ADD COLUMN order_hermes_id UUID REFERENCES hermes (id) ON DELETE SET NULL;
ALTER TABLE number ADD CONSTRAINT number_order_hermes_only_for_orders
    CHECK (role = 'orders' OR order_hermes_id IS NULL);

-- The telephones that give orders on an order number (at most 16, checked by the admin
-- function). A telephone is personal data: it is sealed with the key of the organization
-- (WhatsappField::HermesWhatsappPhone, bound to the row, as the records of 0051 are) and found
-- only by the keyed digest of each of its forms (the same function as number.phone_digest).
-- The rows of a number go when its role goes back to 'public'.
CREATE TABLE number_order_phone (
    id              UUID PRIMARY KEY,
    organization_id UUID   NOT NULL,
    number_id       UUID   NOT NULL,
    phone_enc       BYTEA  NOT NULL,
    created_at      BIGINT NOT NULL,
    FOREIGN KEY (organization_id, number_id) REFERENCES number (organization_id, id),
    UNIQUE (organization_id, id)
);
CREATE INDEX number_order_phone_of ON number_order_phone (number_id);

CREATE TABLE number_order_phone_digest (
    organization_id UUID  NOT NULL,
    phone_id        UUID  NOT NULL,
    number_id       UUID  NOT NULL,
    digest          BYTEA NOT NULL CHECK (octet_length(digest) = 32),
    PRIMARY KEY (phone_id, digest),
    FOREIGN KEY (organization_id, phone_id) REFERENCES number_order_phone (organization_id, id)
        ON DELETE CASCADE
);
-- One person once per number, in any of their forms.
CREATE UNIQUE INDEX number_order_phone_digest_of
    ON number_order_phone_digest (number_id, digest);
