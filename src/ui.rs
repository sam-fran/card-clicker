use ratatui::{
	Frame,
	layout::{
		Alignment,
		Constraint::{self, Length},
		Direction, Layout,
	},
	prelude::*,
	style::Stylize,
	symbols,
	widgets::{Block, Paragraph},
};

use crate::state::{self as statemod, Screen};

pub fn render(frame: &mut Frame, state: &statemod::State) {
	match state.screen {
		Screen::Main => {
			let chunks = Layout::default()
				.direction(Direction::Horizontal)
				.constraints([
					Constraint::Percentage(30),
					Length(1),
					Constraint::Percentage(30),
					Length(1),
					Constraint::Percentage(40),
				])
				.split(frame.area());

			let main_chunk = chunks[0];
			let stats_chunk = chunks[2];
			let shop_chunk = chunks[4];

			// MAIN
			let main = Paragraph::new("ADD CARD\nART HERE")
				.alignment(Alignment::Center)
				.block(
					Block::bordered()
						.padding(ratatui::widgets::Padding::proportional(1))
						.border_set(symbols::border::EMPTY),
				);
			frame.render_widget(main, main_chunk);

			// STATS
			let stats = Paragraph::new(&state.stats)
				.alignment(Alignment::Center)
				.bg(Color::Rgb(210, 240, 240))
				.block(
					Block::bordered()
						.padding(ratatui::widgets::Padding::proportional(1))
						.border_set(symbols::border::EMPTY),
				);
			frame.render_widget(stats, stats_chunk);

			// SHOP
			let rule = "─".repeat(shop_chunk.width.saturating_sub(10) as usize);
			let shop = Paragraph::new(format!("Shop\n\n{rule}"))
				.alignment(Alignment::Center)
				.block(
					Block::bordered()
						.padding(ratatui::widgets::Padding::proportional(1))
						.border_set(symbols::border::ROUNDED)
						.border_style(Style::new().blue().bold()),
				);
			frame.render_widget(shop, shop_chunk);
		} // Screen::Main
	}
}
