use eframe::{egui};
use crate::weather;

pub fn create_ui(weather: weather::Forecast){
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([365.0, 420.])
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
}

impl MyEguiApp {
    fn test(&mut self, ctx: &egui::Context) {
        let to_paint: Vec<egui::Image<'static>> = get_angus(self.temp);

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

fn get_angus(temp: f32) -> Vec<egui::Image<'static>> {
    let mut arr = Vec::new();

    if temp < 5.0 {
        arr.push(egui::Image::new(egui::include_image!("../sprites/scarf.png")).texture_options(egui::TextureOptions::NEAREST));
        arr.push(egui::Image::new(egui::include_image!("../sprites/earwarmer.png")).texture_options(egui::TextureOptions::NEAREST));
        arr.push(egui::Image::new(egui::include_image!("../sprites/gloves.png")).texture_options(egui::TextureOptions::NEAREST));
        arr.push(egui::Image::new(egui::include_image!("../sprites/winterboots.png")).texture_options(egui::TextureOptions::NEAREST));
    }
    //arr.push(egui::Image::new(egui::include_image!("../sprites/hat_scarf.png")).texture_options(egui::TextureOptions::NEAREST));

    return arr;
}
