CREATE EXTENSION IF NOT EXISTS pgcrypto;

CREATE TABLE IF NOT EXISTS titles (
    slug text not null,
    title text not null,
    primary key (slug)
);
