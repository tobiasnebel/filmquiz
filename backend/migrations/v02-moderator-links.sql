CREATE TABLE moderator_links (
    token UUID PRIMARY KEY,
    game_id UUID NOT NULL UNIQUE REFERENCES games(id) ON DELETE CASCADE
);

-- Existing active games get their own stable link without changing the state.
INSERT INTO moderator_links (token, game_id)
SELECT gen_random_uuid(), id FROM games;
