use ratatui::{
    layout::Rect,
    style::Modifier,
    text::{Line, Span},
    Frame,
};

use super::panel::Panel;
use super::styles;
use crate::tui::App;

pub fn render(app: &App, frame: &mut Frame, area: Rect) {
    let notes = app.current_verse_notes();

    let mut lines: Vec<Line> = Vec::new();

    if let Some(notes) = notes {
        for note in notes {
            lines.push(Line::from(vec![Span::styled(
                &note.title,
                styles::emphasis().add_modifier(Modifier::BOLD),
            )]));
            lines.push(Line::from(""));

            for content_line in note.content.lines() {
                lines.push(Line::from(vec![Span::styled(content_line, styles::normal())]));
            }

            if !note.tags.is_empty() {
                lines.push(Line::from(""));
                let tag_spans: Vec<Span> = note
                    .tags
                    .iter()
                    .map(|t| Span::styled(format!("#{} ", t), styles::link()))
                    .collect();
                lines.push(Line::from(tag_spans));
            }

            lines.push(Line::from(""));
            lines.push(Line::from(vec![Span::styled("─".repeat(40), styles::muted())]));
            lines.push(Line::from(""));
        }
    } else {
        lines.push(Line::from(vec![Span::styled(
            "No notes for this verse",
            styles::muted(),
        )]));
        lines.push(Line::from(""));
        lines.push(Line::from(vec![Span::styled(
            "Add notes in notes/verses/<book>-<ch>-<vs>.md",
            styles::muted(),
        )]));
    }

    // Show Strong's notes if in word select mode
    if let Some(word) = app.current_word() {
        if let Some(strongs) = &word.strongs {
            if let Some(strongs_notes) = app.get_strongs_notes(strongs) {
                lines.push(Line::from(""));
                lines.push(Line::from(vec![Span::styled(
                    format!("─── {} ───", strongs),
                    styles::strongs(),
                )]));
                lines.push(Line::from(""));

                for note in strongs_notes {
                    lines.push(Line::from(vec![Span::styled(
                        &note.title,
                        styles::strongs().add_modifier(Modifier::BOLD),
                    )]));

                    for content_line in note.content.lines().take(10) {
                        lines.push(Line::from(vec![Span::styled(content_line, styles::normal())]));
                    }
                }
            }
        }
    }

    Panel::new("Notes [yon]")
        .content(lines)
        .wrap(true)
        .render(frame, area);
}
