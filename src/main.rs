use app::App;
use renderer::Renderer;
use std::{fs, io};

pub mod app;
pub mod days;
pub mod renderer;

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    ratatui::run(App::run)?;
    Ok(())
}

/// Reads the file from the specified path, parses it, and returns it
fn read_file(path: String) -> String {
    let read_result: io::Result<String> = fs::read_to_string(path);

    match read_result {
        Ok(file_string) => file_string,
        Err(e) => panic!("{}", e),
    }
}
