// src/app/json.rs

use std::collections::HashMap;

use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct StreamlinkJson {
    pub metadata: Option<MetadataJson>,
    pub streams: HashMap<String, StreamJson>,
}

#[derive(Debug, Deserialize)]
pub struct StreamJson {
    pub url: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct MetadataJson {
    pub id: Option<String>,
    pub author: Option<String>,
    pub category: Option<String>,
    pub title: Option<String>,
}

