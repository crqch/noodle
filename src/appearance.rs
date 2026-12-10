use ratatui::style::{Color, Style};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    #[default]
    Custom,
    Dusk,
    Ocean,
    Forest,
    Mocha,
    Gruvbox,
}

impl Theme {
    pub const CHOICES: [Self; 6] = [
        Self::Custom,
        Self::Dusk,
        Self::Ocean,
        Self::Forest,
        Self::Mocha,
        Self::Gruvbox,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Custom => "Custom",
            Self::Dusk => "Dusk",
            Self::Ocean => "Ocean",
            Self::Forest => "Forest",
            Self::Mocha => "Catppuccin Mocha",
            Self::Gruvbox => "Gruvbox Dark",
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
        let colors = match self {
            Self::Custom => [
                0x161b22, 0x202832, 0x354956, 0xd8e3ed, 0xa2b4c5, 0x566879, 0x7ddfc8,
            ],
            Self::Dusk => [
                0x211c2c, 0x2d233b, 0x49365d, 0xf0dfec, 0xc3abc8, 0x7b6487, 0xe9a9dc,
            ],
            Self::Ocean => [
                0x12202e, 0x182c40, 0x294965, 0xd8ebfc, 0xa2c2d9, 0x547e9c, 0x77d6ff,
            ],
            Self::Forest => [
                0x1b241e, 0x243228, 0x3c5143, 0xe1ecdb, 0xb3c6ae, 0x638269, 0xb3df8a,
            ],
            Self::Mocha => [
                0x1e1e2e, 0x181825, 0x313244, 0xcdd6f4, 0xa6adc8, 0x6c7086, 0xcba6f7,
            ],
            Self::Gruvbox => [
                0x282828, 0x32302f, 0x504945, 0xebdbb2, 0xbdae93, 0x928374, 0xfabd2f,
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
        assert_eq!(Theme::Custom.step(-1), Theme::Gruvbox);
        assert_eq!(Theme::Gruvbox.step(1), Theme::Custom);
        assert_eq!(Theme::Custom.step(1), Theme::Dusk);
    }
}
