// src/core/reducer.rs

use crate::core::{
    action::Action, 
    effect::Effect, 
    model::AppStatus, 
    state::AppState
};

pub fn reduce(
    state: &mut AppState,
    action: Action,
) -> Vec<Effect> {

    let mut effects = vec![];

    match action {

        Action::InputUrl(url) => {
            
            state.current_url = url;

            state.status = AppStatus::Idle;
            state.status_line = "Idel".to_string();

            state.stream_info = None;
            state.selected_quality = None;
        }

        Action::CheckStream => {

            let url = state.current_url.trim();

            if url.is_empty() {
                state.status_line = "Invalid URL.".to_string();
                return effects;
            }

            state.current_request_id += 1;
            let request_id = state.current_request_id;

            state.status = AppStatus::Checking;
            state.status_line = "Checking stream...".to_string();

            effects.push(Effect::QueryStream { 
                request_id,
                stream_url: url.to_string(), 
            });
            
        }

        Action::StreamChecked{
            request_id, 
            result
        } => {

            if request_id != state.current_request_id {
                return effects;
            }
            
            match result {

                Ok(info) => {
                    state.selected_quality = info.qualities
                        .iter()
                        .find(|q| q.name == "best")
                        .or_else(|| info.qualities.first())
                        .cloned();

                    state.stream_info = Some(info);

                    state.status = AppStatus::Online;
                    state.status_line = "Stream online.".to_string();

                    let url = state.current_url.trim();

                    if !url.is_empty() {
                        state.history.retain(|u| u != url);
                        state.history.insert(0, url.to_string());
                        if state.history.len() > 20 {
                            state.history.truncate(20);
                        }
                    }
                }

                Err(err) => {
                    state.status = AppStatus::Offline;
                    state.status_line = format!("Error: {}", err);
                }
            }


        }

        Action::SelectQuality(q) => {

            state.selected_quality = Some(q);

        }

        Action::Play => {

            if let Some(q) = &state.selected_quality {

                state.status = AppStatus::LaunchingPlayer;
                state.status_line = "Launching player...".to_string();

                effects.push(Effect::PlayStream {
                    stream_url: q.url.clone() 
                });

            }

        }

        Action::Stop => {

            effects.push(Effect::StopPlayer);

        }

        Action::PlayerStarted => {

            state.status = AppStatus::Playing;
            state.status_line = "Playing.".to_string();

        }

        Action::PlayerStopped => {

            state.status = AppStatus::Online;
            state.status_line = "Player exited.".to_string();

            state.status_generation += 1;

            effects.push(Effect::DelayReadyStatus{
                generation: state.status_generation,
            });

        }

        Action::ReadyStatus{
            generation
        } => {

            if generation != state.status_generation {
                return effects;
            }

            if state.status == AppStatus::Online {
                state.status_line = "Ready.".to_string();
            }
        }
    }

    effects
}