use egui::debug_text::print;
use reqwest;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Forecast {
    weather: weather,
}

#[derive(Debug, Deserialize)]
struct weather {
    timestamp: String,
    source_id: i32,
    cloud_cover: f32,
    condition: String,
    dew_point: f32,
    icon: String,
    pressure_msl: f32,
    relative_humidity: i32,
    temperature: f32,
    visibility: i32,
}

#[derive(Debug, Deserialize)]
pub struct AngusWeatherData {
    pub temperature: f32,
    pub cloud_cover: f32,
    pub condition: String,
}

pub fn get_weather() -> AngusWeatherData {
    print!("Start fetching Weather\n");

    let url = "https://api.brightsky.dev/current_weather?lat=51.2563&lon=7.1482&units=dwd";
    let resp = reqwest::blocking::get(url)
        .unwrap()
        .json::<Forecast>()
        .unwrap();

    println!("{}", resp.weather.temperature);

    print!("Finish fetching Weather\n");

    let angus_weather = AngusWeatherData {
        temperature: resp.weather.temperature,
        cloud_cover: resp.weather.cloud_cover,
        condition: resp.weather.condition,
    };

    return angus_weather;
}
