-- Create guild_configs table
CREATE TABLE IF NOT EXISTS guild_configs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    guild_id BIGINT UNIQUE NOT NULL,
    password_hash TEXT NOT NULL,
    banned_patterns TEXT[] DEFAULT '{}',
    protected_role_ids BIGINT[] DEFAULT '{}',
    trap_channel_id BIGINT DEFAULT 0,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

-- Create index for faster lookups
CREATE INDEX IF NOT EXISTS idx_guild_configs_guild_id ON guild_configs(guild_id);

-- Create updated_at trigger
CREATE OR REPLACE FUNCTION update_updated_at_column()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ language 'plpgsql';

CREATE TRIGGER update_guild_configs_updated_at BEFORE UPDATE
    ON guild_configs FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();

-- Enable Row Level Security (optional but recommended)
ALTER TABLE guild_configs ENABLE ROW LEVEL SECURITY;

-- Create policy to allow service role full access
CREATE POLICY "Service role can do everything" ON guild_configs
    FOR ALL
    TO service_role
    USING (true)
    WITH CHECK (true);

-- Create policy for authenticated users (if you want to add user-specific access later)
CREATE POLICY "Users can view their guild configs" ON guild_configs
    FOR SELECT
    TO authenticated
    USING (true);

-- Optional: Create audit log table
CREATE TABLE IF NOT EXISTS audit_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    guild_id BIGINT NOT NULL,
    action TEXT NOT NULL,
    user_id BIGINT,
    details JSONB,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_audit_logs_guild_id ON audit_logs(guild_id);
CREATE INDEX IF NOT EXISTS idx_audit_logs_created_at ON audit_logs(created_at DESC);
