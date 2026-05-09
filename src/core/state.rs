// src/core/state.rs

use crate::core::model::{
    AppStatus, StreamInfo, StreamQuality
};

#[derive(Debug)]
pub struct AppState {

    pub current_url: String,

    pub stream_info: Option<StreamInfo>,

    pub selected_quality: Option<StreamQuality>,

    pub status: AppStatus,

    pub status_line: String,

    pub current_request_id: u64,

    pub status_generation: u64,

    pub history: Vec<String>,

}

impl AppState {
    pub fn new() -> Self {
        Self { 

            current_url: String::new(), 

            stream_info: Some(StreamInfo { 
                metadata: None, 
                qualities: vec![], 
            }), 

            selected_quality: None, 

            status: AppStatus::Idle, 

            status_line: String::new(), 

            current_request_id: 0, 

            status_generation: 0, 

            history: vec![] 
        }
    }

    // 输入层
    pub fn url_trimmed(&self) -> &str {
        self.current_url.trim()
    }

    pub fn is_url_valid(&self) -> bool {
        !self.url_trimmed().is_empty()
    }

    // FSM 状态
    pub fn is_cheking(&self) -> bool {
        matches!(self.status, AppStatus::Checking)
    }

    pub fn is_playing(&self) -> bool {
        matches!(self.status, AppStatus::Playing)
    }

    pub fn is_online(&self) -> bool {
        matches!(self.status, AppStatus::Online)
    }

    // UI 状态
    pub fn can_check(&self) -> bool {
        self.is_url_valid() && !self.is_cheking()
    }

    pub fn can_play(&self) -> bool {
        self.is_online() && self.selected_quality.is_some()
    }

    pub fn can_stop(&self) -> bool {
        self.is_playing()
    }

}