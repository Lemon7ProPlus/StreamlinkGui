// src/gui/ui.rs

use eframe::egui;

use crate::core::{
    action::Action, 
    model::AppStatus, 
    state::AppState
};

pub fn render(
    ui: &mut egui::Ui,
    state: &AppState,
    mut dispatch: impl FnMut(Action),
){
    // Logs
    egui::Panel::bottom("logs_panel").show_inside(ui, |ui|{

        ui.add_space(4.0);

        if state.status_line.is_empty(){

            ui.label("Ready.".to_string());

        } else {

            ui.label(&state.status_line);
        }

        ui.add_space(4.0);

    });

    
    
    egui::CentralPanel::default().show_inside(ui, |ui|{

        ui.add_space(4.0);

        ui.heading("Streamlink GUI");

        ui.add_space(4.0);

        ui.separator();

        // url + check
        ui.horizontal(|ui|{

            ui.label("地址：");

            ui.spacing_mut().interact_size.y = 24.0;

            let mut url = state.current_url.clone();

            let response = ui.add_sized(
                [220.0, 24.0], 
                egui::TextEdit::singleline(&mut url)
            );

            if response.changed() {
                dispatch(
                    Action::InputUrl(url.clone())
                );
            }

            // 回车键捕获
            if response.lost_focus() && ui.input(|i| 
                i.key_pressed(egui::Key::Enter)
            ) {
                dispatch(
                    Action::CheckStream
                );
                    
            }

            let has_history = !state.history.is_empty();

            ui.add_enabled_ui(
                has_history, 
                |ui|{
                egui::ComboBox::from_id_salt("url_history")
                    .width(25.0)
                    .show_ui(ui, |ui| {

                        for history_url in &state.history {

                            if ui.selectable_label(
                                false, 
                                history_url
                            ).clicked() {

                                dispatch(
                                    Action::InputUrl(history_url.clone())
                                );

                                ui.close_kind(egui::UiKind::Menu);
                            }
                        }
                });
            });

            if ui.add_enabled(
                state.can_check(), 
                egui::Button::new("Check").min_size([50.0, 24.0].into())
            ).clicked() {
                
                dispatch(
                    Action::CheckStream
                );
            }


        });

        ui.add_space(8.0);

        // Quality + Play + Stop
        ui.horizontal(|ui|{

            // Quality
            let quality_enabled = state.is_online() || state.is_playing();

            let selected_text = state.selected_quality.as_ref().map(|q| q.name.clone()).unwrap_or("Select".into());

            ui.horizontal(|ui|{

                ui.label("质量：");

                ui.spacing_mut().interact_size.y = 24.0;

                ui.add_enabled_ui(quality_enabled, |ui| {
                    egui::ComboBox::from_id_salt("quality_combo")
                        .width(255.0)
                        .selected_text(selected_text)
                        .show_ui(ui, |ui| {

                            if let Some(info) = &state.stream_info {

                                for quality in &info.qualities {
                                    
                                    let selected = state.selected_quality
                                        .as_ref()
                                        .map(|q| q.name.as_str()) == Some(quality.name.as_str());

                                    if ui.selectable_label(selected, &quality.name).clicked() {

                                        dispatch(Action::SelectQuality(quality.clone()));

                                    }
                                }
                            }
                        });
                });
            });

            // Play and stop
            
            let play_enbaled = state.can_play();

            let stop_enabled = state.can_stop();

            let (button_label, enabled) = if state.status == AppStatus::Playing {

                ("Stop", stop_enabled)

            } else {

                ("Play", play_enbaled)

            };

            if ui.add_enabled(enabled, egui::Button::new(button_label).min_size([50.0, 24.0].into())).clicked() {

                if state.status == AppStatus::Playing {

                    dispatch(Action::Stop);

                } else {

                    dispatch(Action::Play);

                }
            }

        });

        ui.separator();   

        // Metadata
        ui.group(|ui|{

            ui.set_width(350.0);

            ui.set_height(100.0);

            ui.label("Metadata");

            if let Some(info) = &state.stream_info {

                if let Some(meta) = &info.metadata {

                    ui.label(format!("ID: {}", meta.id));

                    ui.label(format!("Title:{}", meta.title));

                    ui.label(format!("Author:{}", meta.author));

                    ui.label(format!("Category:{}", meta.category));

                } else {

                    ui.label("No metadata founded");

                }
            } else {

                ui.label("Not loaded");
                
            }
        });
    });
}