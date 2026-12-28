use std::collections::BTreeMap;

use ew_core::load_countries;
use rusqlite::{params, Transaction};
use serde::Deserialize;

use crate::repository::StorageError;

const KNOWLEDGE_SEED: &str = include_str!("../../../data/seed/knowledge.json");
const NATURAL_EARTH_SOURCE: &str = "natural-earth";

#[derive(Debug, Deserialize)]
struct SeedFile {
    entity_types: Vec<SeedEntityType>,
    entities: Vec<SeedEntity>,
    #[serde(default)]
    attributes: Vec<SeedAttribute>,
    relations: Vec<SeedRelation>,
    #[serde(default)]
    locations: Vec<SeedLocation>,
    discoveries: Vec<SeedDiscovery>,
    #[serde(default)]
    media_assets: Vec<SeedMediaAsset>,
    #[serde(default)]
    documents: Vec<SeedDocument>,
    #[serde(default)]
    content_blocks: Vec<SeedContentBlock>,
    #[serde(default)]
    entity_media: Vec<SeedEntityMedia>,
}

#[derive(Debug, Deserialize)]
struct SeedEntityType {
    id: String,
    parent_id: Option<String>,
    label: String,
}

#[derive(Debug, Deserialize)]
struct SeedEntity {
    id: String,
    type_id: String,
    label: String,
    description: String,
    #[serde(default)]
    identifiers: BTreeMap<String, String>,
    source: SeedSource,
}

#[derive(Debug, Deserialize)]
struct SeedSource {
    id: String,
    title: String,
    url: String,
    license_id: String,
}

#[derive(Debug, Deserialize)]
struct SeedAttribute {
    entity_id: String,
    key: String,
    value_text: String,
    unit: Option<String>,
    source_id: String,
    valid_from: Option<String>,
    valid_to: Option<String>,
    #[serde(default = "verified")]
    verification_status: String,
}

#[derive(Debug, Deserialize)]
struct SeedRelation {
    source_entity_id: String,
    predicate: String,
    target_entity_id: String,
    source_id: String,
    valid_from: Option<String>,
    valid_to: Option<String>,
    #[serde(default = "verified")]
    verification_status: String,
}

#[derive(Debug, Deserialize)]
struct SeedLocation {
    entity_id: String,
    latitude: f64,
    longitude: f64,
    label: String,
    #[serde(default = "approximate")]
    status: String,
    source_id: String,
}

#[derive(Debug, Deserialize)]
struct SeedDiscovery {
    id: String,
    entity_id: String,
    place_id: Option<String>,
    title: String,
    summary: String,
}

#[derive(Debug, Deserialize)]
struct SeedMediaAsset {
    id: String,
    kind: String,
    uri: String,
    title: String,
    creator: Option<String>,
    source: SeedSource,
    license_id: String,
    local_path: Option<String>,
    offline_allowed: bool,
    redistribution_allowed: bool,
}

#[derive(Debug, Deserialize)]
struct SeedDocument {
    id: String,
    entity_id: String,
    title: String,
    language: String,
}

#[derive(Debug, Deserialize)]
struct SeedContentBlock {
    id: String,
    document_id: String,
    position: i32,
    kind: String,
    title: Option<String>,
    body_text: Option<String>,
    media_id: Option<String>,
    entity_id: Option<String>,
    config_json: Option<String>,
}

#[derive(Debug, Deserialize)]
struct SeedEntityMedia {
    entity_id: String,
    media_id: String,
    role: String,
    hotspot_json: serde_json::Value,
}

fn verified() -> String {
    "verified".to_string()
}

fn approximate() -> String {
    "approximate".to_string()
}

