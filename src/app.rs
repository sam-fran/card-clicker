use color_eyre::Result;
use crossterm::event::{self, Event, KeyCode};

use crate::{state::State, ui};

pub fn run(terminal: &mut ratatui::DefaultTerminal) -> Result<()> {
	let state = State::default();

	loop {
		terminal.draw(|frame| ui::render(frame, &state))?;

		match event::read()? {
			Event::Key(key) if matches!(key.code, KeyCode::Char('q') | KeyCode::Esc) => {
				break;
			}
			_ => {}
		}
	}

	Ok(())
}
