// src/ui/adapter.rs

use std::sync::Arc;

use eframe::egui;

use crate::{app::application::Application, gui::ui};

pub struct EguiApp {
    app: Application,
}

impl EguiApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        Self::setup_custom_fonts(&cc.egui_ctx);
        Self {
            app: Application::new(), 
        }
    }
    fn setup_custom_fonts(ctx: &egui::Context) {
        let mut fonts = egui::FontDefinitions::default();
        let font_candidates = [
            "C:\\Windows\\Fonts\\msyhbd.ttc", // 微软雅黑 粗体
            "C:\\Windows\\Fonts\\msyh.ttc",   // 微软雅黑 常规
            "C:\\Windows\\Fonts\\simhei.ttf", // 黑体
            "C:\\Windows\\Fonts\\simsun.ttc", // 宋体
        ];
        let mut font_data = None;
        for path in font_candidates {
            if let Ok(data) = std::fs::read(path) {
                font_data = Some(data);
                break;
            }
        }

        if let Some(data) = font_data {
            fonts.font_data.insert("sys_font".to_owned(), Arc::new(egui::FontData::from_owned(data)).into());
            fonts.families.get_mut(&egui::FontFamily::Proportional).unwrap().insert(0, "sys_font".to_owned());
            fonts.families.get_mut(&egui::FontFamily::Monospace).unwrap().push("sys_font".to_owned());
            ctx.set_fonts(fonts);
        }
    }
}

impl eframe::App for EguiApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame){
        self.app.update();
        let mut actions = Vec::new();
        ui::render(
            ui, 
            &self.app.state, 
            |action|{
                actions.push(action);
            }
        );
        for action in actions {
            self.app.dispatch(action);
        }
        ui.request_repaint();
    }
}