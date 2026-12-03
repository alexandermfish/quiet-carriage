//! Approximate visual ephemerides. NOAA solar equations; simplified lunar terms.
//! Not navigation/observatory ephemerides: lunar perturbations/parallax are omitted.
use chrono::{Datelike, NaiveDate};
use std::f64::consts::TAU;
#[derive(Clone, Copy, Debug)]
pub struct Sky {
    pub sun: [f32; 4],
    pub moon: [f32; 4],
    pub phase: f32,
    pub daylight_hours: f64,
}
fn rad(degrees: f64) -> f64 {
    degrees.to_radians()
}
fn direction(latitude: f64, declination: f64, hour_angle: f64) -> [f32; 4] {
    let elevation =
        latitude.sin() * declination.sin() + latitude.cos() * declination.cos() * hour_angle.cos();
    [
        (hour_angle.sin() * declination.cos()) as f32,
        -elevation as f32,
        0.48,
        elevation as f32,
    ]
}
pub fn utc_offset(date: NaiveDate, rome: bool) -> f64 {
    let last_sunday = |month| {
        let end = NaiveDate::from_ymd_opt(date.year(), month, 31).unwrap();
        end - chrono::Duration::days(i64::from(end.weekday().num_days_from_sunday()))
    };
    let summer = date >= last_sunday(3) && date < last_sunday(10);
    f64::from(u8::from(rome) + u8::from(summer))
}
pub fn sky(latitude: f64, longitude: f64, date: NaiveDate, hour: f64, rome: bool) -> Sky {
    let latitude = rad(latitude);
    let offset = utc_offset(date, rome);
    let leap = NaiveDate::from_ymd_opt(date.year(), 2, 29).is_some();
    let gamma =
        TAU / (if leap { 366. } else { 365. }) * (date.ordinal0() as f64 + (hour - 12.) / 24.);
    let eqtime = 229.18
        * (0.000075 + 0.001868 * gamma.cos()
            - 0.032077 * gamma.sin()
            - 0.014615 * (2. * gamma).cos()
            - 0.040849 * (2. * gamma).sin());
    let decl = 0.006918 - 0.399912 * gamma.cos() + 0.070257 * gamma.sin()
        - 0.006758 * (2. * gamma).cos()
        + 0.000907 * (2. * gamma).sin()
        - 0.002697 * (3. * gamma).cos()
        + 0.00148 * (3. * gamma).sin();
    let solar_hour = hour - offset + longitude / 15. + eqtime / 60.;
    let sun = direction(latitude, decl, (solar_hour - 12.) * TAU / 24.);
    let cos_hour = (rad(90.833).cos() / (latitude.cos() * decl.cos())
        - latitude.tan() * decl.tan())
    .clamp(-1., 1.);
    let daylight_hours = cos_hour.acos() * 24. / std::f64::consts::PI;
    let unix_days = (date - NaiveDate::from_ymd_opt(1970, 1, 1).unwrap()).num_days() as f64;
    let jd = 2440587.5 + unix_days + (hour - offset) / 24.;
    let d = jd - 2451545.;
    let moon_mean = rad(218.316 + 13.176396 * d);
    let anomaly = rad(134.963 + 13.064993 * d);
    let argument = rad(93.272 + 13.229350 * d);
    let lambda = moon_mean + rad(6.289) * anomaly.sin();
    let beta = rad(5.128) * argument.sin();
    let obliquity = rad(23.439 - 0.0000004 * d);
    let right_ascension =
        (lambda.sin() * obliquity.cos() - beta.tan() * obliquity.sin()).atan2(lambda.cos());
    let moon_decl =
        (beta.sin() * obliquity.cos() + beta.cos() * obliquity.sin() * lambda.sin()).asin();
    let sidereal = rad(280.46061837 + 360.98564736629 * d + longitude);
    let moon = direction(latitude, moon_decl, sidereal - right_ascension);
    let g = rad(357.528 + 0.9856003 * d);
    let sun_lambda = rad(280.460 + 0.9856474 * d + 1.915 * g.sin() + 0.020 * (2. * g).sin());
    Sky {
        sun,
        moon,
        phase: ((1. - (lambda - sun_lambda).cos()) * 0.5) as f32,
        daylight_hours,
    }
}
pub fn preview(hour: f64) -> Sky {
    let a = (hour - 12.) * TAU / 24.;
    let e = a.cos();
    Sky {
        sun: [a.sin() as f32, -e as f32, 0.48, e as f32],
        moon: [-a.sin() as f32, e as f32, 0.48, -e as f32],
        phase: 0.65,
        daylight_hours: 12.,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn capitals_have_different_seasons_and_day_lengths() {
        let winter = NaiveDate::from_ymd_opt(2026, 12, 3).unwrap();
        let summer = NaiveDate::from_ymd_opt(2026, 6, 21).unwrap();
        let london = sky(51.5074, -0.1278, winter, 12., false);
        let rome = sky(41.9028, 12.4964, winter, 12., true);
        assert!((7.5..8.5).contains(&london.daylight_hours));
        assert!(rome.daylight_hours > london.daylight_hours);
        assert!(sky(51.5074, -0.1278, summer, 12., false).daylight_hours > 16.);
        assert!(london.sun[3] > 0.);
        assert!(sky(51.5074, -0.1278, winter, 0., false).sun[3] < 0.);
        assert!((0.0..=1.0).contains(&london.phase));
    }
    #[test]
    fn european_offsets_use_calendar_not_host_timezone() {
        let date = NaiveDate::from_ymd_opt(2026, 12, 3).unwrap();
        assert_eq!(utc_offset(date, false), 0.);
        assert_eq!(utc_offset(date, true), 1.);
        assert_eq!(
            NaiveDate::from_ymd_opt(2026, 3, 29).unwrap().weekday(),
            chrono::Weekday::Sun
        );
    }
}
