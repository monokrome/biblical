use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
    Frame,
};

use crate::tui::App;

/// Render study notes as a popup near the current verse
pub fn render_popup(app: &App, frame: &mut Frame, area: Rect) {
    let notes = match app.current_study_notes() {
        Some(n) => n,
        None => return, // No notes to display
    };

    let mut lines: Vec<Line> = Vec::new();

    for note in notes {
        // Try to parse the note to separate the reference phrase from the explanation
        // Format is often: "phrase…: explanation" or "phrase: Heb. explanation"
        if let Some(colon_pos) = note.content.find(':') {
            let (phrase, explanation) = note.content.split_at(colon_pos);
            let explanation = explanation.trim_start_matches(':').trim();

            lines.push(Line::from(vec![
                Span::styled(
                    format!("\"{}\" ", phrase.trim()),
                    Style::default()
                        .fg(Color::Cyan)
                        .add_modifier(Modifier::ITALIC),
                ),
                Span::styled("→ ", Style::default().fg(Color::DarkGray)),
                Span::styled(explanation, Style::default().fg(Color::White)),
            ]));
        } else {
            lines.push(Line::from(vec![
                Span::styled(&note.content, Style::default().fg(Color::White)),
            ]));
        }
    }

    // Calculate popup height based on content (max 5 lines)
    let height = (lines.len() as u16 + 2).min(7);

    // Position popup near the current verse
    // Verse is at line (verse_index + 2 - scroll_offset) within the area
    let header_lines = 2u16;
    let verse_screen_line = (app.verse_index as u16 + header_lines).saturating_sub(app.scroll_offset as u16);

    // Place popup just below the verse, but keep it within bounds
    let popup_y = (area.y + verse_screen_line + 1).min(area.y + area.height - height);

    // Make popup narrower and position it with some left margin
    let popup_width = (area.width * 3 / 4).min(80);
    let popup_x = area.x + 4;

    let popup_area = Rect::new(popup_x, popup_y, popup_width, height);

    // Clear the area and draw the popup
    frame.render_widget(Clear, popup_area);

    let paragraph = Paragraph::new(lines)
        .block(
            Block::default()
                .title("Study Note")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Yellow)),
        )
        .wrap(Wrap { trim: false });

    frame.render_widget(paragraph, popup_area);
}

/// Render study notes as a side panel
pub fn render_panel(app: &App, frame: &mut Frame, area: Rect) {
    let notes = app.current_study_notes();

    let mut lines: Vec<Line> = Vec::new();

    if let Some(notes) = notes {
        for (i, note) in notes.iter().enumerate() {
            if i > 0 {
                // Separator between notes
                lines.push(Line::from(vec![Span::styled(
                    "─".repeat(30),
                    Style::default().fg(Color::DarkGray),
                )]));
                lines.push(Line::from(""));
            }

            // Note type header
            let type_label = match note.note_type.as_str() {
                "study" => "Study Note",
                "translation" => "Translation Note",
                "alternative" => "Alternative Reading",
                _ => "Note",
            };

            lines.push(Line::from(vec![Span::styled(
                type_label,
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            )]));
            lines.push(Line::from(""));

            // Note content (wrap long lines)
            for content_line in note.content.lines() {
                lines.push(Line::from(vec![Span::styled(
                    content_line,
                    Style::default().fg(Color::White),
                )]));
            }
            lines.push(Line::from(""));
        }
    } else {
        lines.push(Line::from(vec![Span::styled(
            "No study notes for this verse",
            Style::default().fg(Color::DarkGray),
        )]));
    }

    let paragraph = Paragraph::new(lines)
        .block(
            Block::default()
                .title("Study Notes [yop] (yoP=popup)")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Yellow)),
        )
        .wrap(Wrap { trim: false });

    frame.render_widget(paragraph, area);
}
