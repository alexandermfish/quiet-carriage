use super::*;
impl Carriage {
    pub(super) fn update_debug(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::SetDebugTab(tab) => {
                if self.dev {
                    self.debug_tab = tab.min(2);
                }
                Task::none()
            }
            Message::ToggleSunRays => {
                if self.dev {
                    self.sun_rays = !self.sun_rays;
                }
                Task::none()
            }
            Message::CycleShading => {
                if self.dev {
                    self.shading_mode = (self.shading_mode + 1) % 4;
                }
                Task::none()
            }
            Message::ToggleDevPanel => {
                if self.dev {
                    self.dev_panel = !self.dev_panel;
                }
                Task::none()
            }
            Message::SetDayHour(hour) => {
                if self.dev {
                    self.daylight.scrub(hour, Instant::now());
                }
                Task::none()
            }
            Message::SetDayRate(rate) => {
                if self.dev {
                    self.daylight.set_rate(rate, Instant::now());
                }
                Task::none()
            }
            _ => Task::none(),
        }
    }
}
