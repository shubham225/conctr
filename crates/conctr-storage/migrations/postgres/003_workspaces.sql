CREATE TABLE conctr_workspaces (
    id uuid PRIMARY KEY,
    name text NOT NULL CHECK (char_length(name) BETWEEN 1 AND 100),
    description text NOT NULL CHECK (char_length(description) <= 500),
    public boolean NOT NULL DEFAULT false,
    owner_id text NOT NULL REFERENCES conctr_accounts(id),
    created_by text NOT NULL REFERENCES conctr_accounts(id)
);

CREATE TABLE conctr_teams (
    id uuid PRIMARY KEY,
    name text NOT NULL UNIQUE CHECK (char_length(name) BETWEEN 1 AND 100)
);

CREATE TABLE conctr_team_members (
    team_id uuid REFERENCES conctr_teams(id) ON DELETE CASCADE,
    account_id text REFERENCES conctr_accounts(id) ON DELETE CASCADE,
    PRIMARY KEY (team_id, account_id)
);
CREATE INDEX conctr_team_members_account ON conctr_team_members(account_id, team_id);

CREATE TABLE conctr_workspace_user_grants (
    workspace_id uuid REFERENCES conctr_workspaces(id) ON DELETE CASCADE,
    account_id text REFERENCES conctr_accounts(id) ON DELETE CASCADE,
    permission text NOT NULL,
    PRIMARY KEY (workspace_id, account_id, permission)
);
CREATE INDEX conctr_workspace_user_grants_account ON conctr_workspace_user_grants(account_id, workspace_id);

CREATE TABLE conctr_workspace_team_grants (
    workspace_id uuid REFERENCES conctr_workspaces(id) ON DELETE CASCADE,
    team_id uuid REFERENCES conctr_teams(id) ON DELETE CASCADE,
    permission text NOT NULL,
    PRIMARY KEY (workspace_id, team_id, permission)
);
CREATE INDEX conctr_workspace_team_grants_team ON conctr_workspace_team_grants(team_id, workspace_id);

CREATE VIEW conctr_workspace_grants AS
    SELECT workspace_id, account_id, permission FROM conctr_workspace_user_grants
    UNION ALL
    SELECT grants.workspace_id, members.account_id, grants.permission
    FROM conctr_workspace_team_grants grants
    JOIN conctr_team_members members USING (team_id);

ALTER TABLE conctr_credentials ADD COLUMN workspace_id uuid REFERENCES conctr_workspaces(id);
INSERT INTO conctr_workspaces (id, name, description, owner_id, created_by)
SELECT '00000000-0000-4000-8000-000000000001', 'Default', '', id, id
FROM conctr_accounts
WHERE role = 'admin' AND EXISTS (SELECT 1 FROM conctr_credentials)
ORDER BY username, id LIMIT 1;
UPDATE conctr_credentials SET workspace_id = '00000000-0000-4000-8000-000000000001';
ALTER TABLE conctr_credentials ALTER COLUMN workspace_id SET NOT NULL;
ALTER TABLE conctr_credentials ADD UNIQUE (workspace_id, id);

CREATE TABLE conctr_credential_shares (
    source_id uuid NOT NULL,
    credential_id uuid NOT NULL,
    recipient_id uuid NOT NULL REFERENCES conctr_workspaces(id) ON DELETE CASCADE,
    granted_by text NOT NULL REFERENCES conctr_accounts(id),
    CHECK (source_id <> recipient_id),
    PRIMARY KEY (source_id, credential_id, recipient_id),
    FOREIGN KEY (source_id, credential_id)
        REFERENCES conctr_credentials(workspace_id, id) ON DELETE CASCADE
);
CREATE INDEX conctr_credential_shares_recipient ON conctr_credential_shares(recipient_id);
