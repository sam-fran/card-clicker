//! Card clicker
//! A game by Sammy Pallas
//! 
//! © 2026 Sammy Pallas
//! 
//! It's a somewhat simple game, you just click to unlock ways to get more and more cards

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
