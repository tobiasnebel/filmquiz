CREATE TABLE game_results (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    finished_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    quiz_title TEXT NOT NULL,
    teams JSONB NOT NULL
);
CREATE INDEX game_results_user_date_idx ON game_results(user_id, finished_at DESC, id DESC);
