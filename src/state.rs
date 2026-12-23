use ratatui::text::Text;

pub enum Screen {
	Main,
}

pub struct Stats {
	pub total_clicks: i32,
	pub clicks_this_reset: i32,
	pub resets: i32,
}

impl<'a> From<&Stats> for Text<'a> {
	fn from(val: &Stats) -> Self {
		format!(
			"Stats\n\n\nTotal\nClicks: {}\n\nClicks\nThis\nReset: {}\n\nResets: {}",
			val.total_clicks, val.clicks_this_reset, val.resets,
		)
		.into()
	}
}

pub struct State {
	pub screen: Screen,
	pub stats: Stats,
	pub cards: u32,
	pub card_rect: Option<ratatui::layout::Rect>,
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
		}
	}
}
