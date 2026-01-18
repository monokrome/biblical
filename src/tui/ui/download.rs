use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::Modifier,
    text::{Line, Span},
    widgets::{Block, List, ListItem},
    Frame,
};

use super::panel::Panel;
use super::styles;
use crate::tui::App;

pub fn render(app: &App, frame: &mut Frame, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(10),
            Constraint::Length(6),
            Constraint::Length(3),
        ])
        .split(area);

    render_source_list(app, frame, chunks[0]);
    render_details(app, frame, chunks[1]);
    render_help(frame, chunks[2]);
}

fn render_source_list(app: &App, frame: &mut Frame, area: Rect) {
    let items: Vec<ListItem> = app
        .download_sources()
        .iter()
        .enumerate()
        .map(|(i, source)| {
            let is_selected = i == app.download_selected();
            let status = if source.cached { "✓" } else { " " };
            let status_style = if source.cached {
                styles::success()
            } else {
                styles::muted()
            };

            let line = if is_selected {
                Line::from(vec![Span::styled(
                    format!(" [{}] {}", status, source.info.name),
                    styles::selected(),
                )])
            } else {
                Line::from(vec![
                    Span::styled(format!(" [{}] ", status), status_style),
                    Span::styled(&source.info.name, styles::normal()),
                ])
            };

            ListItem::new(line)
        })
        .collect();

    let list = List::new(items).block(
        Block::default()
            .title(" Download Sources ")
            .title_style(styles::header().add_modifier(Modifier::BOLD)),
    );

    frame.render_widget(list, area);
}

fn render_details(app: &App, frame: &mut Frame, area: Rect) {
    if let Some(source) = app.download_sources().get(app.download_selected()) {
        let lines = vec![
            Line::from(vec![
                Span::styled("Format: ", styles::muted()),
                Span::styled(format!("{:?}", source.info.format), styles::link()),
            ]),
            Line::from(vec![
                Span::styled("License: ", styles::muted()),
                Span::styled(&source.info.license, styles::success()),
            ]),
            Line::from(""),
            Line::from(Span::styled(&source.info.description, styles::normal())),
        ];

        Panel::new(&format!(" {} ", source.info.name))
            .title_style(styles::normal())
            .content(lines)
            .wrap(true)
            .render(frame, area);
    }
}

fn render_help(frame: &mut Frame, area: Rect) {
    let lines = vec![
        Line::from(vec![
            Span::styled("j/k", styles::link()),
            Span::styled(" navigate  ", styles::muted()),
            Span::styled("Esc/q", styles::link()),
            Span::styled(" close", styles::muted()),
        ]),
        Line::from(""),
        Line::from(vec![Span::styled("Use CLI to download: ", styles::muted())]),
        Line::from(vec![Span::styled(
            "  ./biblical download <source>",
            styles::normal(),
        )]),
    ];

    Panel::new("")
        .content(lines)
        .wrap(false)
        .render(frame, area);
}
