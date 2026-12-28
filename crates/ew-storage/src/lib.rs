//! SQLite storage for Exploratory World's local knowledge graph.

mod model;
mod repository;
mod schema;
mod seed;

pub use model::{
    AttributeRecord, ContentBlockRecord, DiscoveryMarker, DiscoveryRecord, DocumentDetail,
    DocumentRecord, EntityDetail, EntityLocationRecord, EntityMediaRecord, EntityRecord,
    MediaAssetRecord, RelationRecord, SourceRecord,
};
pub use repository::{Database, StorageError};
