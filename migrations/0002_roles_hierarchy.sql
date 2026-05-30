CREATE TABLE IF NOT EXISTS user_roles (
    user_id BIGINT NOT NULL REFERENCES staff_member(discord_id) ON DELETE RESTRICT,
    role TEXT NOT NULL,
    role_layer TEXT NOT NULL CHECK (role_layer IN ('functional','authority')),
    rank INT,
    granted_by BIGINT,
    granted_at TIMESTAMPTZ DEFAULT NOW(),
    PRIMARY KEY (user_id, role)
);

ALTER TABLE user_roles ADD CONSTRAINT chk_role_name
CHECK (role IN (
  'jr_mod','sr_mod','jr_admin','sr_admin','chf_admin','co_mayor',
  'recruiter','builder','editor','supplier','guard','sheriff',
  'siege_team','mall_authority','news_team'
));

CREATE INDEX IF NOT EXISTS idx_user_roles_user ON user_roles(user_id);
CREATE INDEX IF NOT EXISTS idx_user_roles_role ON user_roles(role);
