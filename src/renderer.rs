use crate::{
    days::Day::{self, One},
    errors::IncorrectEnumError,
};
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
            // defined in renderer/dayone
            One(data) => self.render_day_one(frame, &data),
            _ => (),
        };
    }

    pub(super) fn set_day(&mut self, new_day: Day) -> Result<(), IncorrectEnumError> {
        match &self.day {
            One(_) => {
                self.day = new_day;
                Ok(())
            }
            _ => Err(IncorrectEnumError),
        }
    }
}
