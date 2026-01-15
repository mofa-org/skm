use ratatui::prelude::*;
use ratatui::widgets::*;

use crate::app::{App, ConfirmAction};
use super::centered_rect;

pub fn render(frame: &mut Frame, _app: &App, area: Rect, action: &ConfirmAction) {
    // Dim background
    let dim = Block::default()
        .style(Style::default().bg(Color::Black));
    frame.render_widget(dim, area);

    // Popup
    let popup_area = centered_rect(60, 40, area);

    let (title, message) = match action {
        ConfirmAction::Install(name) => (
            " Confirm Install ",
            format!("Install package '{}'?\n\nThis will download and install all skills from this package.", name),
        ),
        ConfirmAction::Uninstall(name) => (
            " Confirm Uninstall ",
            format!("Uninstall package '{}'?\n\nThis will remove all skills from this package.", name),
        ),
        ConfirmAction::Update(name) => (
            " Confirm Update ",
            format!("Update package '{}' to latest version?", name),
        ),
        ConfirmAction::SwitchVersion { package, commit } => (
            " Confirm Version Switch ",
            format!("Switch '{}' to commit {}?\n\nThis may downgrade to an older version.", package, &commit[..7.min(commit.len())]),
        ),
    };

    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Yellow));

    let inner = block.inner(popup_area);
    frame.render_widget(Clear, popup_area);
    frame.render_widget(block, popup_area);

    let text = Paragraph::new(message)
        .style(Style::default().fg(Color::White))
        .alignment(Alignment::Center)
        .wrap(Wrap { trim: true });

    frame.render_widget(text, inner);
}
