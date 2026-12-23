use color_eyre::Result;
use crossterm::event::{self, Event, KeyCode, MouseButton, MouseEventKind};
use ratatui::layout::Position;

use crate::{state::State, ui};

pub fn run(terminal: &mut ratatui::DefaultTerminal) -> Result<()> {
	let mut state = State::default();

	loop {
		terminal.draw(|frame| ui::render(frame, &mut state))?;

		match event::read()? {
			Event::Key(key_event) => match key_event.code {
				KeyCode::Char('q') => break,
				KeyCode::Char('r') => {
					state.cards = 0;
					state.stats.clicks_this_reset = 0;
					state.stats.resets += 1;
					state.reset_points += state.points_if_reset();
				}
				_ => {}
			},
			Event::Mouse(mouse_event) => {
				if let Some(card_rect) = state.card_rect && mouse_event.kind == MouseEventKind::Down(MouseButton::Left) {
					if card_rect.contains(Position {
						x: mouse_event.column,
						y: mouse_event.row,
					}) {
						state.cards += 1;
						state.stats.total_clicks += 1;
						state.stats.clicks_this_reset += 1;
					}
				}
			}
			_ => {}
		}
	}

	Ok(())
}
