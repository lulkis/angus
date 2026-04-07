pub fn get_angus(temp: f32, clouds: f32) -> Vec<egui::Image<'static>> {
    let mut arr = Vec::new();

    // Adding Cloth based on Temperature (-10°C up to 40°C)
    match temp {
        -10.0..-5.0 => println!("Between -10° and -5°"),
        -5.0..0.0 => println!("Between -5° and 0°"),
        0.0..5.0 => {
            arr.push(egui::Image::new(egui::include_image!("../sprites/scarf.png")).texture_options(egui::TextureOptions::NEAREST));
            arr.push(egui::Image::new(egui::include_image!("../sprites/earwarmer.png")).texture_options(egui::TextureOptions::NEAREST));
            arr.push(egui::Image::new(egui::include_image!("../sprites/gloves.png")).texture_options(egui::TextureOptions::NEAREST));
            arr.push(egui::Image::new(egui::include_image!("../sprites/winterboots.png")).texture_options(egui::TextureOptions::NEAREST));
        },
        5.0..10.0 => println!("Between 5° and 10°"),
        10.0..15.0 => println!("Between 10° and 15°"),
        15.0..20.0 => println!("Between 15° and 20°"),
        20.0..25.0 => println!("Between 20° and 25°"),
        25.0..30.0 => println!("Between 25° and 30°"),
        30.0..35.0 => println!("Between 30° and 35°"),
        35.0..40.0 => println!("Between 35° and 40°"),
        _ => println!("Hello")
    }

    if clouds < 20.0 {
        arr.push(egui::Image::new(egui::include_image!("../sprites/sunglasses.png")).texture_options(egui::TextureOptions::NEAREST));
    }

    return arr;
}
