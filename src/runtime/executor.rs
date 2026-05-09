// src/app/runtime.rs

use tokio::sync::mpsc::UnboundedSender;

use crate::{
    core::{
        action::Action, 
        effect::Effect,
    }, 
    runtime::{
        play, 
        ready, 
        stop
    }, 
    streamlink::query 
};


pub fn spawn(
    effect: Effect,
    tx: UnboundedSender<Action>,
){
    match effect {
        Effect::QueryStream{
            request_id, 
            stream_url, 
            .. 
        } => {

            query::spawn(
                request_id, 
                stream_url, 
                tx
            );
        }

        Effect::PlayStream{
            stream_url
        } => {

            play::spawn(
                stream_url, 
                tx.clone()
            );
        }

        Effect::StopPlayer => {

            stop::spawn(
                tx.clone()
            );
        }

        Effect::DelayReadyStatus{
            generation
        } => {

            ready::spawn(
                generation, 
                tx.clone()
            );
        }
    }
}