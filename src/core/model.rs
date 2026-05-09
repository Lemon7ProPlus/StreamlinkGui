// src/core/model.rs

#[derive(Debug, Clone, PartialEq)]
pub enum AppStatus {

    Idle,

    Checking,

    Online,

    Offline,

    LaunchingPlayer,

    Playing,

}

#[derive(Debug, Clone)]
pub struct StreamQuality {

    pub name: String,

    pub url: String,

}

#[derive(Debug, Clone, Default)]
pub struct StreamMetadata {

    pub id: String,

    pub author: String,

    pub category: String,

    pub title: String,
    
}

#[derive(Debug, Clone)]
pub struct StreamInfo {

    pub metadata: Option<StreamMetadata>,

    pub qualities: Vec<StreamQuality>,

}

