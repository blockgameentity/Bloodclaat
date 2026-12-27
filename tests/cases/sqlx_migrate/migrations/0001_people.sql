-- The first of them: two statements and a banner; a ';' in here ends nothing.
CREATE TABLE people (id BIGSERIAL PRIMARY KEY, name TEXT NOT NULL);
INSERT INTO people (name) VALUES ('Ada; Lovelace'), ('Søren');
