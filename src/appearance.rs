use ratatui::style::{Color, Style};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    #[default]
    #[serde(alias = "custom")]
    Mocha,
    TokyoNight,
    Gruvbox,
    #[serde(alias = "ocean")]
    Nord,
    #[serde(alias = "dusk")]
    Dracula,
    RosePine,
    Kanagawa,
    OneDark,
    #[serde(alias = "forest")]
    Everforest,
    SolarizedDark,
}

impl Theme {
    pub const CHOICES: [Self; 10] = [
        Self::Mocha,
        Self::TokyoNight,
        Self::Gruvbox,
        Self::Nord,
        Self::Dracula,
        Self::RosePine,
        Self::Kanagawa,
        Self::OneDark,
        Self::Everforest,
        Self::SolarizedDark,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Mocha => "Catppuccin Mocha",
            Self::TokyoNight => "Tokyo Night",
            Self::Gruvbox => "Gruvbox Dark",
            Self::Nord => "Nord",
            Self::Dracula => "Dracula",
            Self::RosePine => "Rosé Pine",
            Self::Kanagawa => "Kanagawa",
            Self::OneDark => "One Dark",
            Self::Everforest => "Everforest",
            Self::SolarizedDark => "Solarized Dark",
        }
    }

    pub fn step(self, delta: isize) -> Self {
        let len = Self::CHOICES.len() as isize;
        let idx = Self::CHOICES
            .iter()
            .position(|choice| *choice == self)
            .unwrap_or(0) as isize;
        let next = (idx + delta).rem_euclid(len) as usize;
        Self::CHOICES[next]
    }

    pub fn chrome(self) -> Chrome {
        // [canvas, panel, selected, text, muted, border, accent]
        let colors = match self {
            Self::Mocha => [
                0x1e1e2e, 0x181825, 0x313244, 0xcdd6f4, 0xa6adc8, 0x6c7086, 0xcba6f7,
            ],
            Self::TokyoNight => [
                0x1a1b26, 0x16161e, 0x292e42, 0xc0caf5, 0x787c99, 0x414868, 0x7aa2f7,
            ],
            Self::Gruvbox => [
                0x282828, 0x1d2021, 0x504945, 0xebdbb2, 0xbdae93, 0x665c54, 0xfabd2f,
            ],
            Self::Nord => [
                0x2e3440, 0x242933, 0x3b4252, 0xeceff4, 0xd8dee9, 0x4c566a, 0x88c0d0,
            ],
            Self::Dracula => [
                0x282a36, 0x21222c, 0x44475a, 0xf8f8f2, 0xb6b9d6, 0x6272a4, 0xbd93f9,
            ],
            Self::RosePine => [
                0x191724, 0x1f1d2e, 0x26233a, 0xe0def4, 0x908caa, 0x524f67, 0xebbcba,
            ],
            Self::Kanagawa => [
                0x1f1f28, 0x16161d, 0x2a2a37, 0xdcd7ba, 0xa6a69c, 0x54546d, 0x7e9cd8,
            ],
            Self::OneDark => [
                0x282c34, 0x21252b, 0x353b45, 0xabb2bf, 0x7f848e, 0x4b5263, 0x61afef,
            ],
            Self::Everforest => [
                0x2d353b, 0x232a2e, 0x3d484d, 0xd3c6aa, 0x9da9a0, 0x56635f, 0xa7c080,
            ],
            Self::SolarizedDark => [
                0x002b36, 0x073642, 0x0d4a58, 0x93a1a1, 0x657b83, 0x586e75, 0x2aa198,
            ],
        };
        let [canvas, panel, selected, text, muted, border, accent] = colors.map(rgb_color);
        Chrome {
            canvas,
            panel,
            selected,
            text,
            muted,
            border,
            accent,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Chrome {
    pub canvas: Color,
    pub panel: Color,
    pub selected: Color,
    pub text: Color,
    pub muted: Color,
    pub border: Color,
    pub accent: Color,
}

impl Chrome {
    pub fn canvas_style(self) -> Style {
        Style::new().fg(self.text).bg(self.canvas)
    }

    pub fn panel(self) -> Style {
        Style::new().fg(self.text).bg(self.panel)
    }

    pub fn selection(self) -> Style {
        Style::new().fg(self.text).bg(self.selected)
    }
}

pub fn rgb_color(hex: u32) -> Color {
    Color::Rgb(
        ((hex >> 16) & 0xff) as u8,
        ((hex >> 8) & 0xff) as u8,
        (hex & 0xff) as u8,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_step_wraps_in_both_directions() {
        assert_eq!(Theme::Mocha.step(-1), Theme::SolarizedDark);
        assert_eq!(Theme::SolarizedDark.step(1), Theme::Mocha);
        assert_eq!(Theme::Mocha.step(1), Theme::TokyoNight);
    }

    #[test]
    fn legacy_theme_names_deserialize_cleanly() {
        let custom: Theme = serde_json::from_str("\"custom\"").unwrap();
        assert_eq!(custom, Theme::Mocha);
        let nord: Theme = serde_json::from_str("\"nord\"").unwrap();
        assert_eq!(nord, Theme::Nord);
    }
}
