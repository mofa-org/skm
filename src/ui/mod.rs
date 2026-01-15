pub mod main_menu;
pub mod browse;
pub mod installed;
mod package_detail;
pub mod version_select;
mod confirm;

use ratatui::prelude::*;
use ratatui::widgets::*;

use crate::app::{App, Screen};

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
    let title = Paragraph::new(" SKM - Skill Manager ")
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
        Screen::Installing(name) => render_installing(frame, area, name),
        Screen::Confirm(action) => confirm::render(frame, app, area, action),
    }
}

fn render_footer(frame: &mut Frame, app: &App, area: Rect) {
    let help_text = match &app.screen {
        Screen::MainMenu => "[↑↓] Navigate  [Enter] Select  [q] Quit",
        Screen::Browse => "[↑↓] Navigate  [Enter] Details  [i] Install  [/] Search  [q] Back",
        Screen::Installed => "[↑↓] Navigate  [Enter] Details  [u] Update  [d] Uninstall  [q] Back",
        Screen::PackageDetail(_) => "[i] Install  [v] Versions  [q] Back",
        Screen::VersionSelect(_) => "[↑↓] Navigate  [Enter] Switch  [q] Back",
        Screen::Installing(_) => "Installing...",
        Screen::Confirm(_) => "[y] Confirm  [n] Cancel",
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

fn render_installing(frame: &mut Frame, area: Rect, name: &str) {
    let text = format!("Installing {}...", name);
    let paragraph = Paragraph::new(text)
        .style(Style::default().fg(Color::Yellow))
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .title(" Installing ")
                .borders(Borders::ALL)
        );
    frame.render_widget(paragraph, area);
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
