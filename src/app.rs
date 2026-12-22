use crate::{
    Renderer,
    days::{Day, DayOne},
};
use ratatui::DefaultTerminal;
use std::io;

pub struct App {}

impl App {
    pub fn new() -> App {
        App {}
    }

    pub fn run(terminal: &mut DefaultTerminal) -> io::Result<()> {
        let renderer: Renderer = App::mock_data();

        loop {
            terminal.draw(|frame| renderer.render(frame))?;
            if crossterm::event::read()?.is_key_press() {
                break Ok(());
            }
        }
    }

    fn mock_data() -> Renderer {
        let top10: [(u32, u32); 10] = [
            (57, 6),
            (43, 5),
            (76, 4),
            (78, 3),
            (45, 2),
            (55, 1),
            (0, 0),
            (0, 0),
            (0, 0),
            (0, 0),
        ];
        let top3_mult: u32 = top10[0].0 * top10[1].0 * top10[2].0;

        Renderer::new(Day::One(DayOne::new(top10, top3_mult)))
    }
}
