use app::App;
use log::LevelFilter;

pub mod app;
pub mod days;
pub mod errors;
pub mod renderer;

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    simple_logging::log_to_file("logs.txt", LevelFilter::Trace)?;

    let app: App = App::default_dayone();
    ratatui::run(|terminal| app.run(terminal))?;

    Ok(())
}
