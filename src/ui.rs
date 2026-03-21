use eframe::{egui};
use egui::{Rect, Sense, Layout, Align2, TextStyle};
use crate::weather;
use crate::angus_builder;

pub fn create_ui(weather: weather::Forecast){
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([365.0, 460.])
            .with_resizable(false),
        ..Default::default()
    };

    let _ = eframe::run_native(
        "Angus",
        native_options,
        Box::new(move |_cc| {
            egui_extras::install_image_loaders(&_cc.egui_ctx);
            let app = MyEguiApp {
                datetime: weather.current.time,
                temp: weather.current.temperature_2m,
                clouds: weather.current.cloud_cover,
                rain: weather.current.rain,
                snow: weather.current.snowfall,
                wind: weather.current.wind_speed_10m,
            };

            let mut visuals = egui::Visuals::dark();
            visuals.panel_fill = egui::Color32::from_rgb(5, 5, 5);
            visuals.override_text_color = Some(egui::Color32::from_rgb(250, 250, 250));
            _cc.egui_ctx.set_visuals(visuals);

            Ok(Box::new(app))
        }),
    );
}

#[derive(Default)]
struct MyEguiApp {
    datetime: String,
    temp: f32,
    clouds: f32,
    rain: f32,
    snow: f32,
    wind: f32,
}

impl MyEguiApp {
    fn test(&mut self, ctx: &egui::Context) {
        let to_paint: Vec<egui::Image<'static>> = angus_builder::get_angus(self.temp);

        println!("{}", self.clouds);
        println!("{}", self.rain);
        println!("{}", self.snow);
        println!("{}", self.wind);

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                let height = 28.0;
                let avail = ui.available_rect_before_wrap();
                let area_rect = Rect::from_min_size(avail.min, egui::vec2(avail.width(), height));

                let frame = egui::Frame::new().fill(egui::Color32::from_rgb(250, 250, 250));
            });

            ui.add_space(28.0);
            ui.vertical_centered(|ui| {
                let base_response = ui.add(
                    egui::Image::new(egui::include_image!("../sprites/backgrounds/background.png"))
                        .texture_options(egui::TextureOptions::NEAREST)
                        .max_width(350.0)
                );

                ui.put(base_response.rect, egui::Image::new(egui::include_image!("../sprites/angus.png")).texture_options(egui::TextureOptions::NEAREST));
                for image in to_paint {
                    ui.put(base_response.rect, image);
                }
                ui.add_space(8.0);
                ui.add(
                    egui::Label::new(egui::RichText::new(self.temp.to_string() + "°C").size(32.0))
                );
            });
        });

    }

    fn _new(_cc: &eframe::CreationContext) -> Self {
        Self::default()
    }
}

impl eframe::App for MyEguiApp {
   fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.test(ctx);
   }
}
