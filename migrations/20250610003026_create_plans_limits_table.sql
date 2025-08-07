CREATE TABLE plan_limits (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    plan_id UUID NOT NULL REFERENCES plans(id) ON DELETE CASCADE,
    metric VARCHAR(100) NOT NULL,
    limit INTEGER NOT NULL,
    time_unit VARCHAR(50) NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    UNIQUE (plan_id, metric, time_unit)
);

INSERT INTO plan_limits (plan_id, metric, limit, time_unit)
VALUES
  ('a1b2c3d4-e5f6-7890-1234-567890abcdef', 'requests_per_second', 10, 'second')