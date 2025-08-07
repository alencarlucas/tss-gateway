CREATE TABLE plans (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  name VARCHAR(255) NOT NULL,
  price DECIMAL(10, 2) NOT NULL,
  currency VARCHAR(3) NOT NULL DEFAULT 'USD',
  short_description VARCHAR(255),
  description TEXT,
  created_at TIMESTAMP NOT NULL DEFAULT NOW()
);

INSERT INTO plans (id, name) VALUES
  ('1edda660-f50c-63c0-be3e-63f5241f3e7e', 'Free', 'Perfect for learning and prototyping', 'Get instant access to our core features. No credit card required.');
  ('1edda660-f50c-6871-be3e-43f11e9f166e', 'Pro', '', 'Get instant access to our core features. Perfect for learning and prototyping. No credit card required.');
  ('1edda660-f50c-6e6b-be3e-56e6d1c93a02', 'Business', '', 'Get instant access to our core features. Perfect for learning and prototyping. No credit card required.');
  ('1edda660-f50c-6e6b-be3e-56e6d1c93a02', 'Enterprise', '', 'Get instant access to our core features. Perfect for learning and prototyping. No credit card required.');