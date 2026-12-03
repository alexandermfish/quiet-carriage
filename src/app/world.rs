use super::*;
impl Carriage {
    fn refresh_weather(&mut self) -> Task<Message> {
        if let Some((anchor, revision)) = self.environment.begin_refresh() {
            Task::perform(crate::environment::provider::fetch(anchor), move |result| {
                Message::WeatherFetched(anchor, revision, result)
            })
        } else {
            Task::none()
        }
    }
    pub(super) fn update_world(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::CycleAnchor if self.dev => {
                self.environment.select(self.environment.anchor.next());
                self.daylight.days = 0;
                let now = Instant::now();
                self.daylight.scrub(self.environment.local_hour(), now);
                self.daylight.set_rate(1., now);
                self.refresh_weather()
            }
            Message::CycleWeather if self.dev => {
                self.environment.cycle_preset();
                Task::none()
            }
            Message::RefreshWeather if self.dev => self.refresh_weather(),
            Message::WeatherPulse if self.environment.live && self.environment.due() => {
                self.refresh_weather()
            }
            Message::WeatherFetched(anchor, revision, result) => {
                self.environment.apply(anchor, revision, result);
                Task::none()
            }
            _ => Task::none(),
        }
    }
}

pub async fn weather_probe(anchor: Anchor) -> Result<String, String> {
    let snapshot = crate::environment::provider::fetch(anchor).await?;
    Ok(format!(
        "{} | {} UTC | cloud {} | rain {} | wind {}m/s | WMO {}",
        anchor.label(),
        snapshot.observed,
        snapshot.weather.cloud,
        snapshot.weather.rain,
        snapshot.weather.wind,
        snapshot.code
    ))
}
