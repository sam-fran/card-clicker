use ratatui::text::Text;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
	Main,
	TooSmall,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct State {
	pub screen: Screen,
	pub total_clicks: i32,
	pub clicks_this_reset: i32,
	pub resets: i32,
	pub cards: u32,
	pub card_rect: Option<ratatui::layout::Rect>,
	pub reset_points: f64,
}

impl State {
	pub fn format_stats(&self) -> Text<'_> {
		format!(
			"Stats\n\n\nTotal\nClicks: {}\n\nClicks This\nReset: {}\n\nResets: {}\n\nPoints On\nReset: {:.2}",
			self.total_clicks, self.clicks_this_reset, self.resets, self.points_if_reset()
		)
		.into()
	}

	pub fn points_if_reset(&self) -> f64 {
		((self.cards as f64 * 3_f64).sqrt() / (12_f64 + (self.resets as f64))).max(0_f64)
	}
}

impl std::default::Default for State {
	fn default() -> Self {
		State {
			screen: Screen::Main,
			total_clicks: 0,
			clicks_this_reset: 0,
			resets: 0,
			cards: 0,
			card_rect: None,
			reset_points: 0_f64,
		}
	}
}
