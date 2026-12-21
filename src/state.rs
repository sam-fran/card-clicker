use ratatui::text::Text;

pub enum Screen {
	Main,
}

pub struct Stats {
	total_clicks: i32,
	clicks_this_reset: i32,
	resets: i32,
}

impl<'a> Into<Text<'a>> for &Stats {
	fn into(self) -> Text<'a> {
		format!(
			"Stats\n\n\nTotal Clicks: {}\n\n Clicks This Reset: {}\n\n Resets: {}",
			self.total_clicks, self.clicks_this_reset, self.resets,
		)
		.into()
	}
}

pub struct State {
	pub screen: Screen,
	pub stats: Stats,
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
		}
	}
}
