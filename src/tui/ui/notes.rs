use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Paragraph, Wrap},
    Frame,
};

use crate::tui::App;

pub fn render(app: &App, frame: &mut Frame, area: Rect) {
    let notes = app.current_verse_notes();

    let mut lines: Vec<Line> = Vec::new();

    if let Some(notes) = notes {
        for note in notes {
            // Title
            lines.push(Line::from(vec![Span::styled(
                &note.title,
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            )]));
            lines.push(Line::from(""));

            // Content (wrap long lines)
            for content_line in note.content.lines() {
                lines.push(Line::from(vec![Span::styled(
                    content_line,
                    Style::default().fg(Color::White),
                )]));
            }

            // Tags
            if !note.tags.is_empty() {
                lines.push(Line::from(""));
                let tag_spans: Vec<Span> = note
                    .tags
                    .iter()
                    .map(|t| Span::styled(format!("#{} ", t), Style::default().fg(Color::Cyan)))
                    .collect();
                lines.push(Line::from(tag_spans));
            }

            lines.push(Line::from(""));
            lines.push(Line::from(vec![Span::styled(
                "─".repeat(40),
                Style::default().fg(Color::DarkGray),
            )]));
            lines.push(Line::from(""));
        }
    } else {
        lines.push(Line::from(vec![Span::styled(
            "No notes for this verse",
            Style::default().fg(Color::DarkGray),
        )]));
        lines.push(Line::from(""));
        lines.push(Line::from(vec![Span::styled(
            "Add notes in notes/verses/<book>-<ch>-<vs>.md",
            Style::default().fg(Color::DarkGray),
        )]));
    }

    // Also show Strong's notes if in word select mode
    if let Some(word) = app.current_word() {
        if let Some(strongs) = &word.strongs {
            if let Some(strongs_notes) = app.get_strongs_notes(strongs) {
                lines.push(Line::from(""));
                lines.push(Line::from(vec![Span::styled(
                    format!("─── {} ───", strongs),
                    Style::default().fg(Color::Magenta),
                )]));
                lines.push(Line::from(""));

                for note in strongs_notes {
                    lines.push(Line::from(vec![Span::styled(
                        &note.title,
                        Style::default()
                            .fg(Color::Magenta)
                            .add_modifier(Modifier::BOLD),
                    )]));

                    for content_line in note.content.lines().take(10) {
                        lines.push(Line::from(vec![Span::styled(
                            content_line,
                            Style::default().fg(Color::White),
                        )]));
                    }
                }
            }
        }
    }

    let paragraph = Paragraph::new(lines)
        .block(Block::default().title("Notes [yon]"))
        .wrap(Wrap { trim: false });

    frame.render_widget(paragraph, area);
}
