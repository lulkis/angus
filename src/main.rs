use angus::weather;
use angus::ui;
use angus::weather::AngusWeatherData;

fn main() {
    let weather: AngusWeatherData = weather::get_weather();
    let _ = ui::create_ui(weather);
}
