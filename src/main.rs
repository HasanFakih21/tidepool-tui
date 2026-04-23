mod app;
mod config;
mod simulation;
mod storage;
mod ui;

use anyhow::Result;
use app::App;
use config::{CliCommand, Config};

fn main() -> Result<()> {
    match config::parse_env()? {
        CliCommand::Help => {
            println!("{}", config::usage());
            Ok(())
        }
        CliCommand::Run(config) if config.smoke_test => run_smoke(config),
        CliCommand::Run(config) => run_interactive(config),
    }
}

fn run_interactive(config: Config) -> Result<()> {
    let mut terminal = ratatui::init();
    let mut app = App::new(config)?;
    let result = app.run(&mut terminal);
    ratatui::restore();
    result
}

fn run_smoke(mut config: Config) -> Result<()> {
    config.no_save = true;
    let mut app = App::new(config)?;
    let backend = ratatui::backend::TestBackend::new(100, 32);
    let mut terminal = ratatui::Terminal::new(backend)?;

    terminal.draw(|frame| ui::draw(frame, &app))?;
    app.tick();
    println!(
        "smoke ok: {} fish, {} plants, tick {}",
        app.aquarium.fish.len(),
        app.aquarium.plants.len(),
        app.aquarium.tick
    );
    Ok(())
}
