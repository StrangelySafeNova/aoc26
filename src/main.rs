use app::App;
use log::LevelFilter;
use renderer::Renderer;

pub mod app;
pub mod days;
pub mod errors;
pub mod renderer;

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    simple_logging::log_to_file("logs.txt", LevelFilter::Trace)?;

    ratatui::run(App::run)?;
    Ok(())
}
