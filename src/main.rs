use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Layout, Margin, Rect},
    macros::{horizontal, vertical},
    text::{Line, Span},
    widgets::{Block, Paragraph},
};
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

/// Main render function that renders all widgets
// TODO: reactability(?) for smaller terminals
fn render(frame: &mut Frame) {
    let vertical: Layout = vertical![==10, *=1, ==10];
    let horizontal: Layout = horizontal![==40, *=1, ==40];
    let [left, center, right] = frame.area().layout(&horizontal);
    let [top, main_content, bottom] = center.layout(&vertical);

    // Main block creation
    let title: Line = Line::from_iter([Span::from(" AOC26 - Day 1 ")]).centered();
    let content_block: Block = Block::bordered().title(title);

    // content_area contains everything, put everything in it
    let content_area: Rect = content_block.inner(main_content);

    // Actual main content
    let padded_content: Rect = content_area.inner(Margin::new(15, 5));
    let test_para: Paragraph = Paragraph::new(read_file(String::from("inputs/1-test.txt")));

    frame.render_widget(content_block, main_content);
    frame.render_widget(test_para, padded_content);
}

/// Reads the file from the specified path, parses it, and returns it
fn read_file(path: String) -> String {
    let read_result: io::Result<String> = fs::read_to_string(path);

    match read_result {
        Ok(file_string) => file_string,
        Err(e) => panic!("{}", e),
    }
}
