use super::*;
impl Carriage {
    pub(super) fn update_capture(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Capture => window::oldest()
                .and_then(window::screenshot)
                .map(Message::Captured),
            Message::Captured(screenshot) => {
                let Some(path) = self.capture.take() else {
                    return Task::none();
                };
                Task::perform(
                    async move {
                        tokio::task::spawn_blocking(move || write_capture(path, screenshot))
                            .await
                            .map_err(|e| e.to_string())
                            .and_then(|result| result)
                    },
                    Message::CaptureWritten,
                )
            }
            Message::CaptureWritten(result) => {
                if let Err(error) = result {
                    eprintln!("Could not capture window: {error}");
                }
                iced::exit()
            }
            _ => Task::none(),
        }
    }
}
fn write_capture(path: PathBuf, screenshot: window::Screenshot) -> Result<(), String> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let mut encoder = png::Encoder::new(
        std::io::BufWriter::new(file),
        screenshot.size.width,
        screenshot.size.height,
    );
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .map_err(|e| e.to_string())?
        .write_image_data(&screenshot.rgba)
        .map_err(|e| e.to_string())
}
