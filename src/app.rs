use color_eyre::Result;
use crossterm::event::{self, Event, KeyCode, MouseButton, MouseEventKind};
use ratatui::layout::Position;

use crate::{
	state::{Screen, State},
	ui,
};

const MINIMUM_WIDTH: u16 = 115;
const MINIMUM_HEIGHT: u16 = 20;

pub fn run(terminal: &mut ratatui::DefaultTerminal) -> Result<()> {
	let mut state = State::default();

	if terminal.size()?.width < MINIMUM_WIDTH || terminal.size()?.height < MINIMUM_HEIGHT {
		state.screen = Screen::TooSmall;
	} else {
		state.screen = Screen::Main;
	}

	loop {
		terminal.draw(|frame| ui::render(frame, &mut state))?;

		match event::read()? {
			Event::Key(key_event) if key_event.code == KeyCode::Char('q') => break,

			Event::Resize(w, h) => {
				if w < MINIMUM_WIDTH || h < MINIMUM_HEIGHT {
					state.screen = Screen::TooSmall;
				} else {
					state.screen = Screen::Main;
				}
			}

			Event::Key(key_event) if state.screen == Screen::Main => {
				if key_event.code == KeyCode::Char('r') {
					state.cards = 0;
					state.clicks_this_reset = 0;
					state.resets += 1;
					state.reset_points += state.points_if_reset();
				}
			}
			Event::Mouse(mouse_event) if state.screen == Screen::Main => {
				if let Some(card_rect) = state.card_rect
					&& mouse_event.kind == MouseEventKind::Down(MouseButton::Left)
				{
					if card_rect.contains(Position {
						x: mouse_event.column,
						y: mouse_event.row,
					}) {
						state.cards += 1;
						state.total_clicks += 1;
						state.clicks_this_reset += 1;
					}
				}
			}
			_ => {}
		}
	}

	Ok(())
}