pub fn import(transaction: &Transaction) -> Result<(), StorageError> {
    insert_licenses(transaction)?;
    insert_natural_earth_source(transaction)?;
    let seed: SeedFile = serde_json::from_str(KNOWLEDGE_SEED)
        .map_err(|error| StorageError::InvalidSeed(error.to_string()))?;

    for entity_type in &seed.entity_types {
        transaction.execute(
            "INSERT OR IGNORE INTO entity_types(id, parent_id, label) VALUES (?1, ?2, ?3)",
            params![entity_type.id, entity_type.parent_id, entity_type.label],
        )?;
    }

    import_countries(transaction)?;

    for entity in &seed.entities {
        insert_source(transaction, &entity.source)?;
        transaction.execute(
            "INSERT OR IGNORE INTO entities(id, type_id, label, description, source_id) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                entity.id,
                entity.type_id,
                entity.label,
                entity.description,
                entity.source.id
            ],
        )?;
        transaction.execute(
            "INSERT OR IGNORE INTO entity_labels(entity_id, lang, label) VALUES (?1, 'cs', ?2)",
            params![entity.id, entity.label],
        )?;
        for (scheme, value) in &entity.identifiers {
            transaction.execute(
                "INSERT OR IGNORE INTO entity_identifiers(entity_id, scheme, value) VALUES (?1, ?2, ?3)",
                params![entity.id, scheme, value],
            )?;
        }
        index_entity(transaction, &entity.id, &entity.label, &entity.description)?;
    }

    for location in &seed.locations {
        transaction.execute(
            "INSERT OR IGNORE INTO entity_locations(entity_id, latitude, longitude, label, status, source_id) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                location.entity_id,
                location.latitude,
                location.longitude,
                location.label,
                location.status,
                location.source_id
            ],
        )?;
    }

    for attribute in &seed.attributes {
        let seed_key = format!(
            "{}:{}:{}:{}",
            attribute.entity_id, attribute.key, attribute.source_id, attribute.value_text
        );
        transaction.execute(
            "INSERT OR IGNORE INTO entity_attributes(seed_key, entity_id, key, value_text, unit, source_id, valid_from, valid_to, verification_status) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                seed_key,
                attribute.entity_id,
                attribute.key,
                attribute.value_text,
                attribute.unit,
                attribute.source_id,
                attribute.valid_from,
                attribute.valid_to,
                attribute.verification_status
            ],
        )?;
    }

    for relation in &seed.relations {
        let relation_id = format!(
            "{}:{}:{}:{}",
            relation.source_entity_id,
            relation.predicate,
            relation.target_entity_id,
            relation.source_id
        );
        transaction.execute(
            "INSERT OR IGNORE INTO entity_relations(id, source_entity_id, predicate, target_entity_id, source_id, valid_from, valid_to, verification_status) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                relation_id,
                relation.source_entity_id,
                relation.predicate,
                relation.target_entity_id,
                relation.source_id,
                relation.valid_from,
                relation.valid_to,
                relation.verification_status
            ],
        )?;
    }

    for discovery in &seed.discoveries {
        transaction.execute(
            "INSERT OR IGNORE INTO discoveries(id, entity_id, place_id, title, summary) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                discovery.id,
                discovery.entity_id,
                discovery.place_id,
                discovery.title,
                discovery.summary
            ],
        )?;
    }

    for media in &seed.media_assets {
        insert_source(transaction, &media.source)?;
        transaction.execute(
            "INSERT OR IGNORE INTO media_assets(id, kind, uri, title, creator, source_id, license_id, local_path, offline_allowed, redistribution_allowed) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                media.id,
                media.kind,
                media.uri,
                media.title,
                media.creator,
                media.source.id,
                media.license_id,
                media.local_path,
                media.offline_allowed as i32,
                media.redistribution_allowed as i32
            ],
        )?;
    }

    for document in &seed.documents {
        transaction.execute(
            "INSERT OR IGNORE INTO content_documents(id, entity_id, title, language) VALUES (?1, ?2, ?3, ?4)",
            params![document.id, document.entity_id, document.title, document.language],
        )?;
    }

    for block in &seed.content_blocks {
        transaction.execute(
            "INSERT OR IGNORE INTO content_blocks(id, document_id, position, kind, title, body_text, media_id, entity_id, config_json) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                block.id,
                block.document_id,
                block.position,
                block.kind,
                block.title,
                block.body_text,
                block.media_id,
                block.entity_id,
                block.config_json.as_deref().unwrap_or("{}")
            ],
        )?;
    }

    for media in &seed.entity_media {
        transaction.execute(
            "INSERT OR IGNORE INTO entity_media(entity_id, media_id, role, hotspot_json) VALUES (?1, ?2, ?3, ?4)",
            params![
                media.entity_id,
                media.media_id,
                media.role,
                media.hotspot_json.to_string()
            ],
        )?;
    }

    Ok(())
}

