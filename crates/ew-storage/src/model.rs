#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntityRecord {
    pub id: String,
    pub type_id: String,
    pub type_label: String,
    pub label: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelationRecord {
    pub predicate: String,
    pub target_id: String,
    pub target_label: String,
    pub target_type_id: String,
    pub source_id: String,
    pub valid_from: Option<String>,
    pub valid_to: Option<String>,
    pub verification_status: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttributeRecord {
    pub key: String,
    pub value_text: String,
    pub unit: Option<String>,
    pub source_id: String,
    pub valid_from: Option<String>,
    pub valid_to: Option<String>,
    pub verification_status: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceRecord {
    pub id: String,
    pub title: String,
    pub url: String,
    pub license_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntityDetail {
    pub entity: EntityRecord,
    pub source: SourceRecord,
    pub relations: Vec<RelationRecord>,
    pub attributes: Vec<AttributeRecord>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveryRecord {
    pub id: String,
    pub entity_id: String,
    pub entity_label: String,
    pub entity_type_id: String,
    pub title: String,
    pub summary: String,
    pub place_id: Option<String>,
    pub place_label: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EntityLocationRecord {
    pub entity_id: String,
    pub latitude: f64,
    pub longitude: f64,
    pub label: String,
    pub status: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DiscoveryMarker {
    pub entity_id: String,
    pub title: String,
    pub latitude: f64,
    pub longitude: f64,
    pub label: String,
    pub status: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentRecord {
    pub id: String,
    pub entity_id: String,
    pub title: String,
    pub language: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaAssetRecord {
    pub id: String,
    pub kind: String,
    pub uri: String,
    pub title: String,
    pub creator: Option<String>,
    pub source_id: String,
    pub license_id: String,
    pub local_path: Option<String>,
    pub offline_allowed: bool,
    pub redistribution_allowed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContentBlockRecord {
    pub id: String,
    pub document_id: String,
    pub position: i32,
    pub kind: String,
    pub title: Option<String>,
    pub body_text: Option<String>,
    pub media_id: Option<String>,
    pub entity_id: Option<String>,
    pub config_json: String,
    pub media: Option<MediaAssetRecord>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentDetail {
    pub document: DocumentRecord,
    pub blocks: Vec<ContentBlockRecord>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntityMediaRecord {
    pub media_id: String,
    pub role: String,
    pub hotspot_json: Option<String>,
}
