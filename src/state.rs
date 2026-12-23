use ratatui::text::Text;

pub enum Screen {
	Main,
}

pub struct Stats {
	pub total_clicks: i32,
	pub clicks_this_reset: i32,
	pub resets: i32,
}

pub struct State {
	pub screen: Screen,
	pub stats: Stats,
	pub cards: u32,
	pub card_rect: Option<ratatui::layout::Rect>,
	pub reset_points: f64,
}

impl State {
	pub fn format_stats(&self) -> Text<'_> {
		format!(
			"Stats\n\n\nTotal\nClicks: {}\n\nClicks\nThis\nReset: {}\n\nResets: {}\n\nPoints\nIf\nReset: {:.2}",
			self.stats.total_clicks, self.stats.clicks_this_reset, self.stats.resets, self.points_if_reset()
		)
		.into()
	}

	pub fn points_if_reset(&self) -> f64 {
		((self.cards as f64 * 3_f64).sqrt() / (12_f64 + (self.stats.resets as f64))).max(0_f64)
	}
}

impl std::default::Default for State {
	fn default() -> Self {
		State {
			screen: Screen::Main,
			stats: Stats {
				total_clicks: 0,
				clicks_this_reset: 0,
				resets: 0,
			},
			cards: 0,
			card_rect: None,
			reset_points: 0_f64,
		}
	}
}