-- Every table carries audit columns. The application sets them on each write.

CREATE TABLE conctr_accounts (
    id text PRIMARY KEY,
    username text NOT NULL UNIQUE,
    role text NOT NULL CHECK (role IN ('admin', 'member')),
    password_hash text NOT NULL,
    avatar_url text,
    display_name text NOT NULL DEFAULT '',
    active boolean NOT NULL DEFAULT true,
    created_by text NOT NULL,
    created_on timestamptz NOT NULL,
    modified_by text NOT NULL,
    modified_on timestamptz NOT NULL
);

CREATE TABLE conctr_auth_installation (
    singleton boolean PRIMARY KEY CHECK (singleton),
    import_complete boolean NOT NULL,
    provisioned boolean NOT NULL,
    created_by text NOT NULL,
    created_on timestamptz NOT NULL,
    modified_by text NOT NULL,
    modified_on timestamptz NOT NULL
);
-- Seed row created by the installer, before any account exists.
INSERT INTO conctr_auth_installation
    (singleton, import_complete, provisioned, created_by, created_on, modified_by, modified_on)
VALUES (true, false, false, 'system', now(), 'system', now());

CREATE TABLE conctr_sessions (
    id text PRIMARY KEY,
    account_id text NOT NULL REFERENCES conctr_accounts(id) ON DELETE CASCADE,
    expires_at timestamptz NOT NULL,
    created_by text NOT NULL,
    created_on timestamptz NOT NULL,
    modified_by text NOT NULL,
    modified_on timestamptz NOT NULL
);
CREATE INDEX conctr_sessions_account ON conctr_sessions(account_id);

CREATE TABLE conctr_workspaces (
    id uuid PRIMARY KEY,
    name text NOT NULL CHECK (char_length(name) BETWEEN 1 AND 100),
    description text NOT NULL DEFAULT '' CHECK (char_length(description) <= 500),
    public boolean NOT NULL DEFAULT false,
    owner_id text NOT NULL REFERENCES conctr_accounts(id),
    color text NOT NULL DEFAULT 'indigo'
        CHECK (color IN ('indigo', 'teal', 'coral', 'pink', 'blue', 'violet')),
    created_by text NOT NULL REFERENCES conctr_accounts(id),
    created_on timestamptz NOT NULL,
    modified_by text NOT NULL,
    modified_on timestamptz NOT NULL
);

CREATE TABLE conctr_teams (
    id uuid PRIMARY KEY,
    name text NOT NULL CHECK (char_length(name) BETWEEN 1 AND 100) UNIQUE,
    description text NOT NULL DEFAULT '' CHECK (char_length(description) <= 500),
    created_by text NOT NULL,
    created_on timestamptz NOT NULL,
    modified_by text NOT NULL,
    modified_on timestamptz NOT NULL
);

CREATE TABLE conctr_team_members (
    team_id uuid REFERENCES conctr_teams(id) ON DELETE CASCADE,
    account_id text REFERENCES conctr_accounts(id) ON DELETE CASCADE,
    created_by text NOT NULL,
    created_on timestamptz NOT NULL,
    modified_by text NOT NULL,
    modified_on timestamptz NOT NULL,
    PRIMARY KEY (team_id, account_id)
);
CREATE INDEX conctr_team_members_account ON conctr_team_members(account_id, team_id);

CREATE TABLE conctr_credentials (
    id uuid PRIMARY KEY,
    workspace_id uuid NOT NULL REFERENCES conctr_workspaces(id),
    name text NOT NULL CHECK (char_length(name) BETWEEN 1 AND 100),
    description text NOT NULL DEFAULT '' CHECK (char_length(description) <= 500),
    identifier text NOT NULL DEFAULT '' CHECK (char_length(identifier) <= 512),
    kind text NOT NULL,
    sealed_material bytea NOT NULL,
    created_by text NOT NULL,
    created_on timestamptz NOT NULL,
    modified_by text NOT NULL,
    modified_on timestamptz NOT NULL,
    UNIQUE (workspace_id, id)
);

CREATE TABLE conctr_credential_shares (
    source_id uuid NOT NULL,
    credential_id uuid NOT NULL,
    recipient_id uuid NOT NULL REFERENCES conctr_workspaces(id) ON DELETE CASCADE,
    granted_by text NOT NULL REFERENCES conctr_accounts(id),
    created_by text NOT NULL,
    created_on timestamptz NOT NULL,
    modified_by text NOT NULL,
    modified_on timestamptz NOT NULL,
    CHECK (source_id <> recipient_id),
    PRIMARY KEY (source_id, credential_id, recipient_id),
    FOREIGN KEY (source_id, credential_id)
        REFERENCES conctr_credentials(workspace_id, id) ON DELETE CASCADE
);
CREATE INDEX conctr_credential_shares_recipient ON conctr_credential_shares(recipient_id);

CREATE TABLE conctr_workspace_user_grants (
    workspace_id uuid REFERENCES conctr_workspaces(id) ON DELETE CASCADE,
    account_id text REFERENCES conctr_accounts(id) ON DELETE CASCADE,
    permission text NOT NULL,
    created_by text NOT NULL,
    created_on timestamptz NOT NULL,
    modified_by text NOT NULL,
    modified_on timestamptz NOT NULL,
    PRIMARY KEY (workspace_id, account_id, permission)
);
CREATE INDEX conctr_workspace_user_grants_account ON conctr_workspace_user_grants(account_id, workspace_id);

CREATE TABLE conctr_workspace_team_grants (
    workspace_id uuid REFERENCES conctr_workspaces(id) ON DELETE CASCADE,
    team_id uuid REFERENCES conctr_teams(id) ON DELETE CASCADE,
    permission text NOT NULL,
    created_by text NOT NULL,
    created_on timestamptz NOT NULL,
    modified_by text NOT NULL,
    modified_on timestamptz NOT NULL,
    PRIMARY KEY (workspace_id, team_id, permission)
);
CREATE INDEX conctr_workspace_team_grants_team ON conctr_workspace_team_grants(team_id, workspace_id);

CREATE VIEW conctr_workspace_grants AS
    SELECT workspace_id, account_id, permission FROM conctr_workspace_user_grants
    UNION ALL
    SELECT grants.workspace_id, members.account_id, grants.permission
    FROM conctr_workspace_team_grants grants
    JOIN conctr_team_members members USING (team_id);
