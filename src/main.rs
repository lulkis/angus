use reqwest;
use serde::Deserialize;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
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
    let resp = reqwest::get(url).await?.json::<Forecast>().await?;

    println!("Zeit: {:?}", resp.current.time);
    println!("Stundenweise Temperaturen: {:?}", resp.current.temperature_2m);
    Ok(())
}
