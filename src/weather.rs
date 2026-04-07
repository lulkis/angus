use reqwest;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Forecast {
    pub current: Current,
}

#[derive(Debug, Deserialize)]
pub struct Current {
    pub time: String,
    pub temperature_2m: f32,
    pub cloud_cover: f32,
    pub rain: f32,
    pub snowfall: f32,
    pub wind_speed_10m: f32,
    pub weather_code: u32,
}

pub fn get_weather() -> Forecast {
    print!("Start fetching Weather\n");

    let url = "https://api.open-meteo.com/v1/forecast?latitude=51.2563&longitude=7.1482&current=temperature_2m,cloud_cover,rain,snowfall,wind_speed_10m,weather_code&timezone=Europe%2FBerlin";
    let resp = reqwest::blocking::get(url)
        .unwrap()
        .json::<Forecast>()
        .unwrap();

    print!("Finish fetching Weather\n");
    return resp;
}
