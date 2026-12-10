use std::{
    collections::{BTreeMap, BTreeSet},
    io::{self, IsTerminal, Stdout},
};

use crossterm::{
    event::{
        DisableMouseCapture, EnableMouseCapture, Event, EventStream, KeyCode, KeyEvent,
        KeyEventKind, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
    },
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use futures_util::StreamExt;
use ratatui::{
    Frame, Terminal,
    backend::CrosstermBackend,
    layout::{Constraint, Layout, Position, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap},
};

use crate::{
    appearance::Chrome,
    config::Config,
    fake::DemoData,
    model::{Course, Module, ModuleKind, Section, format_bytes},
    settings::{Settings, SettingsAction},
    state::LocalState,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Focus {
    Courses,
    Content,
}

enum ContentView {
    Outline,
    Detail {
        section_id: u64,
        module: Module,
        scroll: u16,
        selected_file: usize,
    },
}

#[derive(Clone)]
enum OutlineRow {
    Section {
        section_id: u64,
        name: String,
        module_count: usize,
        done_count: usize,
        done: bool,
        collapsed: bool,
    },
    Module {
        section_id: u64,
        module: Module,
        done: bool,
    },
}

pub struct App {
    site_label: String,
    user_label: String,
    is_demo: bool,
    config: Config,
    local_state: LocalState,
    courses: Vec<Course>,
    sections: BTreeMap<u64, Vec<Section>>,
    focus: Focus,
    view: ContentView,
    selected_course: ListState,
    selected_row: ListState,
    collapsed_sections: BTreeSet<u64>,
    filter_active: bool,
    filter_query: String,
    settings: Option<Settings>,
    status: String,
    courses_area: Rect,
    content_area: Rect,
    pointer: Option<Position>,
    should_quit: bool,
}

impl App {
    pub fn from_demo(demo: DemoData, config: Config) -> Self {
        let mut selected_course = ListState::default();
        if !demo.courses.is_empty() {
            selected_course.select(Some(0));
        }
        let mut selected_row = ListState::default();
        selected_row.select(Some(0));

        Self {
            site_label: demo.site_name,
            user_label: demo.user_fullname,
            is_demo: true,
            config,
            local_state: LocalState::default(),
            courses: demo.courses,
            sections: demo.sections,
            focus: Focus::Courses,
            view: ContentView::Outline,
            selected_course,
            selected_row,
            collapsed_sections: BTreeSet::new(),
            filter_active: false,
            filter_query: String::new(),
            settings: None,
            status: "Offline demo mode (--fake)".into(),
            courses_area: Rect::default(),
            content_area: Rect::default(),
            pointer: None,
            should_quit: false,
        }
    }

    pub fn from_empty_session(
        site_name: String,
        user_fullname: String,
        config: Config,
        local_state: LocalState,
    ) -> Self {
        Self {
            site_label: site_name,
            user_label: user_fullname,
            is_demo: false,
            config,
            local_state,
            courses: Vec::new(),
            sections: BTreeMap::new(),
            focus: Focus::Courses,
            view: ContentView::Outline,
            selected_course: ListState::default(),
            selected_row: ListState::default(),
            collapsed_sections: BTreeSet::new(),
            filter_active: false,
            filter_query: String::new(),
            settings: None,
            status: "Live course loading lands in Milestone 3 (try `noodle --fake` for demo)"
                .into(),
            courses_area: Rect::default(),
            content_area: Rect::default(),
            pointer: None,
            should_quit: false,
        }
    }

    fn filtered_courses(&self) -> Vec<&Course> {
        let query = self.filter_query.trim().to_ascii_lowercase();
        if query.is_empty() || self.focus != Focus::Courses {
            return self.courses.iter().collect();
        }
        self.courses
            .iter()
            .filter(|course| {
                course.fullname.to_ascii_lowercase().contains(&query)
                    || course.shortname.to_ascii_lowercase().contains(&query)
            })
            .collect()
    }

    fn active_course(&self) -> Option<&Course> {
        let courses = self.filtered_courses();
        let idx = self.selected_course.selected()?;
        courses.get(idx).copied()
    }

    fn active_course_id(&self) -> Option<u64> {
        self.active_course().map(|course| course.id)
    }

    fn outline_rows(&self) -> Vec<OutlineRow> {
        let Some(course_id) = self.active_course_id() else {
            return Vec::new();
        };
        let Some(sections) = self.sections.get(&course_id) else {
            return Vec::new();
        };

        let query = if self.focus == Focus::Content {
            self.filter_query.trim().to_ascii_lowercase()
        } else {
            String::new()
        };

        let mut rows = Vec::new();
        for section in sections {
            let matching_modules: Vec<&Module> = if query.is_empty() {
                section.modules.iter().collect()
            } else {
                section
                    .modules
                    .iter()
                    .filter(|module| {
                        module.name.to_ascii_lowercase().contains(&query)
                            || module
                                .description
                                .as_deref()
                                .is_some_and(|d| d.to_ascii_lowercase().contains(&query))
                    })
                    .collect()
            };

            let section_matches =
                query.is_empty() || section.name.to_ascii_lowercase().contains(&query);
            if !section_matches && matching_modules.is_empty() {
                continue;
            }

            let module_ids: Vec<u64> = section.modules.iter().map(|m| m.id).collect();
            let done_count = self.local_state.done_count(&module_ids);
            let section_done = self.local_state.is_section_done(section.id, &module_ids);

            let collapsed = query.is_empty() && self.collapsed_sections.contains(&section.id);
            rows.push(OutlineRow::Section {
                section_id: section.id,
                name: section.name.clone(),
                module_count: section.modules.len(),
                done_count,
                done: section_done,
                collapsed,
            });

            if !collapsed {
                let modules_to_show = if !query.is_empty() && !matching_modules.is_empty() {
                    matching_modules
                } else {
                    section.modules.iter().collect()
                };
                for module in modules_to_show {
                    let module_done = self.local_state.is_module_done(module.id);
                    rows.push(OutlineRow::Module {
                        section_id: section.id,
                        module: module.clone(),
                        done: module_done,
                    });
                }
            }
        }
        rows
    }

    fn clamp_selections(&mut self) {
        let course_count = self.filtered_courses().len();
        if course_count == 0 {
            self.selected_course.select(None);
        } else {
            let current = self.selected_course.selected().unwrap_or(0);
            self.selected_course
                .select(Some(current.min(course_count - 1)));
        }

        let row_count = self.outline_rows().len();
        if row_count == 0 {
            self.selected_row.select(None);
        } else {
            let current = self.selected_row.selected().unwrap_or(0);
            self.selected_row.select(Some(current.min(row_count - 1)));
        }
    }

    fn on_course_changed(&mut self) {
        self.view = ContentView::Outline;
        self.selected_row = ListState::default();
        if !self.outline_rows().is_empty() {
            self.selected_row.select(Some(0));
        }
    }

    fn handle_key(&mut self, key: KeyEvent) {
        if key.kind != KeyEventKind::Press {
            return;
        }
        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
            self.should_quit = true;
            return;
        }

        if self.settings.is_some() {
            let course_id = self.active_course_id();
            let action = self.settings.as_mut().expect("settings present").key(
                key,
                &mut self.config,
                course_id,
            );
            match action {
                SettingsAction::Close => self.settings = None,
                SettingsAction::Updated => {
                    self.status = "Settings updated".into();
                }
                SettingsAction::None => {}
            }
            return;
        }

        if self.filter_active {
            match key.code {
                KeyCode::Esc => {
                    self.filter_active = false;
                    self.filter_query.clear();
                    self.clamp_selections();
                }
                KeyCode::Enter => {
                    self.filter_active = false;
                }
                KeyCode::Backspace => {
                    self.filter_query.pop();
                    self.clamp_selections();
                }
                KeyCode::Char('u') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                    self.filter_query.clear();
                    self.clamp_selections();
                }
                KeyCode::Char(ch) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
                    self.filter_query.push(ch);
                    self.clamp_selections();
                }
                _ => {}
            }
            return;
        }

        match key.code {
            KeyCode::Char('q') => {
                self.should_quit = true;
                return;
            }
            KeyCode::Char('t') => {
                self.settings = Some(Settings::new());
                return;
            }
            KeyCode::Char('/') => {
                if matches!(self.view, ContentView::Outline) {
                    self.filter_active = true;
                    return;
                }
            }
            KeyCode::Tab => {
                self.focus = match self.focus {
                    Focus::Courses => Focus::Content,
                    Focus::Content => Focus::Courses,
                };
                self.clamp_selections();
                return;
            }
            _ => {}
        }

        match self.focus {
            Focus::Courses => self.handle_courses_key(key),
            Focus::Content => self.handle_content_key(key),
        }
    }

    fn handle_courses_key(&mut self, key: KeyEvent) {
        let count = self.filtered_courses().len();
        match key.code {
            KeyCode::Up | KeyCode::Char('k') if count > 0 => {
                let prev = self.selected_course.selected().unwrap_or(0);
                let next = prev.saturating_sub(1);
                if next != prev {
                    self.selected_course.select(Some(next));
                    self.on_course_changed();
                }
            }
            KeyCode::Down | KeyCode::Char('j') if count > 0 => {
                let prev = self.selected_course.selected().unwrap_or(0);
                let next = (prev + 1).min(count - 1);
                if next != prev {
                    self.selected_course.select(Some(next));
                    self.on_course_changed();
                }
            }
            KeyCode::Right | KeyCode::Char('l') | KeyCode::Enter if count > 0 => {
                self.focus = Focus::Content;
                self.clamp_selections();
            }
            KeyCode::Esc if !self.filter_query.is_empty() => {
                self.filter_query.clear();
                self.clamp_selections();
            }
            _ => {}
        }
    }

    fn handle_content_key(&mut self, key: KeyEvent) {
        if let ContentView::Detail {
            section_id,
            module,
            scroll,
            selected_file,
        } = &mut self.view
        {
            let file_count = module.contents.len();
            match key.code {
                KeyCode::Esc | KeyCode::Left | KeyCode::Char('h') => {
                    self.view = ContentView::Outline;
                }
                KeyCode::Char('x') => {
                    let sec_id = *section_id;
                    let mod_id = module.id;
                    let mod_name = module.name.clone();
                    self.toggle_module_done(sec_id, mod_id, &mod_name);
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    if file_count > 1 && *selected_file > 0 {
                        *selected_file -= 1;
                    } else {
                        *scroll = scroll.saturating_sub(1);
                    }
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    if file_count > 1 && *selected_file + 1 < file_count {
                        *selected_file += 1;
                    } else {
                        *scroll = scroll.saturating_add(1);
                    }
                }
                KeyCode::PageUp => *scroll = scroll.saturating_sub(8),
                KeyCode::PageDown => *scroll = scroll.saturating_add(8),
                KeyCode::Enter | KeyCode::Char('d') => {
                    if let Some(file) = module.contents.get(*selected_file) {
                        let action = if key.code == KeyCode::Char('d') {
                            "Download"
                        } else {
                            "Open"
                        };
                        self.status = format!(
                            "{action} `{}` (downloads & xdg-open arrive in Milestone 4)",
                            file.filename
                        );
                    } else if let Some(url) = &module.url {
                        self.status = format!("Link: {url} (xdg-open arrives in Milestone 4)");
                    }
                }
                _ => {}
            }
            return;
        }

        let rows = self.outline_rows();
        let count = rows.len();

        match key.code {
            KeyCode::Left | KeyCode::Char('h') => {
                self.focus = Focus::Courses;
            }
            KeyCode::Esc => {
                if !self.filter_query.is_empty() {
                    self.filter_query.clear();
                    self.clamp_selections();
                } else {
                    self.focus = Focus::Courses;
                }
            }
            KeyCode::Up | KeyCode::Char('k') if count > 0 => {
                let next = self.selected_row.selected().unwrap_or(0).saturating_sub(1);
                self.selected_row.select(Some(next));
            }
            KeyCode::Down | KeyCode::Char('j') if count > 0 => {
                let next = (self.selected_row.selected().unwrap_or(0) + 1).min(count - 1);
                self.selected_row.select(Some(next));
            }
            KeyCode::Char(' ') if count > 0 => {
                if let Some(row) = self.selected_row.selected().and_then(|idx| rows.get(idx)) {
                    let section_id = match row {
                        OutlineRow::Section { section_id, .. }
                        | OutlineRow::Module { section_id, .. } => *section_id,
                    };
                    self.toggle_section(section_id);
                }
            }
            KeyCode::Char('z') => {
                if let Some(course_id) = self.active_course_id()
                    && let Some(sections) = self.sections.get(&course_id)
                {
                    for section in sections {
                        self.collapsed_sections.insert(section.id);
                    }
                    self.clamp_selections();
                }
            }
            KeyCode::Char('Z') => {
                if let Some(course_id) = self.active_course_id()
                    && let Some(sections) = self.sections.get(&course_id)
                {
                    for section in sections {
                        self.collapsed_sections.remove(&section.id);
                    }
                    self.clamp_selections();
                }
            }
            KeyCode::Char('x') if count > 0 => {
                if let Some(row) = self.selected_row.selected().and_then(|idx| rows.get(idx)) {
                    match row {
                        OutlineRow::Section {
                            section_id, name, ..
                        } => {
                            self.toggle_section_done(*section_id, name);
                        }
                        OutlineRow::Module {
                            section_id, module, ..
                        } => {
                            self.toggle_module_done(*section_id, module.id, &module.name);
                        }
                    }
                }
            }
            KeyCode::Enter | KeyCode::Right | KeyCode::Char('l') if count > 0 => {
                if let Some(row) = self.selected_row.selected().and_then(|idx| rows.get(idx)) {
                    match row {
                        OutlineRow::Section { section_id, .. } => {
                            self.toggle_section(*section_id);
                        }
                        OutlineRow::Module {
                            section_id, module, ..
                        } => {
                            self.view = ContentView::Detail {
                                section_id: *section_id,
                                module: module.clone(),
                                scroll: 0,
                                selected_file: 0,
                            };
                        }
                    }
                }
            }
            _ => {}
        }
    }

    fn toggle_section(&mut self, section_id: u64) {
        if !self.collapsed_sections.remove(&section_id) {
            self.collapsed_sections.insert(section_id);
        }
        self.clamp_selections();
    }

    fn section_module_ids(&self, section_id: u64) -> Vec<u64> {
        self.active_course_id()
            .and_then(|course_id| self.sections.get(&course_id))
            .and_then(|sections| sections.iter().find(|s| s.id == section_id))
            .map(|section| section.modules.iter().map(|m| m.id).collect())
            .unwrap_or_default()
    }

    fn toggle_module_done(&mut self, section_id: u64, module_id: u64, name: &str) {
        let siblings = self.section_module_ids(section_id);
        let done = self
            .local_state
            .toggle_module(section_id, module_id, &siblings);
        self.persist_local_state();
        self.status = if done {
            format!("Marked done: {name}")
        } else {
            format!("Unmarked: {name}")
        };
    }

    fn toggle_section_done(&mut self, section_id: u64, name: &str) {
        let module_ids = self.section_module_ids(section_id);
        let done = self.local_state.toggle_section(section_id, &module_ids);
        self.persist_local_state();
        self.status = if done {
            format!("Marked week done: {name}")
        } else {
            format!("Unmarked week: {name}")
        };
    }

    fn persist_local_state(&mut self) {
        if self.is_demo {
            return;
        }
        if let Err(err) = self.local_state.save() {
            self.status = format!("Failed to save local state: {err}");
        }
    }

    fn handle_mouse(&mut self, event: MouseEvent) {
        let pos = Position::new(event.column, event.row);
        self.pointer = Some(pos);

        if self.settings.is_some() {
            let course_id = self.active_course_id();
            let action = self.settings.as_mut().expect("settings present").mouse(
                event,
                &mut self.config,
                course_id,
            );
            match action {
                SettingsAction::Close => self.settings = None,
                SettingsAction::Updated => self.status = "Settings updated".into(),
                SettingsAction::None => {}
            }
            return;
        }

        if self.courses_area.contains(pos) {
            match event.kind {
                MouseEventKind::Down(MouseButton::Left) => {
                    let index =
                        self.selected_course.offset() + usize::from(pos.y - self.courses_area.y);
                    let count = self.filtered_courses().len();
                    if index < count {
                        let already_selected = self.selected_course.selected() == Some(index);
                        self.selected_course.select(Some(index));
                        if already_selected {
                            self.focus = Focus::Content;
                        } else {
                            self.focus = Focus::Courses;
                            self.on_course_changed();
                        }
                    }
                }
                MouseEventKind::ScrollUp => {
                    self.focus = Focus::Courses;
                    self.handle_courses_key(KeyEvent::new(KeyCode::Up, KeyModifiers::NONE));
                }
                MouseEventKind::ScrollDown => {
                    self.focus = Focus::Courses;
                    self.handle_courses_key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
                }
                _ => {}
            }
            return;
        }

        if self.content_area.contains(pos) {
            match event.kind {
                MouseEventKind::Down(MouseButton::Left) => {
                    self.focus = Focus::Content;
                    if matches!(self.view, ContentView::Outline) {
                        let index =
                            self.selected_row.offset() + usize::from(pos.y - self.content_area.y);
                        let rows = self.outline_rows();
                        if index < rows.len() {
                            let already_selected = self.selected_row.selected() == Some(index);
                            self.selected_row.select(Some(index));
                            if already_selected {
                                self.handle_content_key(KeyEvent::new(
                                    KeyCode::Enter,
                                    KeyModifiers::NONE,
                                ));
                            }
                        }
                    }
                }
                MouseEventKind::ScrollUp => {
                    self.focus = Focus::Content;
                    self.handle_content_key(KeyEvent::new(KeyCode::Up, KeyModifiers::NONE));
                }
                MouseEventKind::ScrollDown => {
                    self.focus = Focus::Content;
                    self.handle_content_key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
                }
                _ => {}
            }
        }
    }

    fn render(&mut self, frame: &mut Frame) {
        let course_id = self.active_course_id();
        let chrome = self.config.chrome(course_id);
        let full = frame.area();
        frame.render_widget(Block::new().style(chrome.canvas_style()), full);

        let [main_area, footer_area] =
            Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).areas(full);

        let sidebar_width = (main_area.width / 3).clamp(24, 38).min(main_area.width);
        let [sidebar_area, content_outer] =
            Layout::horizontal([Constraint::Length(sidebar_width), Constraint::Min(0)])
                .areas(main_area);

        self.render_courses_sidebar(frame, sidebar_area, chrome);
        self.render_content_pane(frame, content_outer, chrome);
        self.render_footer(frame, footer_area, chrome);

        if let Some(settings) = &mut self.settings {
            settings.render(frame, full, &self.config, course_id);
        }
    }

    fn render_courses_sidebar(&mut self, frame: &mut Frame, area: Rect, chrome: Chrome) {
        let border_color = if self.focus == Focus::Courses {
            chrome.accent
        } else {
            chrome.border
        };
        let title = if self.is_demo {
            format!(" Courses ({}) ", self.courses.len())
        } else {
            " Courses ".to_owned()
        };
        let block = Block::bordered()
            .title(title)
            .style(chrome.panel())
            .border_style(Style::new().fg(border_color));
        let inner = block.inner(area);
        frame.render_widget(block, area);

        let list_area = if (self.filter_active || !self.filter_query.is_empty())
            && self.focus == Focus::Courses
        {
            let [filter_rect, rest] =
                Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(inner);
            let cursor = if self.filter_active { "_" } else { "" };
            let line = Line::from(vec![
                Span::styled("/ ", Style::new().fg(chrome.accent)),
                Span::styled(
                    format!("{}{}", self.filter_query, cursor),
                    Style::new().fg(chrome.text),
                ),
            ]);
            frame.render_widget(Paragraph::new(line).style(chrome.panel()), filter_rect);
            rest
        } else {
            inner
        };

        self.courses_area = list_area;

        let hovered = self.pointer.and_then(|pos| {
            list_area
                .contains(pos)
                .then(|| self.selected_course.offset() + usize::from(pos.y - list_area.y))
        });

        let courses = self.filtered_courses();
        if courses.is_empty() {
            let empty_msg = if self.courses.is_empty() {
                "No courses loaded."
            } else {
                "No matching courses."
            };
            frame.render_widget(
                Paragraph::new(empty_msg).style(Style::new().fg(chrome.muted).bg(chrome.panel)),
                list_area,
            );
            return;
        }

        let items: Vec<ListItem<'static>> = courses
            .iter()
            .enumerate()
            .map(|(index, course)| {
                let star = if course.is_favourite { "★ " } else { "  " };
                let mut style = chrome.panel();
                if hovered == Some(index) && self.selected_course.selected() != Some(index) {
                    style = style.add_modifier(Modifier::UNDERLINED);
                }
                let line = Line::from(vec![
                    Span::styled(star, Style::new().fg(chrome.accent)),
                    Span::styled(course.fullname.clone(), Style::new().fg(chrome.text)),
                ]);
                ListItem::new(line).style(style)
            })
            .collect();

        let highlight = if self.focus == Focus::Courses {
            chrome.selection().add_modifier(Modifier::BOLD)
        } else {
            chrome.selection()
        };
        let list = List::new(items)
            .style(chrome.panel())
            .highlight_style(highlight);
        frame.render_stateful_widget(list, list_area, &mut self.selected_course);
    }

    fn render_content_pane(&mut self, frame: &mut Frame, area: Rect, chrome: Chrome) {
        let border_color = if self.focus == Focus::Content {
            chrome.accent
        } else {
            chrome.border
        };

        let header_title = match self.active_course() {
            Some(course) => format!(" {} — {} ", course.shortname, course.fullname),
            None => format!(" {} ", self.site_label),
        };

        let block = Block::bordered()
            .title(header_title)
            .style(chrome.canvas_style())
            .border_style(Style::new().fg(border_color));
        let inner = block.inner(area);
        frame.render_widget(block, area);

        if let ContentView::Detail {
            module,
            scroll,
            selected_file,
            ..
        } = &self.view
        {
            self.content_area = inner;
            let done = self.local_state.is_module_done(module.id);
            render_module_detail(frame, inner, module, done, *scroll, *selected_file, chrome);
            return;
        }

        let list_area = if (self.filter_active || !self.filter_query.is_empty())
            && self.focus == Focus::Content
        {
            let [filter_rect, rest] =
                Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(inner);
            let cursor = if self.filter_active { "_" } else { "" };
            let line = Line::from(vec![
                Span::styled("/ ", Style::new().fg(chrome.accent)),
                Span::styled(
                    format!("{}{}", self.filter_query, cursor),
                    Style::new().fg(chrome.text),
                ),
            ]);
            frame.render_widget(
                Paragraph::new(line).style(chrome.canvas_style()),
                filter_rect,
            );
            rest
        } else {
            inner
        };

        self.content_area = list_area;

        let rows = self.outline_rows();
        if rows.is_empty() {
            let msg = if self.courses.is_empty() {
                "Sign in or run `noodle --fake` to preview the TUI."
            } else {
                "No sections or matching items in this course."
            };
            frame.render_widget(
                Paragraph::new(msg).style(Style::new().fg(chrome.muted).bg(chrome.canvas)),
                list_area,
            );
            return;
        }

        let hovered = self.pointer.and_then(|pos| {
            list_area
                .contains(pos)
                .then(|| self.selected_row.offset() + usize::from(pos.y - list_area.y))
        });

        let row_width = usize::from(list_area.width).saturating_sub(1);
        let items: Vec<ListItem<'static>> = rows
            .iter()
            .enumerate()
            .map(|(index, row)| {
                let mut style = chrome.canvas_style();
                if hovered == Some(index) && self.selected_row.selected() != Some(index) {
                    style = style.add_modifier(Modifier::UNDERLINED);
                }
                match row {
                    OutlineRow::Section {
                        name,
                        module_count,
                        done_count,
                        done,
                        collapsed,
                        ..
                    } => {
                        let arrow = if *collapsed { "▸" } else { "▾" };
                        let check = if *done { "✓ " } else { "" };
                        let title_style = if *done {
                            Style::new()
                                .fg(chrome.muted)
                                .add_modifier(Modifier::BOLD | Modifier::CROSSED_OUT)
                        } else {
                            Style::new().fg(chrome.text).add_modifier(Modifier::BOLD)
                        };
                        let right_label = if *done && *module_count > 0 {
                            format!("{done_count}/{module_count} ✓")
                        } else if *done {
                            "✓".to_owned()
                        } else if *done_count > 0 {
                            format!("{done_count}/{module_count}")
                        } else {
                            format!("({module_count})")
                        };
                        let right_style = if *done {
                            Style::new().fg(chrome.accent)
                        } else {
                            Style::new().fg(chrome.muted)
                        };
                        let line = right_aligned_line(
                            vec![
                                Span::styled(
                                    format!("{arrow} {check}"),
                                    Style::new().fg(chrome.accent).add_modifier(Modifier::BOLD),
                                ),
                                Span::styled(name.clone(), title_style),
                            ],
                            Span::styled(right_label, right_style),
                            row_width,
                        );
                        ListItem::new(line).style(style)
                    }
                    OutlineRow::Module { module, done, .. } => {
                        let meta = module_summary_suffix(module);
                        let check = if *done { "✓ " } else { "  " };
                        let title_style = if *done {
                            Style::new()
                                .fg(chrome.muted)
                                .add_modifier(Modifier::CROSSED_OUT)
                        } else {
                            Style::new().fg(chrome.text)
                        };
                        let badge_style = if *done {
                            Style::new().fg(chrome.muted)
                        } else {
                            Style::new().fg(chrome.accent)
                        };
                        let line = right_aligned_line(
                            vec![
                                Span::raw("  "),
                                Span::styled(check, Style::new().fg(chrome.accent)),
                                Span::styled(format!("[{}] ", module.badge()), badge_style),
                                Span::styled(module.name.clone(), title_style),
                            ],
                            Span::styled(meta, Style::new().fg(chrome.muted)),
                            row_width,
                        );
                        ListItem::new(line).style(style)
                    }
                }
            })
            .collect();

        let highlight = if self.focus == Focus::Content {
            chrome.selection().add_modifier(Modifier::BOLD)
        } else {
            chrome.canvas_style()
        };
        let list = List::new(items)
            .style(chrome.canvas_style())
            .highlight_style(highlight);
        frame.render_stateful_widget(list, list_area, &mut self.selected_row);
    }

    fn render_footer(&self, frame: &mut Frame, area: Rect, chrome: Chrome) {
        let hints = if self.settings.as_ref().is_some_and(Settings::is_editing) {
            "Enter Save   Esc Cancel"
        } else if self.settings.is_some() {
            "↑↓ Select   ←→ Change   Enter Edit   Esc Close"
        } else if self.filter_active {
            "Type to filter   Enter Apply   Esc Clear"
        } else if matches!(self.view, ContentView::Detail { .. }) {
            "↑↓ Scroll/Select   Enter Open   d Download   x Done   Esc/← Back   t Settings   q Quit"
        } else if self.focus == Focus::Content {
            "↑↓ Move   Enter Open   Space Fold   x Done   z/Z Fold all   / Filter   ← Courses   t Settings   q Quit"
        } else {
            "↑↓ Move   →/Enter Course   / Filter   t Settings   q Quit"
        };

        let left = format!(" {} ({})", self.site_label, self.user_label);
        let middle = if self.status.is_empty() {
            String::new()
        } else {
            format!(" • {}", self.status)
        };

        let line = right_aligned_line(
            vec![
                Span::styled(
                    left,
                    Style::new().fg(chrome.accent).add_modifier(Modifier::BOLD),
                ),
                Span::styled(middle, Style::new().fg(chrome.text)),
            ],
            Span::styled(format!("{hints} "), Style::new().fg(chrome.muted)),
            usize::from(area.width),
        );

        frame.render_widget(Paragraph::new(line).style(chrome.panel()), area);
    }
}

