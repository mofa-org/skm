use ratatui::prelude::*;
use ratatui::widgets::*;

use crate::app::{App, SearchScope};

pub fn render(frame: &mut Frame, app: &App, area: Rect) {
    let block = Block::default()
        .title(" Browse Registry ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::White));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let search_active = app.is_search_active(SearchScope::Browse);
    let query = app.search_query(SearchScope::Browse);
    let show_search = search_active || !query.is_empty();

    let list_area = if show_search {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(1), Constraint::Min(0)])
            .split(inner);

        let cursor = if search_active { "_" } else { "" };
        let search_text = format!("/{}{}", query, cursor);
        let search_style = if search_active {
            Style::default().fg(Color::Yellow).bold()
        } else {
            Style::default().fg(Color::DarkGray)
        };
        let search = Paragraph::new(search_text).style(search_style);
        frame.render_widget(search, chunks[0]);

        chunks[1]
    } else {
        inner
    };

    let packages = app.filtered_registry_packages();
    if packages.is_empty() {
        let empty_text = if app.registry_packages.is_empty() {
            "No packages found".to_string()
        } else if query.is_empty() {
            "No matches".to_string()
        } else {
            format!("No matches for \"{}\"", query)
        };
        let empty = Paragraph::new(empty_text)
            .style(Style::default().fg(Color::DarkGray))
            .alignment(Alignment::Center);
        frame.render_widget(empty, list_area);
        return;
    }

    let items: Vec<ListItem> = packages
        .iter()
        .enumerate()
        .map(|(i, pkg)| {
            let pkg = *pkg;
            let is_selected = i == app.selected_index;
            let is_installed = app.is_package_installed(&pkg.name);

            let (prefix, name_style) = if is_selected {
                ("> ", Style::default().fg(Color::Cyan).bold())
            } else {
                ("  ", Style::default().fg(Color::White))
            };

            let status = if is_installed {
                Span::styled(" ✓ installed", Style::default().fg(Color::Green))
            } else {
                Span::raw("")
            };

            let line = Line::from(vec![
                Span::styled(prefix, name_style),
                Span::styled(&pkg.name, name_style),
                status,
            ]);

            let desc_line = Line::from(vec![
                Span::raw("    "),
                Span::styled(&pkg.description, Style::default().fg(Color::DarkGray)),
            ]);

            ListItem::new(vec![line, desc_line])
        })
        .collect();

    let list = List::new(items);
    frame.render_widget(list, list_area);
}

pub fn package_count(app: &App) -> usize {
    app.filtered_registry_packages().len()
}
