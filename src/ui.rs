use ratatui::{
	Frame,
	layout::{
		Alignment,
		Constraint::{Fill, Length},
		Layout,
	},
	prelude::*,
	widgets::{Block, Padding, Paragraph},
};

use crate::state::{self as statemod, Screen};

// UI Style constants
const PADDING_LEVEL: u16 = 2;
const BACKGROUND_COLOR: Color = Color::Rgb(10, 20, 20);
const ACCENT_COLOR: Color = Color::Rgb(180, 200, 200);
const STATS_TEXT_COLOR: Color = Color::Rgb(10, 20, 20);

pub fn render(frame: &mut Frame, state: &mut statemod::State) {
	match state.screen {
		Screen::Main => {
			frame.render_widget(Block::default().bg(BACKGROUND_COLOR), frame.area());

			let chunks = Layout::horizontal([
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

			let bottom_bar_chunk =
				Layout::vertical([Fill(1), Length(1), Length(1)]).split(stats_chunk)[1];

			state.card_rect = Some(card_chunk);

			// CARD
			let card = Paragraph::new("ADD CARD\nART HERE")
				.alignment(Alignment::Center)
				.block(Block::new().padding(Padding::proportional(PADDING_LEVEL)));
			frame.render_widget(card, card_chunk);

			// STATS
			let stats = Paragraph::new(state.format_stats())
				.alignment(Alignment::Center)
				.block(Block::new().padding(ratatui::widgets::Padding::proportional(PADDING_LEVEL)))
				.style(Style::new().fg(STATS_TEXT_COLOR).bg(ACCENT_COLOR));
			frame.render_widget(stats, stats_chunk);

			// BOTTOM BAR
			let bottom_bar = Paragraph::new("Press 'q' to quit, 'r' to reset")
				.alignment(Alignment::Center)
				.style(Style::new().fg(STATS_TEXT_COLOR).bg(ACCENT_COLOR));
			frame.render_widget(bottom_bar, bottom_bar_chunk);

			// SHOP
			let rule = "─".repeat(shop_chunk.width.saturating_sub(6) as usize);
			let shop = Paragraph::new(format!("Shop: {} cards  {} reset points\n\n{}", state.cards, state.reset_points, rule))
				.alignment(Alignment::Center)
				.block(Block::new().padding(ratatui::widgets::Padding::proportional(PADDING_LEVEL)))
				.style(Style::new().fg(ACCENT_COLOR));
			frame.render_widget(shop, shop_chunk);
		}

		Screen::TooSmall => {
			frame.render_widget(Block::default().bg(BACKGROUND_COLOR), frame.area());
			let chunks = Layout::vertical([Fill(2), Length(1), Fill(3)]).split(frame.area());

			let message = Paragraph::new("Terminal too small! Please resize to at least 80x24.")
				.alignment(Alignment::Center)
				.style(Style::new().bg(ACCENT_COLOR));
			frame.render_widget(message, chunks[1]);
		}
	}
}
