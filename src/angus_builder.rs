pub fn get_angus(temp: f32) -> Vec<egui::Image<'static>> {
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
