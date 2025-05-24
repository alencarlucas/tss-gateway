CREATE TABLE api_keys (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  hashed_api_key VARCHAR(255) NOT NULL UNIQUE,
  encrypted_api_key VARCHAR(255) NOT NULL UNIQUE,
  nonce VARCHAR(255) NOT NULL UNIQUE,
  status VARCHAR(50) NOT NULL DEFAULT 'active',
  created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
  expires_at TIMESTAMP WITH TIME ZONE,
  revoked_at TIMESTAMP WITH TIME ZONE,
  plan_id UUID NOT NULL
);

CREATE UNIQUE INDEX hashed_api_key ON api_keys (hashed_api_key);

INSERT INTO api_keys (
    hashed_api_key,
    encrypted_api_key,
    nonce,
    plan_id,
    status
) VALUES (
    '1564b20c7e5069937ef1ce07716094fe12e77eaadc0e70300e51119e4e09eda4', -- tss_01jw03zwtn27j7mf48spqt76s2
    'tanananananananananana',
    'noncenoncenoncenonce',
    'a1b2c3d4-e5f6-7890-1234-567890abcdef',
    'active'
);