use ratatui::prelude::*;
use ratatui::widgets::*;

use crate::app::App;

pub fn render(frame: &mut Frame, app: &App, area: Rect, name: &str) {
    let block = Block::default()
        .title(format!(" {}: Select Version ", name))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::White));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    if app.loading {
        let loading = Paragraph::new("Fetching commit history...")
            .style(Style::default().fg(Color::Yellow))
            .alignment(Alignment::Center);
        frame.render_widget(loading, inner);
        return;
    }

    if app.commits.is_empty() {
        let empty = Paragraph::new("No commits found")
            .style(Style::default().fg(Color::DarkGray))
            .alignment(Alignment::Center);
        frame.render_widget(empty, inner);
        return;
    }

    let current_commit = app.get_installed_commit(name);

    let items: Vec<ListItem> = app
        .commits
        .iter()
        .enumerate()
        .map(|(i, commit)| {
            let is_selected = i == app.selected_index;
            let is_current = current_commit.map(|c| c.starts_with(&commit.short_hash)).unwrap_or(false);

            let (prefix, style) = if is_selected {
                ("> ", Style::default().fg(Color::Cyan).bold())
            } else {
                ("  ", Style::default().fg(Color::White))
            };

            let current_marker = if is_current {
                Span::styled(" ← current", Style::default().fg(Color::Green))
            } else {
                Span::raw("")
            };

            let date_str = commit.date.format("%Y-%m-%d").to_string();

            let line = Line::from(vec![
                Span::styled(prefix, style),
                Span::styled(&commit.short_hash, Style::default().fg(Color::Yellow)),
                Span::raw("  "),
                Span::styled(date_str, Style::default().fg(Color::DarkGray)),
                Span::raw("  "),
                Span::styled(&commit.message, style),
                current_marker,
            ]);

            ListItem::new(line)
        })
        .collect();

    let list = List::new(items);
    frame.render_widget(list, inner);
}

pub fn commit_count(app: &App) -> usize {
    app.commits.len()
}
