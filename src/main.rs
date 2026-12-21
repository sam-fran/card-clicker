mod app;
mod state;
mod ui;

use color_eyre::Result;

fn main() -> Result<()> {
	color_eyre::install()?;

	let mut terminal = ratatui::init();
	let result = app::run(&mut terminal);
	ratatui::restore();
	result
}
