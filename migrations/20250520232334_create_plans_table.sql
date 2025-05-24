CREATE TABLE plans (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  name VARCHAR(255) NOT NULL
);

INSERT INTO plans (id, name) VALUES ('a1b2c3d4-e5f6-7890-1234-567890abcdef','Free');