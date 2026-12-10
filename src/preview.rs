use std::{
    io::{self, IsTerminal},
    path::{Path, PathBuf},
};

use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use image::ImageReader;
use ratatui::{
    layout::{Constraint, Layout},
    widgets::{Block, Paragraph},
};
use ratatui_image::{StatefulImage, picker::Picker, protocol::StatefulProtocol};

pub struct ImageState {
    pub protocol: StatefulProtocol,
    pub path: PathBuf,
    pub dimensions: (u32, u32),
}

pub fn init_picker() -> Picker {
    Picker::from_query_stdio().unwrap_or_else(|_| Picker::halfblocks())
}

pub fn load_image(picker: &Picker, path: &Path) -> Result<ImageState, String> {
    let reader = ImageReader::open(path)
        .map_err(|err| format!("failed to open {}: {err}", path.display()))?
        .with_guessed_format()
        .map_err(|err| format!("failed to detect image format: {err}"))?;
    let image = reader
        .decode()
        .map_err(|err| format!("failed to decode image: {err}"))?;
    let dimensions = (image.width(), image.height());
    let protocol = picker.new_resize_protocol(image);
    Ok(ImageState {
        protocol,
        path: path.to_path_buf(),
        dimensions,
    })
}

pub fn run_cli_preview(path: &Path) -> Result<(), String> {
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err("noodle preview requires an interactive terminal".into());
    }
    let image = ImageReader::open(path)
        .map_err(|err| format!("failed to open {}: {err}", path.display()))?
        .with_guessed_format()
        .map_err(|err| format!("failed to detect image format: {err}"))?
        .decode()
        .map_err(|err| format!("failed to decode image: {err}"))?;

    ratatui::run(|terminal| -> io::Result<()> {
        let picker = init_picker();
        let protocol_name = format!("{:?}", picker.protocol_type());
        let title = format!(" noodle — {} ", path.display());
        let mut protocol = picker.new_resize_protocol(image);

        loop {
            terminal.draw(|frame| {
                let [content, footer] =
                    Layout::vertical([Constraint::Min(0), Constraint::Length(1)])
                        .areas(frame.area());
                let block = Block::bordered().title(title.as_str());
                let inner = block.inner(content);
                frame.render_widget(block, content);
                frame.render_stateful_widget(StatefulImage::default(), inner, &mut protocol);
                frame.render_widget(
                    Paragraph::new(format!(" {protocol_name}   q/Esc Quit")),
                    footer,
                );
            })?;

            match event::read()? {
                Event::Key(key) if key.kind == KeyEventKind::Press => {
                    if key.code == KeyCode::Esc
                        || key.code == KeyCode::Char('q')
                        || (key.code == KeyCode::Char('c')
                            && key.modifiers.contains(KeyModifiers::CONTROL))
                    {
                        return Ok(());
                    }
                }
                Event::Resize(..) => {}
                _ => {}
            }
        }
    })
    .map_err(|err| err.to_string())
}
