//! Bounded, optional live requests. The renderer never waits on network I/O.
use super::{Anchor, Snapshot, Weather};
use std::time::Duration;
pub async fn fetch(anchor: Anchor) -> Result<Snapshot, String> {
    let (latitude, longitude) = anchor.coordinates().ok_or("No Earth anchor selected")?;
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(8))
        .connect_timeout(Duration::from_secs(4))
        .user_agent("quiet-carriage/0.1 prototype")
        .build()
        .map_err(|e| e.to_string())?;
    let response = client
        .get("https://api.open-meteo.com/v1/forecast")
        .query(&[
            ("latitude", latitude.to_string()),
            ("longitude", longitude.to_string()),
            (
                "current",
                "cloud_cover,precipitation,wind_speed_10m,weather_code".into(),
            ),
            ("wind_speed_unit", "ms".into()),
            ("timezone", "UTC".into()),
            ("forecast_days", "1".into()),
        ])
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?;
    let mut response = response;
    let mut data = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|e| e.to_string())? {
        if data.len() + chunk.len() > 65536 {
            return Err("Weather response exceeds 64 KiB".into());
        }
        data.extend_from_slice(&chunk);
    }
    parse(&data)
}
fn parse(bytes: &[u8]) -> Result<Snapshot, String> {
    let json: serde_json::Value = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    let current = &json["current"];
    let number = |key: &str| {
        current[key]
            .as_f64()
            .filter(|v| v.is_finite())
            .ok_or_else(|| format!("Missing weather field {key}"))
    };
    Ok(Snapshot {
        weather: Weather {
            cloud: (number("cloud_cover")? / 100.).clamp(0., 1.) as f32,
            rain: (number("precipitation")? / 3.).clamp(0., 1.) as f32,
            wind: number("wind_speed_10m")?.clamp(0., 40.) as f32,
        },
        observed: current["time"]
            .as_str()
            .ok_or("Missing weather time")?
            .into(),
        code: current["weather_code"]
            .as_u64()
            .ok_or("Missing weather code")? as u32,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_snapshot_and_rejects_missing_conditions() {
        let s=parse(br#"{"current":{"cloud_cover":80,"precipitation":1.5,"wind_speed_10m":6,"weather_code":61,"time":"2026-12-03T12:00"}}"#).unwrap();
        assert_eq!(s.weather.cloud, 0.8);
        assert_eq!(s.weather.rain, 0.5);
        assert!(parse(br#"{"current":{}}"#).is_err());
    }
}
