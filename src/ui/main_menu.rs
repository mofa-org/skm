use ratatui::prelude::*;
use ratatui::widgets::*;

use crate::app::App;

const MENU_ITEMS: &[(&str, &str)] = &[
    ("Browse Registry", "Browse and install skills from registry"),
    ("Installed", "Manage installed skill packages"),
    ("Quit", "Exit skillpkg"),
];

pub fn render(frame: &mut Frame, app: &App, area: Rect) {
    let block = Block::default()
        .title(" Main Menu ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::White));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    // Center the menu
    let menu_height = MENU_ITEMS.len() as u16 * 2 + 2;
    let menu_area = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length((inner.height.saturating_sub(menu_height)) / 2),
            Constraint::Min(menu_height),
            Constraint::Length((inner.height.saturating_sub(menu_height)) / 2),
        ])
        .split(inner)[1];

    let items: Vec<ListItem> = MENU_ITEMS
        .iter()
        .enumerate()
        .map(|(i, (title, desc))| {
            let is_selected = i == app.selected_index;

            let (prefix, style) = if is_selected {
                ("> ", Style::default().fg(Color::Cyan).bold())
            } else {
                ("  ", Style::default().fg(Color::White))
            };

            let content = Line::from(vec![
                Span::styled(prefix, style),
                Span::styled(*title, style),
                Span::styled(
                    format!("  - {}", desc),
                    Style::default().fg(Color::DarkGray),
                ),
            ]);

            ListItem::new(content)
        })
        .collect();

    let list = List::new(items).highlight_style(Style::default().add_modifier(Modifier::BOLD));

    frame.render_widget(list, menu_area);
}

pub fn menu_item_count() -> usize {
    MENU_ITEMS.len()
}
