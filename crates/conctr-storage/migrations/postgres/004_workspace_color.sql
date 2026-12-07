ALTER TABLE conctr_workspaces
    ADD COLUMN color TEXT NOT NULL DEFAULT 'indigo'
    CHECK (color IN ('indigo', 'teal', 'coral', 'pink', 'blue', 'violet'));
