// src/core/action.rs

use crate::core::model::{StreamInfo, StreamQuality};

#[derive(Debug, Clone)]
pub enum Action {
    InputUrl(String),

    CheckStream,

    StreamChecked{
        request_id: u64,
        result: Result<StreamInfo, String>
    },

    SelectQuality(StreamQuality),

    Play,

    Stop,

    PlayerStarted,

    PlayerStopped,
    
    ReadyStatus{
        generation: u64,
    },
}