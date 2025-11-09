use eframe::{egui};
use egui::ImageSource;
use crate::weather;

pub fn create_ui(weather: weather::Forecast){
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([400.0, 400.]) // Fenstergröße in Pixel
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
                temp: weather.current.temperature_2m
            };

            let mut visuals = egui::Visuals::dark();
            visuals.panel_fill = egui::Color32::from_rgb(200, 200, 200); // Sehr dunkles Blau
            visuals.override_text_color = Some(egui::Color32::from_rgb(0, 0, 0));
            _cc.egui_ctx.set_visuals(visuals);

            Ok(Box::new(app))
        }),
    );
}

#[derive(Default)]
struct MyEguiApp {
    datetime: String,
    temp: f32,
}

impl MyEguiApp {
    fn test(&mut self, ctx: &egui::Context) {
        let img_path = get_sprite(self.temp);
            
        egui::CentralPanel::default().show(ctx, |ui| {
            //ui.heading(&mut self.datetime);
            
            //ui.horizontal(|ui| {
            //    ui.heading(self.datetime.clone());
            //
            //    if ui.button("R").clicked() {
            //        println!("Update Weather");
            //    }
            //});

            ui.vertical_centered(|ui| {        
                let _base_response = ui.add(
                    egui::Image::new(img_path)
                        .texture_options(egui::TextureOptions::NEAREST)
                        .max_width(350.0)
                );
                //ui.put(base_response.rect, egui::Image::new(img_path2).texture_options(egui::TextureOptions::NEAREST));

                ui.add(
                    egui::Label::new(egui::RichText::new(self.temp.to_string() + "°C").size(32.0))   
                );
            });
        });
        
    }

    fn _new(_cc: &eframe::CreationContext) -> Self {
        // Customize egui here with cc.egui_ctx.set_fonts and cc.egui_ctx.set_visuals.
        // Restore app state using cc.storage (requires the "persistence" feature).
        // Use the cc.gl (a glow::Context) to create graphics shaders and buffers that you can use
        // for e.g. egui::PaintCallback.
        Self::default()
    }
}

impl eframe::App for MyEguiApp {
   fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.test(ctx);
   }
}

fn get_sprite(temperature: f32) -> ImageSource<'static> {
    match temperature {
        -10.0..5.0 => egui::include_image!("../sprites/angus_cold.png"),
        5.0..15.0 => egui::include_image!("../sprites/angus_little_cold.png"),
        15.0..18.0 => egui::include_image!("../sprites/angus.png"),
        18.0..23.0 => egui::include_image!("../sprites/angus.png"), 
        _ => egui::include_image!("../sprites/angus.png")
    }
}