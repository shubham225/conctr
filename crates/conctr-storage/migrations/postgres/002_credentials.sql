CREATE TABLE conctr_credentials (
    id uuid PRIMARY KEY,
    name text NOT NULL CHECK (char_length(name) BETWEEN 1 AND 100),
    kind text NOT NULL,
    sealed_material bytea NOT NULL
);
