pub const SCHEMA: &str = r#"
PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS entity_types (
    id TEXT PRIMARY KEY,
    parent_id TEXT REFERENCES entity_types(id),
    label TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS licenses (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    url TEXT NOT NULL,
    allow_offline INTEGER NOT NULL DEFAULT 0,
    allow_redistribution INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS sources (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    url TEXT NOT NULL,
    license_id TEXT NOT NULL REFERENCES licenses(id)
);

CREATE TABLE IF NOT EXISTS entities (
    id TEXT PRIMARY KEY,
    type_id TEXT NOT NULL REFERENCES entity_types(id),
    label TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    source_id TEXT NOT NULL REFERENCES sources(id)
);

CREATE TABLE IF NOT EXISTS entity_labels (
    entity_id TEXT NOT NULL REFERENCES entities(id) ON DELETE CASCADE,
    lang TEXT NOT NULL,
    label TEXT NOT NULL,
    PRIMARY KEY (entity_id, lang)
);

CREATE TABLE IF NOT EXISTS entity_identifiers (
    entity_id TEXT NOT NULL REFERENCES entities(id) ON DELETE CASCADE,
    scheme TEXT NOT NULL,
    value TEXT NOT NULL,
    PRIMARY KEY (entity_id, scheme, value)
);

CREATE TABLE IF NOT EXISTS entity_attributes (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    seed_key TEXT UNIQUE,
    entity_id TEXT NOT NULL REFERENCES entities(id) ON DELETE CASCADE,
    key TEXT NOT NULL,
    value_text TEXT NOT NULL,
    unit TEXT,
    source_id TEXT NOT NULL REFERENCES sources(id),
    valid_from TEXT,
    valid_to TEXT,
    verification_status TEXT NOT NULL DEFAULT 'verified'
);

CREATE TABLE IF NOT EXISTS entity_relations (
    id TEXT PRIMARY KEY,
    source_entity_id TEXT NOT NULL REFERENCES entities(id) ON DELETE CASCADE,
    predicate TEXT NOT NULL,
    target_entity_id TEXT NOT NULL REFERENCES entities(id) ON DELETE CASCADE,
    source_id TEXT NOT NULL REFERENCES sources(id),
    valid_from TEXT,
    valid_to TEXT,
    verification_status TEXT NOT NULL DEFAULT 'verified'
);

CREATE TABLE IF NOT EXISTS spatial_features (
    entity_id TEXT PRIMARY KEY REFERENCES entities(id) ON DELETE CASCADE,
    geometry_json TEXT NOT NULL,
    source_id TEXT NOT NULL REFERENCES sources(id)
);

CREATE TABLE IF NOT EXISTS entity_locations (
    entity_id TEXT PRIMARY KEY REFERENCES entities(id) ON DELETE CASCADE,
    latitude REAL NOT NULL,
    longitude REAL NOT NULL,
    label TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'approximate',
    source_id TEXT NOT NULL REFERENCES sources(id)
);

CREATE TABLE IF NOT EXISTS discoveries (
    id TEXT PRIMARY KEY,
    entity_id TEXT NOT NULL REFERENCES entities(id) ON DELETE CASCADE,
    place_id TEXT REFERENCES entities(id) ON DELETE SET NULL,
    title TEXT NOT NULL,
    summary TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS media_assets (
    id TEXT PRIMARY KEY,
    kind TEXT NOT NULL,
    uri TEXT NOT NULL,
    title TEXT NOT NULL,
    creator TEXT,
    source_id TEXT NOT NULL REFERENCES sources(id),
    license_id TEXT NOT NULL REFERENCES licenses(id),
    local_path TEXT,
    offline_allowed INTEGER NOT NULL DEFAULT 0,
    redistribution_allowed INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS content_documents (
    id TEXT PRIMARY KEY,
    entity_id TEXT NOT NULL REFERENCES entities(id) ON DELETE CASCADE,
    title TEXT NOT NULL,
    language TEXT NOT NULL DEFAULT 'cs'
);

CREATE TABLE IF NOT EXISTS content_blocks (
    id TEXT PRIMARY KEY,
    document_id TEXT NOT NULL REFERENCES content_documents(id) ON DELETE CASCADE,
    position INTEGER NOT NULL,
    kind TEXT NOT NULL,
    title TEXT,
    body_text TEXT,
    media_id TEXT REFERENCES media_assets(id) ON DELETE SET NULL,
    entity_id TEXT REFERENCES entities(id) ON DELETE CASCADE,
    config_json TEXT NOT NULL DEFAULT '{}',
    UNIQUE(document_id, position)
);

CREATE TABLE IF NOT EXISTS entity_media (
    entity_id TEXT NOT NULL REFERENCES entities(id) ON DELETE CASCADE,
    media_id TEXT NOT NULL REFERENCES media_assets(id) ON DELETE CASCADE,
    role TEXT NOT NULL,
    hotspot_json TEXT,
    PRIMARY KEY (entity_id, media_id, role)
);

CREATE INDEX IF NOT EXISTS idx_entities_type ON entities(type_id);
CREATE INDEX IF NOT EXISTS idx_relations_source ON entity_relations(source_entity_id);
CREATE INDEX IF NOT EXISTS idx_relations_target ON entity_relations(target_entity_id);
CREATE INDEX IF NOT EXISTS idx_discoveries_place ON discoveries(place_id);
CREATE INDEX IF NOT EXISTS idx_entity_locations_coordinates ON entity_locations(latitude, longitude);
CREATE INDEX IF NOT EXISTS idx_attributes_entity ON entity_attributes(entity_id);
CREATE INDEX IF NOT EXISTS idx_documents_entity ON content_documents(entity_id);
CREATE INDEX IF NOT EXISTS idx_blocks_document ON content_blocks(document_id, position);
CREATE INDEX IF NOT EXISTS idx_media_source ON media_assets(source_id);

CREATE VIRTUAL TABLE IF NOT EXISTS entity_search USING fts5(
    entity_id UNINDEXED,
    label,
    description
);

PRAGMA user_version = 1;
"#;