fn render_module_detail(
    frame: &mut Frame,
    area: Rect,
    module: &Module,
    done: bool,
    scroll: u16,
    selected_file: usize,
    chrome: Chrome,
) {
    let [header_area, body_area] =
        Layout::vertical([Constraint::Length(3), Constraint::Min(0)]).areas(area);

    let header_block = Block::new()
        .borders(Borders::BOTTOM)
        .border_style(Style::new().fg(chrome.border))
        .style(chrome.canvas_style());
    let done_prefix = if done { "✓ " } else { "" };
    let header_lines = vec![
        right_aligned_line(
            vec![
                Span::styled(
                    format!("{done_prefix}[{}] ", module.badge()),
                    Style::new().fg(chrome.accent).add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    module.name.clone(),
                    Style::new().fg(chrome.text).add_modifier(Modifier::BOLD),
                ),
            ],
            Span::styled(
                if done { "Done" } else { "" },
                Style::new().fg(chrome.accent),
            ),
            usize::from(header_area.width).saturating_sub(1),
        ),
        Line::from(Span::styled(
            module
                .url
                .as_deref()
                .unwrap_or("Press Esc or ← to return to course outline"),
            Style::new().fg(chrome.muted),
        )),
    ];
    frame.render_widget(
        Paragraph::new(header_lines)
            .block(header_block)
            .style(chrome.canvas_style()),
        header_area,
    );

    let mut lines: Vec<Line> = Vec::new();
    if let Some(desc) = &module.description
        && !desc.trim().is_empty()
    {
        for line in desc.lines() {
            lines.push(Line::from(Span::styled(
                line.to_owned(),
                Style::new().fg(chrome.text),
            )));
        }
        lines.push(Line::raw(""));
    }

    if let Some(content) = &module.page_content {
        for line in content.lines() {
            lines.push(Line::from(Span::styled(
                line.to_owned(),
                Style::new().fg(chrome.text),
            )));
        }
        lines.push(Line::raw(""));
    }

    if !module.contents.is_empty() {
        lines.push(Line::from(Span::styled(
            format!("Files ({}):", module.contents.len()),
            Style::new().fg(chrome.accent).add_modifier(Modifier::BOLD),
        )));
        for (idx, file) in module.contents.iter().enumerate() {
            let is_selected = idx == selected_file;
            let prefix = if is_selected { "▸ " } else { "  " };
            let row_style = if is_selected {
                chrome.selection().add_modifier(Modifier::BOLD)
            } else {
                chrome.canvas_style()
            };
            let path_prefix = if file.filepath.is_empty() || file.filepath == "/" {
                String::new()
            } else {
                file.filepath.clone()
            };
            let line = right_aligned_line(
                vec![
                    Span::styled(prefix, Style::new().fg(chrome.accent)),
                    Span::styled(
                        format!("{path_prefix}{}", file.filename),
                        Style::new().fg(chrome.text),
                    ),
                ],
                Span::styled(
                    format!("({})", format_bytes(file.filesize)),
                    Style::new().fg(chrome.muted),
                ),
                usize::from(body_area.width).saturating_sub(1),
            )
            .style(row_style);
            lines.push(line);
        }
    }

    if lines.is_empty() {
        lines.push(Line::from(Span::styled(
            "No additional details available.",
            Style::new().fg(chrome.muted),
        )));
    }

    frame.render_widget(
        Paragraph::new(lines)
            .style(chrome.canvas_style())
            .wrap(Wrap { trim: false })
            .scroll((scroll, 0)),
        body_area,
    );
}

