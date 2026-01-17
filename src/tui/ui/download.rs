use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Clear, List, ListItem, Paragraph},
    Frame,
};

use crate::tui::App;

pub fn render(app: &App, frame: &mut Frame, area: Rect) {
    // Clear the area first (for overlay effect)
    frame.render_widget(Clear, area);

    // Create a centered box
    let popup_area = centered_rect(70, 80, area);

    // Main block
    let block = Block::default()
        .title(" Download Sources ")
        .title_style(
            Style::default()
                .fg(Color::Magenta)
                .add_modifier(Modifier::BOLD),
        );

    let inner = block.inner(popup_area);
    frame.render_widget(block, popup_area);

    // Split into list area and details area
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(10),   // Source list
            Constraint::Length(6), // Details
            Constraint::Length(2), // Help bar
        ])
        .split(inner);

    // Render source list
    render_source_list(app, frame, chunks[0]);

    // Render details for selected source
    render_details(app, frame, chunks[1]);

    // Render help bar
    render_help(frame, chunks[2]);
}

fn render_source_list(app: &App, frame: &mut Frame, area: Rect) {
    let items: Vec<ListItem> = app
        .download_sources
        .iter()
        .enumerate()
        .map(|(i, source)| {
            let is_selected = i == app.download_selected;

            // Status indicator
            let status = if source.downloading {
                Span::styled("↓", Style::default().fg(Color::Yellow))
            } else if source.cached {
                Span::styled("✓", Style::default().fg(Color::Green))
            } else if source.selected {
                Span::styled("●", Style::default().fg(Color::Cyan))
            } else {
                Span::styled(" ", Style::default())
            };

            // Name
            let name_style = if is_selected {
                Style::default().fg(Color::Black).bg(Color::White)
            } else if source.cached {
                Style::default().fg(Color::DarkGray)
            } else {
                Style::default().fg(Color::White)
            };

            let name = Span::styled(format!(" {:<18}", source.info.name), name_style);

            // Description (truncated)
            let desc = if source.downloading {
                "Downloading...".to_string()
            } else if let Some(ref err) = source.error {
                format!("Error: {}", err.chars().take(40).collect::<String>())
            } else {
                source.info.description.chars().take(50).collect()
            };

            let desc_style = if source.error.is_some() {
                Style::default().fg(Color::Red)
            } else if source.downloading {
                Style::default().fg(Color::Yellow)
            } else {
                Style::default().fg(Color::DarkGray)
            };

            ListItem::new(Line::from(vec![
                Span::raw(" ["),
                status,
                Span::raw("] "),
                name,
                Span::styled(desc, desc_style),
            ]))
        })
        .collect();

    let list = List::new(items).block(Block::default());

    frame.render_widget(list, area);
}

fn render_details(app: &App, frame: &mut Frame, area: Rect) {
    let block = Block::default();

    let inner = block.inner(area);
    frame.render_widget(block, area);

    if let Some(source) = app.download_sources.get(app.download_selected) {
        let lines = vec![
            Line::from(vec![
                Span::styled("Name: ", Style::default().fg(Color::DarkGray)),
                Span::styled(&source.info.name, Style::default().fg(Color::White)),
                Span::raw("  "),
                Span::styled("Format: ", Style::default().fg(Color::DarkGray)),
                Span::styled(
                    format!("{:?}", source.info.format),
                    Style::default().fg(Color::Yellow),
                ),
            ]),
            Line::from(vec![
                Span::styled("License: ", Style::default().fg(Color::DarkGray)),
                Span::styled(&source.info.license, Style::default().fg(Color::Green)),
            ]),
            Line::from(vec![
                Span::styled("URL: ", Style::default().fg(Color::DarkGray)),
                Span::styled(&source.info.url, Style::default().fg(Color::Cyan)),
            ]),
            Line::from(vec![Span::styled(
                &source.info.description,
                Style::default().fg(Color::White),
            )]),
        ];

        let paragraph = Paragraph::new(lines);
        frame.render_widget(paragraph, inner);
    }
}

fn render_help(frame: &mut Frame, area: Rect) {
    let help = Line::from(vec![
        Span::styled(" j/k", Style::default().fg(Color::Yellow)),
        Span::styled(" move  ", Style::default().fg(Color::DarkGray)),
        Span::styled("Space", Style::default().fg(Color::Yellow)),
        Span::styled(" toggle  ", Style::default().fg(Color::DarkGray)),
        Span::styled("Enter", Style::default().fg(Color::Yellow)),
        Span::styled(" download selected  ", Style::default().fg(Color::DarkGray)),
        Span::styled("a", Style::default().fg(Color::Yellow)),
        Span::styled(" select all  ", Style::default().fg(Color::DarkGray)),
        Span::styled("d", Style::default().fg(Color::Yellow)),
        Span::styled(" download all  ", Style::default().fg(Color::DarkGray)),
        Span::styled("Esc", Style::default().fg(Color::Yellow)),
        Span::styled(" close", Style::default().fg(Color::DarkGray)),
    ]);

    let paragraph = Paragraph::new(help);
    frame.render_widget(paragraph, area);
}

/// Create a centered rectangle
fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}
