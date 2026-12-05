use super::*;
impl Carriage {
    pub(super) fn update_capture(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Capture => window::oldest()
                .and_then(window::screenshot)
                .map(Message::Captured),
            Message::Captured(screenshot) => {
                let Some(base) = self.capture.as_ref() else {
                    return Task::none();
                };
                let path = frame_path(base, self.capture_frames, self.capture_index);
                let metadata = serde_json::json!({
                    "frame": self.capture_index,
                    "elapsed_seconds": self.capture_started.elapsed().as_secs_f64(),
                    "travel": self.travel, "speed": self.speed,
                    "requested_logical_size": self.capture_requested_size,
                    "actual_pixel_size": [screenshot.size.width, screenshot.size.height],
                    "study": self.art.study.is_some(),
                    "note": "Native screenshot; state sampled on screenshot receipt. Interval includes write/render latency."
                });
                self.capture_index += 1;
                Task::perform(
                    async move {
                        tokio::task::spawn_blocking(move || {
                            write_capture(path.clone(), screenshot)?;
                            use std::io::Write;
                            let mut file = std::fs::OpenOptions::new()
                                .write(true)
                                .create_new(true)
                                .open(path.with_extension("json"))
                                .map_err(|e| e.to_string())?;
                            file.write_all(
                                serde_json::to_string_pretty(&metadata).unwrap().as_bytes(),
                            )
                            .map_err(|e| e.to_string())
                        })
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
                    return iced::exit();
                }
                if self.capture_index >= self.capture_frames
                    || self
                        .capture_stop_distance
                        .is_some_and(|end| self.travel >= end)
                {
                    iced::exit()
                } else {
                    let delay = self.capture_interval_ms;
                    Task::perform(
                        async move {
                            tokio::time::sleep(Duration::from_millis(delay)).await;
                        },
                        |()| Message::Capture,
                    )
                }
            }
            _ => Task::none(),
        }
    }
}
fn frame_path(base: &std::path::Path, count: u16, index: u16) -> PathBuf {
    if count == 1 {
        return base.to_path_buf();
    }
    let stem = base.file_stem().unwrap_or_default().to_string_lossy();
    base.with_file_name(format!("{stem}-{index:04}.png"))
}

fn write_capture(path: PathBuf, screenshot: window::Screenshot) -> Result<(), String> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| e.to_string())?;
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sequence_paths_are_distinct_and_single_capture_keeps_its_path() {
        let base = std::path::Path::new("test-results/motion/frame.png");
        assert_eq!(frame_path(base, 1, 0), base);
        assert_eq!(
            frame_path(base, 3, 0),
            std::path::Path::new("test-results/motion/frame-0000.png")
        );
        assert_ne!(frame_path(base, 3, 0), frame_path(base, 3, 1));
    }
}