fn module_summary_suffix(module: &Module) -> String {
    match module.kind {
        ModuleKind::Folder => format!("({} files)", module.contents.len()),
        ModuleKind::Resource => module
            .contents
            .first()
            .map(|f| format!("({})", format_bytes(f.filesize)))
            .unwrap_or_default(),
        ModuleKind::Url => module.url.clone().unwrap_or_default(),
        _ => String::new(),
    }
}

fn right_aligned_line(
    mut left: Vec<Span<'static>>,
    right: Span<'static>,
    width: usize,
) -> Line<'static> {
    let right_w = right.width();
    if right_w == 0 || width == 0 {
        return Line::from(left);
    }

    let left_w: usize = left.iter().map(Span::width).sum();
    if left_w + 2 + right_w <= width {
        let gap = width - left_w - right_w;
        left.push(Span::raw(" ".repeat(gap)));
        left.push(right);
        return Line::from(left);
    }

    // Truncate the last span in `left` to keep `right` cleanly aligned on the right edge.
    let min_gap = 2;
    if width <= right_w + min_gap {
        return Line::from(left);
    }
    let budget = width - right_w - min_gap;
    let prefix_w: usize = left
        .iter()
        .take(left.len().saturating_sub(1))
        .map(Span::width)
        .sum();

    if let Some(last) = left.last_mut() {
        let last_budget = budget.saturating_sub(prefix_w);
        if last_budget == 0 {
            last.content = String::new().into();
        } else {
            let truncated = truncate_with_ellipsis(last.content.as_ref(), last_budget);
            last.content = truncated.into();
        }
    }

    let new_left_w: usize = left.iter().map(Span::width).sum();
    let gap = width.saturating_sub(new_left_w + right_w).max(1);
    left.push(Span::raw(" ".repeat(gap)));
    left.push(right);
    Line::from(left)
}

