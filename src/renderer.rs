use crate::days::Day::{self, One};
use ratatui::Frame;

mod dayone;

pub struct Renderer {
    day: Day,
}

impl Renderer {
    pub fn new(day: Day) -> Renderer {
        Renderer { day: day }
    }

    /// main render function that renders the app, depending on the day selected
    pub fn render(&self, frame: &mut Frame) {
        match &self.day {
            One(data) => self.render_day_one(frame, &data),
            _ => (),
        };
    }
}
