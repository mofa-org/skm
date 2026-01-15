use ratatui::prelude::*;
use ratatui::widgets::*;

use crate::app::App;

pub fn render(frame: &mut Frame, app: &App, area: Rect) {
    let block = Block::default()
        .title(" Browse Registry ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::White));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    if app.loading {
        let loading = Paragraph::new("Loading packages...")
            .style(Style::default().fg(Color::Yellow))
            .alignment(Alignment::Center);
        frame.render_widget(loading, inner);
        return;
    }

    if app.registry_packages.is_empty() {
        let empty = Paragraph::new("No packages found")
            .style(Style::default().fg(Color::DarkGray))
            .alignment(Alignment::Center);
        frame.render_widget(empty, inner);
        return;
    }

    let items: Vec<ListItem> = app
        .registry_packages
        .iter()
        .enumerate()
        .map(|(i, pkg)| {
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
    frame.render_widget(list, inner);
}

pub fn package_count(app: &App) -> usize {
    app.registry_packages.len()
}
