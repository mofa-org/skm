use ratatui::prelude::*;
use ratatui::widgets::*;

use crate::app::App;

pub fn render(frame: &mut Frame, app: &App, area: Rect, name: &str) {
    let block = Block::default()
        .title(format!(" {} ", name))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::White));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    // Find package info
    let manifest = app.registry_packages.iter().find(|p| p.name == name);
    let installed = app.local_state.packages.get(name);

    let mut lines = Vec::new();

    if let Some(pkg) = manifest {
        lines.push(Line::from(""));
        lines.push(Line::from(vec![
            Span::styled("  Description: ", Style::default().fg(Color::Cyan)),
            Span::raw(&pkg.description),
        ]));
        lines.push(Line::from(""));
        lines.push(Line::from(vec![
            Span::styled("  Source:      ", Style::default().fg(Color::Cyan)),
            Span::styled(&pkg.source, Style::default().fg(Color::Blue)),
        ]));
        lines.push(Line::from(""));
        lines.push(Line::from(vec![
            Span::styled("  Auto Prefix: ", Style::default().fg(Color::Cyan)),
            Span::raw(if pkg.auto_prefix { "Yes" } else { "No" }),
        ]));
    }

    lines.push(Line::from(""));

    if let Some(info) = installed {
        lines.push(Line::from(vec![
            Span::styled("  Status:      ", Style::default().fg(Color::Cyan)),
            Span::styled("Installed ✓", Style::default().fg(Color::Green)),
        ]));
        lines.push(Line::from(""));
        lines.push(Line::from(vec![
            Span::styled("  Commit:      ", Style::default().fg(Color::Cyan)),
            Span::raw(&info.commit[..7.min(info.commit.len())]),
        ]));
        lines.push(Line::from(""));
        lines.push(Line::from(vec![
            Span::styled("  Installed:   ", Style::default().fg(Color::Cyan)),
            Span::raw(info.installed_at.format("%Y-%m-%d %H:%M").to_string()),
        ]));
        lines.push(Line::from(""));
        lines.push(Line::from(vec![
            Span::styled("  Skills:", Style::default().fg(Color::Cyan)),
        ]));
        for skill in &info.skills {
            lines.push(Line::from(vec![
                Span::raw("    • "),
                Span::styled(skill, Style::default().fg(Color::White)),
            ]));
        }
    } else {
        lines.push(Line::from(vec![
            Span::styled("  Status:      ", Style::default().fg(Color::Cyan)),
            Span::styled("Not installed", Style::default().fg(Color::DarkGray)),
        ]));
    }

    let paragraph = Paragraph::new(lines);
    frame.render_widget(paragraph, inner);
}
