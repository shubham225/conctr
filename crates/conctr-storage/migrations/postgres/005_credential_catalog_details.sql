ALTER TABLE conctr_credentials
    ADD COLUMN description text NOT NULL DEFAULT '' CHECK (char_length(description) <= 500),
    ADD COLUMN identifier text NOT NULL DEFAULT '' CHECK (char_length(identifier) <= 512),
    ADD COLUMN created_at bigint,
    ADD COLUMN updated_at bigint;

-- Existing encrypted records have no recorded modification time.
ALTER TABLE conctr_credentials
    ALTER COLUMN created_at SET DEFAULT floor(extract(epoch FROM now()))::bigint,
    ALTER COLUMN updated_at SET DEFAULT floor(extract(epoch FROM now()))::bigint;
