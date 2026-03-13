//The Ides is, that the function "get_angus" gives a struct angus back and base of of that struct
//all the cloth and the look of Angus will be compiled. This makes future changes easier and I
//think that stuff like random picks of things like shirt for variation will be easier
pub struct Angus { 
    head: bool,
    shirt: bool,
    umbrella: bool,
    scarf: bool,
    earwarmer: bool,
    gloves: bool,
    sunglasses: bool,
}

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
