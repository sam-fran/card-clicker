use ratatui::{
	Frame,
	layout::{
		Alignment,
		Constraint::{Fill, Length},
		Direction, Layout,
	},
	prelude::*,
	widgets::{Block, Padding, Paragraph},
};

use crate::state::{self as statemod, Screen};

// UI Style constants
const PADDING_LEVEL:          u16   = 2;
const BACKGROUND_COLOR:       Color = Color::Rgb(0, 0, 0);
const STATS_BACKGROUND_COLOR: Color = Color::Rgb(100, 120, 120);
const STATS_TEXT_COLOR:       Color = Color::Rgb(255, 255, 255);
const SHOP_TEXT_COLOR:        Color = Color::Rgb(220, 235, 255);

pub fn render(frame: &mut Frame, state: &mut statemod::State) {
	match state.screen {
		Screen::Main => {
			// Black background
			frame.render_widget(Block::default().bg(BACKGROUND_COLOR), frame.area());

			let chunks = Layout::default()
				.direction(Direction::Horizontal)
				.constraints([
					Length(1),
					Fill(1),
					Length(1),
					Fill(1),
					Length(1),
					Fill(1),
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
				.block(Block::new().padding(Padding::proportional(PADDING_LEVEL)));
			frame.render_widget(card, card_chunk);

			// STATS
			let stats = Paragraph::new(&state.stats)
				.alignment(Alignment::Center)
				.block(Block::new().padding(ratatui::widgets::Padding::proportional(PADDING_LEVEL)))
				.style(
					Style::new()
						.fg(STATS_TEXT_COLOR)
						.bg(STATS_BACKGROUND_COLOR),
				);
			frame.render_widget(stats, stats_chunk);

			// SHOP
			let rule = "─".repeat(shop_chunk.width.saturating_sub(10) as usize);
			let shop = Paragraph::new(format!("Shop: {} cards\n\n{}", state.cards, rule))
				.alignment(Alignment::Center)
				.block(Block::new().padding(ratatui::widgets::Padding::proportional(PADDING_LEVEL)))
				.style(Style::new().fg(SHOP_TEXT_COLOR));
			frame.render_widget(shop, shop_chunk);
		} // Screen::Main
	}
}
