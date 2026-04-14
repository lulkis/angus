pub fn get_angus(temp: f32, clouds: f32, rain: f32) -> Vec<egui::Image<'static>> {
    let mut arr = Vec::new();

    // Adding Cloth based on Temperature (-10°C up to 40°C)
    match temp {
        -20.0..-10.0 => {
            arr.push(egui::Image::new(egui::include_image!("../sprites/ice.png")).texture_options(egui::TextureOptions::NEAREST));
        },
        -10.0..0.0 => {
            arr.push(egui::Image::new(egui::include_image!("../sprites/earwarmer.png")).texture_options(egui::TextureOptions::NEAREST));
            arr.push(egui::Image::new(egui::include_image!("../sprites/winterboots.png")).texture_options(egui::TextureOptions::NEAREST));
            arr.push(egui::Image::new(egui::include_image!("../sprites/winter_jacket.png")).texture_options(egui::TextureOptions::NEAREST));
            arr.push(egui::Image::new(egui::include_image!("../sprites/gloves.png")).texture_options(egui::TextureOptions::NEAREST));
            arr.push(egui::Image::new(egui::include_image!("../sprites/scarf.png")).texture_options(egui::TextureOptions::NEAREST));
        },
        0.0..5.0 => {
            arr.push(egui::Image::new(egui::include_image!("../sprites/scarf.png")).texture_options(egui::TextureOptions::NEAREST));
            arr.push(egui::Image::new(egui::include_image!("../sprites/earwarmer.png")).texture_options(egui::TextureOptions::NEAREST));
            arr.push(egui::Image::new(egui::include_image!("../sprites/gloves.png")).texture_options(egui::TextureOptions::NEAREST));
            arr.push(egui::Image::new(egui::include_image!("../sprites/winterboots.png")).texture_options(egui::TextureOptions::NEAREST));
        },
        5.0..10.0 => println!("Between 5° and 10°"),
        10.0..15.0 => {
            arr.push(egui::Image::new(egui::include_image!("../sprites/jeans.png")).texture_options(egui::TextureOptions::NEAREST));
            arr.push(egui::Image::new(egui::include_image!("../sprites/sneaker.png")).texture_options(egui::TextureOptions::NEAREST));
            arr.push(egui::Image::new(egui::include_image!("../sprites/tshirt.png")).texture_options(egui::TextureOptions::NEAREST));
            arr.push(egui::Image::new(egui::include_image!("../sprites/light_jacket.png")).texture_options(egui::TextureOptions::NEAREST));
        },
        15.0..20.0 => {
            arr.push(egui::Image::new(egui::include_image!("../sprites/jeans.png")).texture_options(egui::TextureOptions::NEAREST));
            arr.push(egui::Image::new(egui::include_image!("../sprites/sneaker.png")).texture_options(egui::TextureOptions::NEAREST));
            arr.push(egui::Image::new(egui::include_image!("../sprites/tshirt.png")).texture_options(egui::TextureOptions::NEAREST));
        },
        20.0..25.0 => {
            arr.push(egui::Image::new(egui::include_image!("../sprites/shorts.png")).texture_options(egui::TextureOptions::NEAREST));
            arr.push(egui::Image::new(egui::include_image!("../sprites/sneaker.png")).texture_options(egui::TextureOptions::NEAREST));
            arr.push(egui::Image::new(egui::include_image!("../sprites/tshirt.png")).texture_options(egui::TextureOptions::NEAREST));
        },
        25.0..30.0 => {
            arr.push(egui::Image::new(egui::include_image!("../sprites/shorts.png")).texture_options(egui::TextureOptions::NEAREST));
            arr.push(egui::Image::new(egui::include_image!("../sprites/sandals.png")).texture_options(egui::TextureOptions::NEAREST));
            arr.push(egui::Image::new(egui::include_image!("../sprites/tshirt.png")).texture_options(egui::TextureOptions::NEAREST));
        },
        30.0..35.0 => {
            arr.push(egui::Image::new(egui::include_image!("../sprites/swimming_trunks.png")).texture_options(egui::TextureOptions::NEAREST));
        },
        35.0..40.0 => {
            arr.push(egui::Image::new(egui::include_image!("../sprites/flames.png")).texture_options(egui::TextureOptions::NEAREST));
        },
        _ => println!("Hello")
    }

    if clouds < 20.0 {
        arr.push(egui::Image::new(egui::include_image!("../sprites/sunglasses.png")).texture_options(egui::TextureOptions::NEAREST));
    }

    if rain > 0.0 {
        arr.push(egui::Image::new(egui::include_image!("../sprites/umbrella.png")).texture_options(egui::TextureOptions::NEAREST));
    }

    return arr;
}
