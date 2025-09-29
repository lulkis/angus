mod weather;
mod ui;

fn main() {
    let weather: weather::Forecast = weather::get_weather();
    let _ = ui::create_ui(weather);
}