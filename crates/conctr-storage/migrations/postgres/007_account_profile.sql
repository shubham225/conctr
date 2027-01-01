ALTER TABLE conctr_accounts
    ADD COLUMN avatar_url text,
    ADD COLUMN display_name text NOT NULL DEFAULT '',
    ADD COLUMN active boolean NOT NULL DEFAULT true;

UPDATE conctr_accounts SET display_name = username;

UPDATE conctr_accounts
SET display_name = 'Admin',
    avatar_url = 'https://api.dicebear.com/11.x/bottts/svg?seed=demo&tags=mood:positive'
WHERE username = 'admin' AND role = 'admin';
