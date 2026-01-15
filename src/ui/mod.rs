pub mod main_menu;
pub mod browse;
pub mod installed;
mod package_detail;
pub mod version_select;
mod confirm;

use ratatui::prelude::*;
use ratatui::widgets::*;

use crate::app::{App, Screen, SearchScope};

pub fn render(frame: &mut Frame, app: &App) {
    let area = frame.area();

    // Main layout: header + content + footer
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),  // Header
            Constraint::Min(0),     // Content
            Constraint::Length(3),  // Footer
        ])
        .split(area);

    render_header(frame, chunks[0]);
    render_content(frame, app, chunks[1]);
    render_footer(frame, app, chunks[2]);
}

fn render_header(frame: &mut Frame, area: Rect) {
    let title = Paragraph::new(" skillpkg - Skill Package Manager ")
        .style(Style::default().fg(Color::Cyan).bold())
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Cyan))
        );
    frame.render_widget(title, area);
}

fn render_content(frame: &mut Frame, app: &App, area: Rect) {
    match &app.screen {
        Screen::MainMenu => main_menu::render(frame, app, area),
        Screen::Browse => browse::render(frame, app, area),
        Screen::Installed => installed::render(frame, app, area),
        Screen::PackageDetail(name) => package_detail::render(frame, app, area, name),
        Screen::VersionSelect(name) => version_select::render(frame, app, area, name),
        Screen::Loading => render_loading(frame, app, area),
        Screen::Confirm(action) => confirm::render(frame, app, area, action),
    }
}

fn render_footer(frame: &mut Frame, app: &App, area: Rect) {
    let help_text = match &app.screen {
        Screen::MainMenu => "[↑↓/jk] Navigate  [Enter] Select  [q/Ctrl+C] Quit",
        Screen::Browse if app.is_search_active(SearchScope::Browse) => {
            "[Type] Search  [Enter] Apply  [Esc] Clear"
        }
        Screen::Browse => {
            "[↑↓] Navigate  [Enter] Details  [i] Install  [/] Search  [q] Back  [Ctrl+C] Quit"
        }
        Screen::Installed if app.is_search_active(SearchScope::Installed) => {
            "[Type] Search  [Enter] Apply  [Esc] Clear"
        }
        Screen::Installed => {
            "[↑↓] Navigate  [Enter] Details  [u] Update  [d] Uninstall  [/] Search  [q] Back"
        }
        Screen::PackageDetail(_) => "[i] Install  [v] Versions  [q] Back",
        Screen::VersionSelect(_) => "[↑↓] Navigate  [Enter] Switch  [q] Back",
        Screen::Loading => "[q/Esc] Cancel  [Ctrl+C] Quit",
        Screen::Confirm(_) => "[y/Enter] Confirm  [n/q] Cancel",
    };

    let mut footer_text = help_text.to_string();

    // Show status or error message
    if let Some(err) = &app.error_message {
        footer_text = format!("Error: {}", err);
    } else if let Some(status) = &app.status_message {
        footer_text = status.clone();
    }

    let style = if app.error_message.is_some() {
        Style::default().fg(Color::Red)
    } else if app.status_message.is_some() {
        Style::default().fg(Color::Green)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    let footer = Paragraph::new(footer_text)
        .style(style)
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL));

    frame.render_widget(footer, area);
}

fn render_loading(frame: &mut Frame, app: &App, area: Rect) {
    let block = Block::default()
        .title(" Loading ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    if let Some(ref loading) = app.loading_state {
        // Calculate centered area for content
        let content_area = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Percentage(35),
                Constraint::Length(3),  // Message
                Constraint::Length(3),  // Progress bar
                Constraint::Length(2),  // Percentage
                Constraint::Min(0),
            ])
            .split(inner);

        // Spinner + Message
        let message = format!("{} {}", loading.spinner(), loading.message);
        let msg_paragraph = Paragraph::new(message)
            .style(Style::default().fg(Color::Yellow).bold())
            .alignment(Alignment::Center);
        frame.render_widget(msg_paragraph, content_area[1]);

        // Progress bar
        let progress_area = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(20),
                Constraint::Percentage(60),
                Constraint::Percentage(20),
            ])
            .split(content_area[2])[1];

        let progress = Gauge::default()
            .block(Block::default())
            .gauge_style(
                Style::default()
                    .fg(Color::Cyan)
                    .bg(Color::DarkGray)
            )
            .percent((loading.progress * 100.0) as u16)
            .label("");
        frame.render_widget(progress, progress_area);

        // Percentage text
        let percent_text = format!("{:.0}%", loading.progress * 100.0);
        let percent_paragraph = Paragraph::new(percent_text)
            .style(Style::default().fg(Color::DarkGray))
            .alignment(Alignment::Center);
        frame.render_widget(percent_paragraph, content_area[3]);
    }
}

/// Helper to create a centered popup area
pub fn centered_rect(percent_x: u16, percent_y: u16, area: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(area);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}