fn insert_licenses(transaction: &Transaction) -> Result<(), StorageError> {
    let licenses = [
        (
            "public-domain",
            "Public domain",
            "https://www.naturalearthdata.com/about/terms-of-use/",
            1,
            1,
        ),
        (
            "wikipedia_cc_by_sa_4_0",
            "Creative Commons Attribution-ShareAlike 4.0",
            "https://creativecommons.org/licenses/by-sa/4.0/",
            1,
            1,
        ),
        (
            "cc0",
            "CC0 1.0 Universal",
            "https://creativecommons.org/publicdomain/zero/1.0/",
            1,
            1,
        ),
        (
            "csiro-reference",
            "CSIRO source reference — no media reuse granted",
            "https://www.csiro.au/en/about/policies/legal/copyright",
            0,
            0,
        ),
        (
            "youtube-official-embed",
            "YouTube official embedded player — online only",
            "https://www.youtube.com/t/terms",
            0,
            0,
        ),
    ];
    for (id, name, url, offline, redistribution) in licenses {
        transaction.execute(
            "INSERT OR IGNORE INTO licenses(id, name, url, allow_offline, allow_redistribution) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![id, name, url, offline, redistribution],
        )?;
    }
    Ok(())
}

fn insert_natural_earth_source(transaction: &Transaction) -> Result<(), StorageError> {
    transaction.execute(
        "INSERT OR IGNORE INTO sources(id, title, url, license_id) VALUES (?1, ?2, ?3, ?4)",
        params![
            NATURAL_EARTH_SOURCE,
            "Natural Earth — Admin 0 Countries, 110m",
            "https://www.naturalearthdata.com/",
            "public-domain"
        ],
    )?;
    transaction.execute(
        "INSERT OR IGNORE INTO sources(id, title, url, license_id) VALUES (?1, ?2, ?3, ?4)",
        params![
            "original-demo",
            "Original Exploratory World demo media and illustrative location",
            "https://github.com/cybershaman666/exploratory-world",
            "cc0"
        ],
    )?;
    Ok(())
}

fn import_countries(transaction: &Transaction) -> Result<(), StorageError> {
    let countries = load_countries().map_err(StorageError::InvalidSeed)?;
    for country in countries {
        transaction.execute(
            "INSERT OR IGNORE INTO entities(id, type_id, label, description, source_id) VALUES (?1, 'place', ?2, ?3, ?4)",
            params![
                country.id,
                country.name,
                format!("Země nebo území: {}.", country.name),
                NATURAL_EARTH_SOURCE
            ],
        )?;
        transaction.execute(
            "INSERT OR IGNORE INTO entity_labels(entity_id, lang, label) VALUES (?1, 'cs', ?2)",
            params![country.id, country.name],
        )?;
        transaction.execute(
            "INSERT OR IGNORE INTO spatial_features(entity_id, geometry_json, source_id) VALUES (?1, ?2, ?3)",
            params![country.id, country.geometry_json, NATURAL_EARTH_SOURCE],
        )?;
        index_entity(
            transaction,
            &country.id,
            &country.name,
            &format!("Země nebo území: {}.", country.name),
        )?;
    }
    Ok(())
}

fn insert_source(transaction: &Transaction, source: &SeedSource) -> Result<(), StorageError> {
    transaction.execute(
        "INSERT OR IGNORE INTO sources(id, title, url, license_id) VALUES (?1, ?2, ?3, ?4)",
        params![source.id, source.title, source.url, source.license_id],
    )?;
    Ok(())
}

fn index_entity(
    transaction: &Transaction,
    id: &str,
    label: &str,
    description: &str,
) -> Result<(), StorageError> {
    transaction.execute(
        "DELETE FROM entity_search WHERE entity_id = ?1",
        params![id],
    )?;
    transaction.execute(
        "INSERT INTO entity_search(entity_id, label, description) VALUES (?1, ?2, ?3)",
        params![id, label, description],
    )?;
    Ok(())
}
