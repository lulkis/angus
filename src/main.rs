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
    eframe::run_native("My egui App", native_options, Box::new(|cc| Ok(Box::new(MyEguiApp::new(cc)))));
}

#[derive(Default)]
struct MyEguiApp {}

impl MyEguiApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // Customize egui here with cc.egui_ctx.set_fonts and cc.egui_ctx.set_visuals.
        // Restore app state using cc.storage (requires the "persistence" feature).
        // Use the cc.gl (a glow::Context) to create graphics shaders and buffers that you can use
        // for e.g. egui::PaintCallback.
        Self::default()
    }
}

impl eframe::App for MyEguiApp {
   fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
       egui::CentralPanel::default().show(ctx, |ui| {
           ui.heading("Hello World!");
       });
   }
}
