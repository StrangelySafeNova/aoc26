use ratatui::{DefaultTerminal, Frame, layout::{Constraint, Layout, Margin}, text::{Line, Span}, widgets::{Block, Paragraph}};
use std::{fs, io};

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    ratatui::run(app)?;
    Ok(())
}

fn app(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    loop {
        terminal.draw(render)?;
        if crossterm::event::read()?.is_key_press() {
            break Ok(());
        }
    }
}

fn render(frame: &mut Frame) {
    let content_area = frame.area().inner(Margin::new(20, 8));

    let test_para: Paragraph = Paragraph::new(
        read_file(String::from("inputs/1-test.txt"))
    );

    let title: Line = Line::from_iter([
            Span::from(" AOC26 - Day 1 ")
    ]).centered();

    let content_block: Block = Block::bordered().title(title);

    frame.render_widget(content_block, content_area);
}

fn read_file(path: String) -> String {
    let read_result = fs::read_to_string(path);

    match read_result {
        Ok(file_string) => {
            file_string
        },
        Err(e) => panic!("{}", e),
    }
}
