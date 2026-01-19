mod app;
mod download;
mod event;
pub mod input;
mod loading;
pub mod ui;

pub use app::{App, Mode};
pub use download::DownloadSourceState;
pub use event::EventHandler;
pub use input::InputStyle;

use anyhow::Result;
use crossterm::{
    event::{DisableMouseCapture, EnableMouseCapture},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io::{self, Stdout};

pub type Tui = Terminal<CrosstermBackend<Stdout>>;

pub fn init() -> Result<Tui> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let terminal = Terminal::new(backend)?;
    Ok(terminal)
}

pub fn restore() -> Result<()> {
    disable_raw_mode()?;
    execute!(io::stdout(), LeaveAlternateScreen, DisableMouseCapture)?;
    Ok(())
}

pub fn run(lib_dir: &std::path::Path) -> Result<()> {
    let mut terminal = init()?;
    let mut app = App::new(lib_dir)?;
    let events = EventHandler::new(250);

    while app.running {
        terminal.draw(|frame| ui::render(&mut app, frame))?;
        app.handle_events(&events)?;
    }

    restore()?;
    Ok(())
}
