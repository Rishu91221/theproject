CREATE TABLE IF NOT EXISTS ratchet_state (
    device_id TEXT PRIMARY KEY REFERENCES devices(id) ON DELETE CASCADE,
    state_ciphertext BYTEA NOT NULL,
    version INT NOT NULL DEFAULT 1,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS dek_history (
    device_id TEXT NOT NULL REFERENCES devices(id) ON DELETE CASCADE,
    epoch INT NOT NULL,
    wrapped_dek BYTEA NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (device_id, epoch)
);

CREATE INDEX IF NOT EXISTS idx_ratchet_device ON ratchet_state(device_id);
