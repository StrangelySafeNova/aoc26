use ratatui::DefaultTerminal;
use std::io;

use crate::days::{
    Day::{self, One},
    DayOne,
};

mod dayone;

pub struct App {
    pub day: Day,
}

impl App {
    pub fn new(day: Day) -> App {
        App { day: day }
    }

    pub fn run(&self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        match self.day {
            One(_) => App::run_dayone(terminal),
            _ => Ok(()),
        }
    }

    pub fn default_dayone() -> App {
        App {
            day: Day::One(DayOne::default()),
        }
    }
}
