use reqwest;
use serde::Deserialize;

use eframe::egui;
fn main() {
    #[derive(Debug, Deserialize)]
    struct Forecast {
        current: Current,
    }

    #[derive(Debug, Deserialize)]
    struct Current {
        time: String,
        temperature_2m: f32,
    }

    let url = "https://api.open-meteo.com/v1/forecast?latitude=51.2217&longitude=6.7762&models=icon_seamless&current=temperature_2m&timezone=Europe%2FBerlin";
    let resp = reqwest::blocking::get(url)
        .unwrap()
        .json::<Forecast>()
        .unwrap();

    println!("Zeit: {:?}", resp.current.time);
    println!("Stundenweise Temperaturen: {:?}", resp.current.temperature_2m);

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([170.0, 350.0]) // Fenstergröße in Pixel
            .with_resizable(false),
        ..Default::default()
    };
    
    let _ = eframe::run_native(
        "Angus",
        native_options,
        Box::new(move |_cc| {
            egui_extras::install_image_loaders(&_cc.egui_ctx);
            let app = MyEguiApp { 
                _datetime: resp.current.time,
                temp: resp.current.temperature_2m
            };
            Ok(Box::new(app))
        }),
    );
}

#[derive(Default)]
struct MyEguiApp {
    _datetime: String,
    temp: f32,
}

impl MyEguiApp {
    fn test(&mut self, ctx: &egui::Context) {
        let img_path;

        match self.temp {
            -10.0..4.0 => img_path = egui::include_image!("../sprites/angus2_cold.png"),
            5.0..14.0 => img_path = egui::include_image!("../sprites/angus2_little_cold.png"),
            15.0..17.0 => img_path = egui::include_image!("../sprites/angus2_normal.png"),
            18.0..22.0 => img_path = egui::include_image!("../sprites/angus2_warm.png"), 
            _ => img_path = egui::include_image!("../sprites/angus.png")
        };

        egui::CentralPanel::default().show(ctx, |ui| {
            //ui.heading(&mut self.datetime);
            ui.vertical_centered(|ui| {        
                ui.add(
                    egui::Image::new(img_path)
                        .texture_options(egui::TextureOptions::NEAREST)
                        .max_width(150.0)
                );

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
