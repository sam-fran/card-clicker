mod app;
mod state;
mod ui;

use color_eyre::Result;
use crossterm::{
	event::{DisableMouseCapture, EnableMouseCapture},
	execute,
};
use std::io;

fn main() -> Result<()> {
	color_eyre::install()?;

	let mut terminal = ratatui::init();
	execute!(io::stdout(), EnableMouseCapture)?;
	let result = app::run(&mut terminal);
	execute!(io::stdout(), DisableMouseCapture)?;
	ratatui::restore();
	result
}
