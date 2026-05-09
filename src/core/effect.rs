// src/core/effect.rs

#[derive(Debug)]
pub enum Effect {

    QueryStream{
        request_id: u64,
        stream_url: String,
    },

    PlayStream{
        stream_url: String,
    },

    StopPlayer,

    DelayReadyStatus{
        generation: u64,
    },
}