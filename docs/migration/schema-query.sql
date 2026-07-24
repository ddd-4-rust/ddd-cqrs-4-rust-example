-- MariaDB / MySQL query-side schema (Java person_list + statistics)
CREATE TABLE IF NOT EXISTS person_list (
    id VARCHAR(36) PRIMARY KEY,
    name VARCHAR(100) NOT NULL
);

CREATE TABLE IF NOT EXISTS statistics (
    type_name VARCHAR(64) PRIMARY KEY,
    count BIGINT NOT NULL
);

INSERT IGNORE INTO statistics(type_name, count) VALUES('PERSON', 0);

CREATE TABLE IF NOT EXISTS projector_checkpoint (
    name VARCHAR(64) PRIMARY KEY,
    position BIGINT NOT NULL
);
