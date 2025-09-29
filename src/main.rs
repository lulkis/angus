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

    let native_options = eframe::NativeOptions::default();
    eframe::run_native(
        "My egui App",
        native_options,
        Box::new(move |_cc| {
            egui_extras::install_image_loaders(&_cc.egui_ctx);
            let app = MyEguiApp { 
                datetime: resp.current.time,
                temp: resp.current.temperature_2m
            };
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
        egui::CentralPanel::default().show(ctx, |ui| {
           ui.heading(self.temp.to_string() + "°C");
           ui.heading(&mut self.datetime);
           ui.add(
                egui::Image::new(egui::include_image!("../sprites/angus.png")).texture_options(egui::TextureOptions::NEAREST)
            );
        });
        
    }

    fn new(_cc: &eframe::CreationContext) -> Self {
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