fn truncate_with_ellipsis(text: &str, max_width: usize) -> String {
    if max_width == 0 {
        return String::new();
    }
    if Span::raw(text).width() <= max_width {
        return text.to_owned();
    }
    if max_width == 1 {
        return "…".to_owned();
    }
    let mut out = String::new();
    let mut used = 0;
    let target = max_width - 1;
    for ch in text.chars() {
        let w = Span::raw(ch.to_string()).width();
        if used + w > target {
            break;
        }
        out.push(ch);
        used += w;
    }
    out.push('…');
    out
}

struct TerminalGuard {
    terminal: Terminal<CrosstermBackend<Stdout>>,
}

impl TerminalGuard {
    fn enter() -> io::Result<Self> {
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
        let backend = CrosstermBackend::new(stdout);
        let terminal = Terminal::new(backend)?;
        Ok(Self { terminal })
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(
            self.terminal.backend_mut(),
            LeaveAlternateScreen,
            DisableMouseCapture
        );
        let _ = self.terminal.show_cursor();
    }
}

pub async fn run(mut app: App) -> Result<(), String> {
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err("noodle requires an interactive terminal".into());
    }

    let mut guard = TerminalGuard::enter().map_err(|err| err.to_string())?;
    let mut events = EventStream::new();

    loop {
        guard
            .terminal
            .draw(|frame| app.render(frame))
            .map_err(|err| err.to_string())?;

        if app.should_quit {
            break;
        }

        let Some(next_event) = events.next().await else {
            break;
        };
        match next_event.map_err(|err| err.to_string())? {
            Event::Key(key) => app.handle_key(key),
            Event::Mouse(mouse) => app.handle_mouse(mouse),
            Event::Resize(..) => {}
            _ => {}
        }
    }

    Ok(())
}
