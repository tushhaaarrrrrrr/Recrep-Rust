CREATE EXTENSION IF NOT EXISTS pg_trgm;

CREATE TABLE IF NOT EXISTS staff_member (
    discord_id BIGINT PRIMARY KEY,
    display_name TEXT,
    reputation BIGINT DEFAULT 0 CHECK (reputation >= 0),
    joined_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS guild_config (
    guild_id BIGINT PRIMARY KEY,
    approval_channel_id BIGINT,
    recruitment_channel_id BIGINT,
    progress_channel_id BIGINT,
    invoice_channel_id BIGINT,
    mall_shop_channel_id BIGINT,
    mall_shop_alert_channel_id BIGINT,
    supplier_channel_id BIGINT,
    demolition_channel_id BIGINT,
    eviction_channel_id BIGINT,
    scroll_channel_id BIGINT,
    community_guild_id BIGINT,
    player_role_id BIGINT,
    updated_at TIMESTAMPTZ DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS recruitment (
    id BIGSERIAL PRIMARY KEY,
    submitted_by BIGINT NOT NULL REFERENCES staff_member(discord_id) ON DELETE RESTRICT,
    submitter_display TEXT NOT NULL DEFAULT '',
    submitted_at TIMESTAMPTZ DEFAULT NOW(),
    status TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending','approved','denied','hold')),
    approved_by BIGINT,
    approved_at TIMESTAMPTZ,
    denied_by BIGINT,
    denied_at TIMESTAMPTZ,
    denial_reason TEXT,
    held_by BIGINT,
    held_at TIMESTAMPTZ,
    hold_note TEXT,
    approval_message_id BIGINT,
    confirmation_msg_id BIGINT,
    confirmation_channel_id BIGINT,
    resend_confirmation_msg_id BIGINT,
    resend_confirmation_channel_id BIGINT,
    thread_message_id BIGINT,
    screenshot_urls TEXT NOT NULL DEFAULT '',
    edit_count INT DEFAULT 0,
    last_edited_by BIGINT,
    last_edited_at TIMESTAMPTZ,
    ingame_username TEXT NOT NULL CHECK (length(ingame_username) BETWEEN 1 AND 32),
    discord_username TEXT CHECK (length(discord_username) <= 100),
    discord_user_id BIGINT,
    age TEXT CHECK (length(age) <= 32),
    nickname TEXT NOT NULL CHECK (length(nickname) BETWEEN 1 AND 32),
    plots INT NOT NULL DEFAULT 2 CHECK (plots >= 0 AND plots <= 10000),
    referred_by TEXT,
    recruiter_display TEXT NOT NULL DEFAULT ''
);
CREATE INDEX IF NOT EXISTS idx_recruitment_status ON recruitment(status);
CREATE INDEX IF NOT EXISTS idx_recruitment_submitted_by ON recruitment(submitted_by);
CREATE INDEX IF NOT EXISTS idx_recruitment_ingame ON recruitment(ingame_username text_pattern_ops);
CREATE INDEX IF NOT EXISTS idx_recruitment_discord ON recruitment(discord_username text_pattern_ops);
CREATE INDEX IF NOT EXISTS idx_recruitment_ingame_trgm ON recruitment USING GIN (ingame_username gin_trgm_ops);

CREATE TABLE IF NOT EXISTS progress_report (
    id BIGSERIAL PRIMARY KEY,
    submitted_by BIGINT NOT NULL REFERENCES staff_member(discord_id) ON DELETE RESTRICT,
    submitter_display TEXT NOT NULL DEFAULT '',
    submitted_at TIMESTAMPTZ DEFAULT NOW(),
    status TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending','approved','denied','hold')),
    approved_by BIGINT,
    approved_at TIMESTAMPTZ,
    denied_by BIGINT,
    denied_at TIMESTAMPTZ,
    denial_reason TEXT,
    held_by BIGINT,
    held_at TIMESTAMPTZ,
    hold_note TEXT,
    approval_message_id BIGINT,
    confirmation_msg_id BIGINT,
    confirmation_channel_id BIGINT,
    resend_confirmation_msg_id BIGINT,
    resend_confirmation_channel_id BIGINT,
    thread_message_id BIGINT,
    screenshot_urls TEXT NOT NULL DEFAULT '',
    edit_count INT DEFAULT 0,
    last_edited_by BIGINT,
    last_edited_at TIMESTAMPTZ,
    project_name TEXT NOT NULL CHECK (length(project_name) BETWEEN 1 AND 200),
    project_type TEXT NOT NULL DEFAULT 'general' CHECK (project_type IN ('complex','roads','plots','general')),
    time_spent TEXT NOT NULL CHECK (length(time_spent) BETWEEN 1 AND 100),
    hours_parsed NUMERIC(8,2),
    note TEXT CHECK (length(note) <= 2000),
    helper_mentions TEXT,
    helper_ids BIGINT[]
);
CREATE INDEX IF NOT EXISTS idx_progress_status ON progress_report(status);
CREATE INDEX IF NOT EXISTS idx_progress_submitted_by ON progress_report(submitted_by);

CREATE TABLE IF NOT EXISTS purchase_invoice (
    id BIGSERIAL PRIMARY KEY,
    submitted_by BIGINT NOT NULL REFERENCES staff_member(discord_id) ON DELETE RESTRICT,
    submitter_display TEXT NOT NULL DEFAULT '',
    submitted_at TIMESTAMPTZ DEFAULT NOW(),
    status TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending','approved','denied','hold')),
    approved_by BIGINT,
    approved_at TIMESTAMPTZ,
    denied_by BIGINT,
    denied_at TIMESTAMPTZ,
    denial_reason TEXT,
    held_by BIGINT,
    held_at TIMESTAMPTZ,
    hold_note TEXT,
    approval_message_id BIGINT,
    confirmation_msg_id BIGINT,
    confirmation_channel_id BIGINT,
    resend_confirmation_msg_id BIGINT,
    resend_confirmation_channel_id BIGINT,
    thread_message_id BIGINT,
    screenshot_urls TEXT NOT NULL DEFAULT '',
    edit_count INT DEFAULT 0,
    last_edited_by BIGINT,
    last_edited_at TIMESTAMPTZ,
    buyer_nickname TEXT NOT NULL CHECK (length(buyer_nickname) BETWEEN 1 AND 64),
    buyer_ingame TEXT NOT NULL CHECK (length(buyer_ingame) BETWEEN 1 AND 64),
    purchase_type TEXT NOT NULL CHECK (purchase_type IN ('premium','normal','staff','spawn_house')),
    num_plots INT CHECK (num_plots > 0),
    total_plots INT CHECK (total_plots >= 0),
    banner_color TEXT CHECK (length(banner_color) <= 32),
    shop_number TEXT CHECK (length(shop_number) <= 32),
    house_number INT CHECK (house_number > 0),
    amount_deposited NUMERIC(20,2) NOT NULL CHECK (amount_deposited >= 0),
    seller_display TEXT NOT NULL DEFAULT ''
);
CREATE INDEX IF NOT EXISTS idx_invoice_status ON purchase_invoice(status);
CREATE INDEX IF NOT EXISTS idx_invoice_buyer_ingame ON purchase_invoice(buyer_ingame text_pattern_ops);

CREATE TABLE IF NOT EXISTS mall_shop (
    id BIGSERIAL PRIMARY KEY,
    submitted_by BIGINT NOT NULL REFERENCES staff_member(discord_id) ON DELETE RESTRICT,
    submitter_display TEXT NOT NULL DEFAULT '',
    submitted_at TIMESTAMPTZ DEFAULT NOW(),
    status TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending','approved','denied','hold')),
    approved_by BIGINT,
    approved_at TIMESTAMPTZ,
    denied_by BIGINT,
    denied_at TIMESTAMPTZ,
    denial_reason TEXT,
    held_by BIGINT,
    held_at TIMESTAMPTZ,
    hold_note TEXT,
    approval_message_id BIGINT,
    confirmation_msg_id BIGINT,
    confirmation_channel_id BIGINT,
    resend_confirmation_msg_id BIGINT,
    resend_confirmation_channel_id BIGINT,
    thread_message_id BIGINT,
    screenshot_urls TEXT NOT NULL DEFAULT '',
    edit_count INT DEFAULT 0,
    last_edited_by BIGINT,
    last_edited_at TIMESTAMPTZ,
    ingame_name TEXT NOT NULL CHECK (length(ingame_name) BETWEEN 1 AND 64),
    discord_nickname TEXT CHECK (length(discord_nickname) <= 64),
    amount_of_shops INT NOT NULL CHECK (amount_of_shops BETWEEN 1 AND 1000),
    total_amount NUMERIC(20,2) NOT NULL CHECK (total_amount >= 0),
    payment_frequency TEXT NOT NULL CHECK (payment_frequency IN ('daily','weekly','monthly','yearly')),
    paid_periods INT NOT NULL DEFAULT 1 CHECK (paid_periods BETWEEN 1 AND 120),
    banner_color TEXT CHECK (length(banner_color) <= 32),
    shop_number TEXT CHECK (length(shop_number) <= 64),
    notes TEXT CHECK (length(notes) <= 2000),
    paid_until DATE,
    next_due_date DATE,
    last_due_alert_for DATE,
    last_overdue_alert_for DATE
);
CREATE INDEX IF NOT EXISTS idx_mall_shop_status ON mall_shop(status);
CREATE INDEX IF NOT EXISTS idx_mall_shop_due ON mall_shop(status, next_due_date) WHERE status = 'approved';
CREATE INDEX IF NOT EXISTS idx_mall_shop_ingame ON mall_shop(ingame_name text_pattern_ops);

CREATE TABLE IF NOT EXISTS supplier (
    id BIGSERIAL PRIMARY KEY,
    submitted_by BIGINT NOT NULL REFERENCES staff_member(discord_id) ON DELETE RESTRICT,
    submitter_display TEXT NOT NULL DEFAULT '',
    submitted_at TIMESTAMPTZ DEFAULT NOW(),
    status TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending','approved','denied','hold')),
    approved_by BIGINT,
    approved_at TIMESTAMPTZ,
    denied_by BIGINT,
    denied_at TIMESTAMPTZ,
    denial_reason TEXT,
    held_by BIGINT,
    held_at TIMESTAMPTZ,
    hold_note TEXT,
    approval_message_id BIGINT,
    confirmation_msg_id BIGINT,
    confirmation_channel_id BIGINT,
    resend_confirmation_msg_id BIGINT,
    resend_confirmation_channel_id BIGINT,
    thread_message_id BIGINT,
    screenshot_urls TEXT NOT NULL DEFAULT '',
    edit_count INT DEFAULT 0,
    last_edited_by BIGINT,
    last_edited_at TIMESTAMPTZ,
    supplied_item TEXT NOT NULL CHECK (length(supplied_item) BETWEEN 1 AND 200),
    quantity INT NOT NULL CHECK (quantity BETWEEN 1 AND 100000),
    difficulty_to_obtain TEXT NOT NULL CHECK (difficulty_to_obtain IN ('easy','medium','hard','very_hard','extreme')),
    time_spent TEXT NOT NULL CHECK (length(time_spent) BETWEEN 1 AND 100)
);
CREATE INDEX IF NOT EXISTS idx_supplier_status ON supplier(status);
CREATE INDEX IF NOT EXISTS idx_supplier_submitted_by ON supplier(submitted_by);

CREATE TABLE IF NOT EXISTS demolition_report (
    id BIGSERIAL PRIMARY KEY,
    submitted_by BIGINT NOT NULL REFERENCES staff_member(discord_id) ON DELETE RESTRICT,
    submitter_display TEXT NOT NULL DEFAULT '',
    submitted_at TIMESTAMPTZ DEFAULT NOW(),
    status TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending','approved','denied','hold')),
    approved_by BIGINT,
    approved_at TIMESTAMPTZ,
    denied_by BIGINT,
    denied_at TIMESTAMPTZ,
    denial_reason TEXT,
    held_by BIGINT,
    held_at TIMESTAMPTZ,
    hold_note TEXT,
    approval_message_id BIGINT,
    confirmation_msg_id BIGINT,
    confirmation_channel_id BIGINT,
    resend_confirmation_msg_id BIGINT,
    resend_confirmation_channel_id BIGINT,
    thread_message_id BIGINT,
    screenshot_urls TEXT NOT NULL DEFAULT '',
    edit_count INT DEFAULT 0,
    last_edited_by BIGINT,
    last_edited_at TIMESTAMPTZ,
    ingame_username TEXT NOT NULL CHECK (length(ingame_username) BETWEEN 1 AND 32),
    removal_status TEXT NOT NULL DEFAULT 'yes' CHECK (removal_status IN ('yes','no','tbd')),
    stashed_items BOOLEAN NOT NULL DEFAULT FALSE,
    plot_count INT CHECK (plot_count >= 0),
    reason TEXT CHECK (length(reason) <= 1000)
);
CREATE INDEX IF NOT EXISTS idx_demolition_report_status ON demolition_report(status);

CREATE TABLE IF NOT EXISTS demolition_request (
    id BIGSERIAL PRIMARY KEY,
    submitted_by BIGINT NOT NULL REFERENCES staff_member(discord_id) ON DELETE RESTRICT,
    submitter_display TEXT NOT NULL DEFAULT '',
    submitted_at TIMESTAMPTZ DEFAULT NOW(),
    status TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending','approved','denied','hold')),
    approved_by BIGINT,
    approved_at TIMESTAMPTZ,
    denied_by BIGINT,
    denied_at TIMESTAMPTZ,
    denial_reason TEXT,
    held_by BIGINT,
    held_at TIMESTAMPTZ,
    hold_note TEXT,
    approval_message_id BIGINT,
    confirmation_msg_id BIGINT,
    confirmation_channel_id BIGINT,
    resend_confirmation_msg_id BIGINT,
    resend_confirmation_channel_id BIGINT,
    thread_message_id BIGINT,
    screenshot_urls TEXT NOT NULL DEFAULT '',
    edit_count INT DEFAULT 0,
    last_edited_by BIGINT,
    last_edited_at TIMESTAMPTZ,
    ingame_username TEXT NOT NULL CHECK (length(ingame_username) BETWEEN 1 AND 32),
    reason TEXT NOT NULL CHECK (length(reason) BETWEEN 1 AND 1000),
    priority TEXT NOT NULL DEFAULT 'normal' CHECK (priority IN ('low','normal','high','urgent'))
);
CREATE INDEX IF NOT EXISTS idx_demolition_request_status ON demolition_request(status);

CREATE TABLE IF NOT EXISTS eviction_report (
    id BIGSERIAL PRIMARY KEY,
    submitted_by BIGINT NOT NULL REFERENCES staff_member(discord_id) ON DELETE RESTRICT,
    submitter_display TEXT NOT NULL DEFAULT '',
    submitted_at TIMESTAMPTZ DEFAULT NOW(),
    status TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending','approved','denied','hold')),
    approved_by BIGINT,
    approved_at TIMESTAMPTZ,
    denied_by BIGINT,
    denied_at TIMESTAMPTZ,
    denial_reason TEXT,
    held_by BIGINT,
    held_at TIMESTAMPTZ,
    hold_note TEXT,
    approval_message_id BIGINT,
    confirmation_msg_id BIGINT,
    confirmation_channel_id BIGINT,
    resend_confirmation_msg_id BIGINT,
    resend_confirmation_channel_id BIGINT,
    thread_message_id BIGINT,
    screenshot_urls TEXT NOT NULL DEFAULT '',
    edit_count INT DEFAULT 0,
    last_edited_by BIGINT,
    last_edited_at TIMESTAMPTZ,
    ingame_owner TEXT NOT NULL CHECK (length(ingame_owner) BETWEEN 1 AND 32),
    items_stored BOOLEAN NOT NULL DEFAULT FALSE,
    inactivity_days INT CHECK (inactivity_days >= 0),
    inactivity_period TEXT NOT NULL CHECK (length(inactivity_period) BETWEEN 1 AND 100),
    eviction_reason TEXT NOT NULL DEFAULT 'inactivity' CHECK (eviction_reason IN ('inactivity','rule_violation','other'))
);
CREATE INDEX IF NOT EXISTS idx_eviction_status ON eviction_report(status);

CREATE TABLE IF NOT EXISTS scroll_completion (
    id BIGSERIAL PRIMARY KEY,
    submitted_by BIGINT NOT NULL REFERENCES staff_member(discord_id) ON DELETE RESTRICT,
    submitter_display TEXT NOT NULL DEFAULT '',
    submitted_at TIMESTAMPTZ DEFAULT NOW(),
    status TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending','approved','denied','hold')),
    approved_by BIGINT,
    approved_at TIMESTAMPTZ,
    denied_by BIGINT,
    denied_at TIMESTAMPTZ,
    denial_reason TEXT,
    held_by BIGINT,
    held_at TIMESTAMPTZ,
    hold_note TEXT,
    approval_message_id BIGINT,
    confirmation_msg_id BIGINT,
    confirmation_channel_id BIGINT,
    resend_confirmation_msg_id BIGINT,
    resend_confirmation_channel_id BIGINT,
    thread_message_id BIGINT,
    screenshot_urls TEXT NOT NULL DEFAULT '',
    edit_count INT DEFAULT 0,
    last_edited_by BIGINT,
    last_edited_at TIMESTAMPTZ,
    scroll_type TEXT NOT NULL CHECK (scroll_type IN ('common','special','epic','mythic','legendary','mystery','spawn_egg')),
    items_stored BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS idx_scroll_status ON scroll_completion(status);

CREATE TABLE IF NOT EXISTS reputation_log (
    id BIGSERIAL PRIMARY KEY,
    staff_id BIGINT NOT NULL REFERENCES staff_member(discord_id) ON DELETE RESTRICT,
    points INT NOT NULL,
    reason TEXT NOT NULL,
    form_type TEXT NOT NULL,
    form_id BIGINT,
    created_at TIMESTAMPTZ DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_rep_log_staff_time ON reputation_log(staff_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_rep_log_form_type ON reputation_log(form_type, created_at);

CREATE TABLE IF NOT EXISTS audit_log (
    id BIGSERIAL PRIMARY KEY,
    actor_id BIGINT NOT NULL,
    action TEXT NOT NULL,
    target_type TEXT,
    target_id TEXT,
    details JSONB,
    created_at TIMESTAMPTZ DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_audit_actor ON audit_log(actor_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_audit_action ON audit_log(action, created_at DESC);

CREATE TABLE IF NOT EXISTS bonus_config (
    id BIGSERIAL PRIMARY KEY,
    guild_id BIGINT NOT NULL,
    key TEXT NOT NULL,
    value_json JSONB NOT NULL,
    updated_by BIGINT,
    updated_at TIMESTAMPTZ DEFAULT NOW(),
    UNIQUE (guild_id, key)
);

CREATE OR REPLACE VIEW weekly_reputation AS
  SELECT staff_id, SUM(points)::BIGINT AS points
  FROM reputation_log
  WHERE created_at >= date_trunc('week', CURRENT_TIMESTAMP AT TIME ZONE 'UTC')
  GROUP BY staff_id;

CREATE OR REPLACE VIEW biweekly_reputation AS
  SELECT staff_id, SUM(points)::BIGINT AS points
  FROM reputation_log
  WHERE created_at >= date_trunc('week', CURRENT_TIMESTAMP AT TIME ZONE 'UTC') - INTERVAL '1 week'
  GROUP BY staff_id;

CREATE OR REPLACE VIEW monthly_reputation AS
  SELECT staff_id, SUM(points)::BIGINT AS points
  FROM reputation_log
  WHERE created_at >= date_trunc('month', CURRENT_TIMESTAMP AT TIME ZONE 'UTC')
  GROUP BY staff_id;
