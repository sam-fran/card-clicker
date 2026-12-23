use ratatui::{
	Frame,
	layout::{
		Alignment,
		Constraint::{self, Length},
		Direction, Layout,
	},
	prelude::*,
	widgets::{Block, Paragraph},
};

use crate::state::{self as statemod, Screen};

pub fn render(frame: &mut Frame, state: &mut statemod::State) {
	match state.screen {
		Screen::Main => {
			// Black background
			frame.render_widget(Block::default().bg(Color::Black), frame.area());

			let chunks = Layout::default()
				.direction(Direction::Horizontal)
				.constraints([
					Length(1),
					Constraint::Percentage(30),
					Length(1),
					Constraint::Percentage(30),
					Length(1),
					Constraint::Percentage(40),
					Length(1),
				])
				.split(frame.area());

			let card_chunk = chunks[1];
			let stats_chunk = chunks[3];
			let shop_chunk = chunks[5];

			state.card_rect = Some(card_chunk);

			// CARD
			let card = Paragraph::new("ADD CARD\nART HERE")
				.alignment(Alignment::Center)
				.block(
					Block::bordered()
						.padding(ratatui::widgets::Padding::proportional(1))
						.border_set(symbols::border::EMPTY),
				);
			frame.render_widget(card, card_chunk);

			// STATS
			let stats = Paragraph::new(&state.stats)
				.alignment(Alignment::Center)
				.block(
					Block::bordered()
						.padding(ratatui::widgets::Padding::proportional(1))
						.border_set(symbols::border::EMPTY),
				)
				.style(
					Style::new()
						.fg(Color::Rgb(240, 255, 255))
						.bg(Color::Rgb(100, 120, 120)),
				);
			frame.render_widget(stats, stats_chunk);

			// SHOP
			let rule = "─".repeat(shop_chunk.width.saturating_sub(10) as usize);
			let shop = Paragraph::new(format!("Shop: {} cards\n\n{}", state.cards, rule))
				.alignment(Alignment::Center)
				.block(Block::new().padding(ratatui::widgets::Padding::proportional(1)))
				.style(Style::new().fg(Color::Rgb(220, 235, 255)));
			frame.render_widget(shop, shop_chunk);
		} // Screen::Main
	}
}
