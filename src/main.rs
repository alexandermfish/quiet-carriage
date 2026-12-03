use quiet_carriage::app::RunOptions;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    if let Some(options) = RunOptions::parse_env()? {
        if options.weather_probe {
            let text = tokio::runtime::Runtime::new()?
                .block_on(quiet_carriage::app::weather_probe(options.anchor))
                .map_err(std::io::Error::other)?;
            println!("{text}");
        } else {
            quiet_carriage::app::run(options)?;
        }
    }
    Ok(())
}
