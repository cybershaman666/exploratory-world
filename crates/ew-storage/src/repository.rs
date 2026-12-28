use std::path::{Path, PathBuf};

use rusqlite::{params, Connection, OptionalExtension};
use thiserror::Error;

use crate::model::{
    AttributeRecord, ContentBlockRecord, DiscoveryMarker, DiscoveryRecord, DocumentDetail,
    DocumentRecord, EntityDetail, EntityLocationRecord, EntityMediaRecord, EntityRecord,
    MediaAssetRecord, RelationRecord, SourceRecord,
};
use crate::{schema, seed};

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("SQLite error: {0}")]
    Sql(#[from] rusqlite::Error),
    #[error("invalid seed data: {0}")]
    InvalidSeed(String),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

pub struct Database {
    connection: Connection,
}

impl Database {
    pub fn open_in_memory() -> Result<Self, StorageError> {
        Self::initialize(Connection::open_in_memory()?)
    }

    pub fn open_default() -> Result<Self, StorageError> {
        let data_home = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share"))
            })
            .ok_or_else(|| {
                StorageError::InvalidSeed("could not determine the user data directory".to_string())
            })?;
        Self::open(data_home.join("exploratory-world").join("exploratory.db"))
    }

    pub fn open(path: impl AsRef<Path>) -> Result<Self, StorageError> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        Self::initialize(Connection::open(path)?)
    }

    fn initialize(connection: Connection) -> Result<Self, StorageError> {
        connection.execute_batch(schema::SCHEMA)?;
        let mut database = Self { connection };
        let transaction = database.connection.transaction()?;
        seed::import(&transaction)?;
        transaction.commit()?;
        Ok(database)
    }

    pub fn discoveries_for_place(
        &self,
        place_id: Option<&str>,
    ) -> Result<Vec<DiscoveryRecord>, StorageError> {
        let mut statement = self.connection.prepare(
            "SELECT d.id, d.entity_id, e.label, e.type_id, d.title, d.summary, d.place_id, p.label \
             FROM discoveries d \
             JOIN entities e ON e.id = d.entity_id \
             LEFT JOIN entities p ON p.id = d.place_id \
             WHERE (?1 IS NULL OR d.place_id = ?1) \
             ORDER BY d.title",
        )?;
        let rows = statement.query_map(params![place_id], discovery_from_row)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn random_discovery(&self) -> Result<Option<DiscoveryRecord>, StorageError> {
        self.connection
            .query_row(
                "SELECT d.id, d.entity_id, e.label, e.type_id, d.title, d.summary, d.place_id, p.label \
                 FROM discoveries d \
                 JOIN entities e ON e.id = d.entity_id \
                 LEFT JOIN entities p ON p.id = d.place_id \
                 ORDER BY RANDOM() LIMIT 1",
                [],
                discovery_from_row,
            )
            .optional()
            .map_err(StorageError::from)
    }

    pub fn discovery_markers(&self) -> Result<Vec<DiscoveryMarker>, StorageError> {
        let mut statement = self.connection.prepare(
            "SELECT d.entity_id, d.title, l.latitude, l.longitude, l.label, l.status \
             FROM discoveries d \
             JOIN entity_locations l ON l.entity_id = d.entity_id \
             ORDER BY d.title",
        )?;
        let rows = statement.query_map([], |row| {
            Ok(DiscoveryMarker {
                entity_id: row.get(0)?,
                title: row.get(1)?,
                latitude: row.get(2)?,
                longitude: row.get(3)?,
                label: row.get(4)?,
                status: row.get(5)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn entity_location(
        &self,
        entity_id: &str,
    ) -> Result<Option<EntityLocationRecord>, StorageError> {
        self.connection
            .query_row(
                "SELECT entity_id, latitude, longitude, label, status \
                 FROM entity_locations WHERE entity_id = ?1",
                params![entity_id],
                |row| {
                    Ok(EntityLocationRecord {
                        entity_id: row.get(0)?,
                        latitude: row.get(1)?,
                        longitude: row.get(2)?,
                        label: row.get(3)?,
                        status: row.get(4)?,
                    })
                },
            )
            .optional()
            .map_err(StorageError::from)
    }

    pub fn discovery_place_for_entity(
        &self,
        entity_id: &str,
    ) -> Result<Option<String>, StorageError> {
        self.connection
            .query_row(
                "SELECT place_id FROM discoveries \
                 WHERE entity_id = ?1 AND place_id IS NOT NULL ORDER BY id LIMIT 1",
                params![entity_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(StorageError::from)
    }

    pub fn entity_detail(&self, entity_id: &str) -> Result<Option<EntityDetail>, StorageError> {
        let entity_and_source = self
            .connection
            .query_row(
                "SELECT e.id, e.type_id, t.label, e.label, e.description, e.source_id \
                 FROM entities e JOIN entity_types t ON t.id = e.type_id \
                 WHERE e.id = ?1",
                params![entity_id],
                |row| {
                    Ok((
                        EntityRecord {
                            id: row.get(0)?,
                            type_id: row.get(1)?,
                            type_label: row.get(2)?,
                            label: row.get(3)?,
                            description: row.get(4)?,
                        },
                        row.get::<_, String>(5)?,
                    ))
                },
            )
            .optional()?;
        let Some((entity, source_id)) = entity_and_source else {
            return Ok(None);
        };
        let source = self
            .source(&source_id)?
            .ok_or_else(|| StorageError::InvalidSeed(format!("missing source {source_id}")))?;

        let mut relation_statement = self.connection.prepare(
            "SELECT r.predicate, r.target_entity_id, target.label, target.type_id, \
                    r.source_id, r.valid_from, r.valid_to, r.verification_status \
             FROM entity_relations r \
             JOIN entities target ON target.id = r.target_entity_id \
             WHERE r.source_entity_id = ?1 \
             ORDER BY r.predicate, target.label",
        )?;
        let relations = relation_statement
            .query_map(params![entity_id], |row| {
                Ok(RelationRecord {
                    predicate: row.get(0)?,
                    target_id: row.get(1)?,
                    target_label: row.get(2)?,
                    target_type_id: row.get(3)?,
                    source_id: row.get(4)?,
                    valid_from: row.get(5)?,
                    valid_to: row.get(6)?,
                    verification_status: row.get(7)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        let mut attribute_statement = self.connection.prepare(
            "SELECT key, value_text, unit, source_id, valid_from, valid_to, verification_status \
             FROM entity_attributes WHERE entity_id = ?1 ORDER BY key",
        )?;
        let attributes = attribute_statement
            .query_map(params![entity_id], |row| {
                Ok(AttributeRecord {
                    key: row.get(0)?,
                    value_text: row.get(1)?,
                    unit: row.get(2)?,
                    source_id: row.get(3)?,
                    valid_from: row.get(4)?,
                    valid_to: row.get(5)?,
                    verification_status: row.get(6)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(Some(EntityDetail {
            entity,
            source,
            relations,
            attributes,
        }))
    }

    pub fn search_entities(&self, query: &str) -> Result<Vec<EntityRecord>, StorageError> {
        let mut statement = self.connection.prepare(
            "SELECT e.id, e.type_id, t.label, e.label, e.description \
             FROM entity_search s \
             JOIN entities e ON e.id = s.entity_id \
             JOIN entity_types t ON t.id = e.type_id \
             WHERE entity_search MATCH ?1 \
             ORDER BY e.label LIMIT 20",
        )?;
        let rows = statement.query_map(params![query], |row| {
            Ok(EntityRecord {
                id: row.get(0)?,
                type_id: row.get(1)?,
                type_label: row.get(2)?,
                label: row.get(3)?,
                description: row.get(4)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn document_for_entity(
        &self,
        entity_id: &str,
    ) -> Result<Option<DocumentDetail>, StorageError> {
        let document_id = self
            .connection
            .query_row(
                "SELECT id FROM content_documents WHERE entity_id = ?1",
                params![entity_id],
                |row| row.get::<_, String>(0),
            )
            .optional()?;
        match document_id {
            Some(document_id) => self.document(&document_id),
            None => Ok(None),
        }
    }

    pub fn document(&self, document_id: &str) -> Result<Option<DocumentDetail>, StorageError> {
        let document = self
            .connection
            .query_row(
                "SELECT id, entity_id, title, language FROM content_documents WHERE id = ?1",
                params![document_id],
                |row| {
                    Ok(DocumentRecord {
                        id: row.get(0)?,
                        entity_id: row.get(1)?,
                        title: row.get(2)?,
                        language: row.get(3)?,
                    })
                },
            )
            .optional()?;
        let Some(document) = document else {
            return Ok(None);
        };

        let mut statement = self.connection.prepare(
            "SELECT id, document_id, position, kind, title, body_text, media_id, entity_id, config_json \
             FROM content_blocks WHERE document_id = ?1 ORDER BY position",
        )?;
        let mut blocks = statement
            .query_map(params![document_id], |row| {
                Ok(ContentBlockRecord {
                    id: row.get(0)?,
                    document_id: row.get(1)?,
                    position: row.get(2)?,
                    kind: row.get(3)?,
                    title: row.get(4)?,
                    body_text: row.get(5)?,
                    media_id: row.get(6)?,
                    entity_id: row.get(7)?,
                    config_json: row.get(8)?,
                    media: None,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        for block in &mut blocks {
            if let Some(media_id) = block.media_id.as_deref() {
                block.media = self.media_asset(media_id)?;
            }
        }

        Ok(Some(DocumentDetail { document, blocks }))
    }

    pub fn entity_media(
        &self,
        entity_id: &str,
        media_id: &str,
    ) -> Result<Vec<EntityMediaRecord>, StorageError> {
        let mut statement = self.connection.prepare(
            "SELECT media_id, role, hotspot_json FROM entity_media \
             WHERE entity_id = ?1 AND media_id = ?2 ORDER BY role",
        )?;
        let rows = statement.query_map(params![entity_id, media_id], |row| {
            Ok(EntityMediaRecord {
                media_id: row.get(0)?,
                role: row.get(1)?,
                hotspot_json: row.get(2)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    fn media_asset(&self, media_id: &str) -> Result<Option<MediaAssetRecord>, StorageError> {
        self.connection
            .query_row(
                "SELECT id, kind, uri, title, creator, source_id, license_id, local_path, offline_allowed, redistribution_allowed \
                 FROM media_assets WHERE id = ?1",
                params![media_id],
                |row| {
                    Ok(MediaAssetRecord {
                        id: row.get(0)?,
                        kind: row.get(1)?,
                        uri: row.get(2)?,
                        title: row.get(3)?,
                        creator: row.get(4)?,
                        source_id: row.get(5)?,
                        license_id: row.get(6)?,
                        local_path: row.get(7)?,
                        offline_allowed: row.get::<_, i64>(8)? != 0,
                        redistribution_allowed: row.get::<_, i64>(9)? != 0,
                    })
                },
            )
            .optional()
            .map_err(StorageError::from)
    }

    fn source(&self, source_id: &str) -> Result<Option<SourceRecord>, StorageError> {
        self.connection
            .query_row(
                "SELECT id, title, url, license_id FROM sources WHERE id = ?1",
                params![source_id],
                |row| {
                    Ok(SourceRecord {
                        id: row.get(0)?,
                        title: row.get(1)?,
                        url: row.get(2)?,
                        license_id: row.get(3)?,
                    })
                },
            )
            .optional()
            .map_err(StorageError::from)
    }
}

fn discovery_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<DiscoveryRecord> {
    Ok(DiscoveryRecord {
        id: row.get(0)?,
        entity_id: row.get(1)?,
        entity_label: row.get(2)?,
        entity_type_id: row.get(3)?,
        title: row.get(4)?,
        summary: row.get(5)?,
        place_id: row.get(6)?,
        place_label: row.get(7)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seed_is_available_and_idempotent() {
        let mut database = Database::open_in_memory().expect("in-memory database");
        let first_count = database
            .connection
            .query_row("SELECT COUNT(*) FROM entities", [], |row| {
                row.get::<_, i64>(0)
            })
            .unwrap();
        let transaction = database.connection.transaction().unwrap();
        seed::import(&transaction).unwrap();
        transaction.commit().unwrap();
        let second_count = database
            .connection
            .query_row("SELECT COUNT(*) FROM entities", [], |row| {
                row.get::<_, i64>(0)
            })
            .unwrap();
        assert_eq!(first_count, second_count);
        assert!(first_count >= 177);
    }

    #[test]
    fn multimedia_documents_are_queryable() {
        let database = Database::open_in_memory().expect("in-memory database");
        let document = database
            .document_for_entity("vehicle-titanic")
            .expect("document query")
            .expect("Titanic document");
        assert_eq!(document.blocks.len(), 9);
        assert!(document.blocks.iter().any(|block| {
            block.kind == "video_local"
                && block.media.as_ref().is_some_and(|media| {
                    media.local_path.as_deref() == Some("resources/media/demo.mp4")
                })
        }));
        assert!(database
            .document_for_entity("place-paris")
            .unwrap()
            .is_none());
        assert_eq!(
            database
                .entity_media("vehicle-titanic", "media-demo-image")
                .unwrap()
                .len(),
            2
        );
    }

    #[test]
    fn discoveries_and_entity_relations_are_queryable() {
        let database = Database::open_in_memory().expect("in-memory database");
        let discoveries = database
            .discoveries_for_place(Some("CZE"))
            .expect("Czech discoveries");
        assert!(!discoveries.is_empty());
        assert_eq!(database.discoveries_for_place(None).unwrap().len(), 13);
        let detail = database
            .entity_detail("vehicle-titanic")
            .expect("entity detail")
            .expect("entity exists");
        assert!(!detail.source.url.is_empty());
        assert!(detail.relations.iter().any(|relation| {
            relation.predicate == "manufactured_by" && relation.target_id == "org-harland-wolff"
        }));
        assert!(detail.relations.iter().any(|relation| {
            relation.predicate == "sank_in" && relation.valid_from.as_deref() == Some("1912-04-15")
        }));
        assert!(!detail.attributes.is_empty());
        assert!(database.random_discovery().unwrap().is_some());
        assert!(!database.search_entities("most").unwrap().is_empty());
    }

    #[test]
    fn investigator_vertical_slice_is_complete() {
        let database = Database::open_in_memory().expect("in-memory database");
        let markers = database.discovery_markers().expect("discovery markers");
        assert_eq!(markers.len(), 1);
        assert_eq!(markers[0].entity_id, "vehicle-rv-investigator");
        assert_eq!(markers[0].status, "illustrative");
        assert_eq!(
            database
                .entity_location("vehicle-rv-investigator")
                .unwrap()
                .unwrap()
                .status,
            "illustrative"
        );
        assert_eq!(
            database
                .discovery_place_for_entity("building-eiffel")
                .unwrap()
                .as_deref(),
            Some("FRA")
        );

        let document = database
            .document_for_entity("vehicle-rv-investigator")
            .expect("investigator document query")
            .expect("investigator document");
        assert!(document.blocks.iter().any(|block| {
            block.kind == "video_embed"
                && block.media.as_ref().is_some_and(|media| {
                    media.uri == "https://www.youtube.com/embed/Z58Arp5q3Hs"
                        && !media.offline_allowed
                        && !media.redistribution_allowed
                })
        }));
        assert!(document.blocks.iter().any(|block| {
            block.kind == "entity_reference"
                && block.entity_id.as_deref() == Some("tech-diesel-electric")
        }));

        let detail = database
            .entity_detail("vehicle-rv-investigator")
            .expect("investigator detail")
            .expect("investigator entity");
        assert!(detail.attributes.iter().any(|attribute| {
            attribute.key == "propulsion"
                && attribute.verification_status == "official_source_pending"
        }));
        assert!(detail
            .relations
            .iter()
            .any(|relation| { relation.target_id == "tech-diesel-electric" }));
    }
}
