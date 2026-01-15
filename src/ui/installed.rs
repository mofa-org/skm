use ratatui::prelude::*;
use ratatui::widgets::*;

use crate::app::App;

pub fn render(frame: &mut Frame, app: &App, area: Rect) {
    let block = Block::default()
        .title(" Installed Packages ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::White));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    if app.local_state.packages.is_empty() {
        let empty = Paragraph::new("No packages installed\n\nPress 'q' to go back and browse the registry")
            .style(Style::default().fg(Color::DarkGray))
            .alignment(Alignment::Center);
        frame.render_widget(empty, inner);
        return;
    }

    let packages: Vec<_> = app.local_state.packages.iter().collect();

    let items: Vec<ListItem> = packages
        .iter()
        .enumerate()
        .map(|(i, (name, info))| {
            let is_selected = i == app.selected_index;

            let (prefix, name_style) = if is_selected {
                ("> ", Style::default().fg(Color::Cyan).bold())
            } else {
                ("  ", Style::default().fg(Color::White))
            };

            let short_commit: String = info.commit.chars().take(7).collect();

            let line = Line::from(vec![
                Span::styled(prefix, name_style),
                Span::styled(*name, name_style),
                Span::styled(format!("  {}", short_commit), Style::default().fg(Color::DarkGray)),
            ]);

            let skills_count = info.skills.len();
            let desc_line = Line::from(vec![
                Span::raw("    "),
                Span::styled(
                    format!("{} skills installed", skills_count),
                    Style::default().fg(Color::DarkGray),
                ),
            ]);

            ListItem::new(vec![line, desc_line])
        })
        .collect();

    let list = List::new(items);
    frame.render_widget(list, inner);
}

pub fn package_count(app: &App) -> usize {
    app.local_state.packages.len()
}
