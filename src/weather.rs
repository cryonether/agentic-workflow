
use rig::rig_reqwest::reqwest::{Client, Url};
use serde_json::Value;
use std::io;

fn tool_error(msg: impl ToString) -> io::Error {
    io::Error::other(msg.to_string())
}

#[rig::rig_tool(params(
    city = "The city whose current weather should be retrieved"
))]
pub async fn get_weather(city: String) -> Result<String, io::Error> {
    let http = Client::new();

    // 1. Geocoding
    let mut geo_url = Url::parse(
        "https://geocoding-api.open-meteo.com/v1/search"
    ).map_err(tool_error)?;

    geo_url.query_pairs_mut()
        .append_pair("name", &city)
        .append_pair("count", "1")
        .append_pair("language", "en")
        .append_pair("format", "json");

    let geo: Value = http
        .get(geo_url)
        .send()
        .await
        .map_err(tool_error)?
        .error_for_status()
        .map_err(tool_error)?
        .json()
        .await
        .map_err(tool_error)?;

    let location = geo["results"]
        .as_array()
        .and_then(|r| r.first())
        .ok_or_else(|| tool_error("City not found"))?;

    let latitude = location["latitude"]
        .as_f64()
        .ok_or_else(|| tool_error("Missing latitude"))?;

    let longitude = location["longitude"]
        .as_f64()
        .ok_or_else(|| tool_error("Missing longitude"))?;

    let name = location["name"].as_str().unwrap_or(&city);
    let country = location["country"].as_str().unwrap_or("");

    // 2. Current weather
    let mut weather_url = Url::parse(
        "https://api.open-meteo.com/v1/forecast"
    ).map_err(tool_error)?;

    weather_url.query_pairs_mut()
        .append_pair("latitude", &latitude.to_string())
        .append_pair("longitude", &longitude.to_string())
        .append_pair(
            "current",
            "temperature_2m,relative_humidity_2m,apparent_temperature,precipitation,weather_code,wind_speed_10m"
        )
        .append_pair("timezone", "auto");

    let weather: Value = http
        .get(weather_url)
        .send()
        .await
        .map_err(tool_error)?
        .error_for_status()
        .map_err(tool_error)?
        .json()
        .await
        .map_err(tool_error)?;

    let current = &weather["current"];

    if current.is_null() {
        return Err(tool_error("Weather data unavailable"));
    }

    // 3. Return live data to Qwen
    Ok(format!(
        "Current weather for {}, {}:\n\
         Time: {}\n\
         Temperature: {} °C\n\
         Feels like: {} °C\n\
         Humidity: {}%\n\
         Wind speed: {} km/h\n\
         Precipitation: {} mm\n\
         Weather code: {}\n\
         Source: Open-Meteo",
        name,
        country,
        current["time"],
        current["temperature_2m"],
        current["apparent_temperature"],
        current["relative_humidity_2m"],
        current["wind_speed_10m"],
        current["precipitation"],
        current["weather_code"],
    ))
}
