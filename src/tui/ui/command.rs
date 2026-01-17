use ratatui::{
    layout::{Alignment, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
    Frame,
};

use crate::tui::{App, Mode};

pub fn render(app: &App, frame: &mut Frame, area: Rect) {
    let content = match app.mode {
        Mode::Command => {
            Line::from(vec![
                Span::styled(":", Style::default().fg(Color::Yellow)),
                Span::styled(&app.command_input, Style::default().fg(Color::White)),
                Span::styled("█", Style::default().fg(Color::White)), // Cursor
            ])
        }
        Mode::Search => {
            Line::from(vec![
                Span::styled("/", Style::default().fg(Color::Yellow)),
                Span::styled(&app.search_query, Style::default().fg(Color::White)),
                Span::styled("█", Style::default().fg(Color::White)), // Cursor
            ])
        }
        Mode::Download => {
            Line::from(vec![
                Span::styled(
                    " DOWNLOAD ",
                    Style::default().fg(Color::Black).bg(Color::Magenta),
                ),
                Span::raw(" "),
                Span::styled(
                    "[j/k] navigate  [Space] toggle  [Enter] download  [a] all  [d] download all  [Esc] close",
                    Style::default().fg(Color::DarkGray),
                ),
            ])
        }
        Mode::BookList => {
            Line::from(vec![
                Span::styled(
                    " BOOKS ",
                    Style::default().fg(Color::Black).bg(Color::Cyan),
                ),
                Span::raw(" "),
                Span::styled(
                    "[j/k] navigate  [Enter] select  [Tab/Esc] close",
                    Style::default().fg(Color::DarkGray),
                ),
            ])
        }
        Mode::Visual => {
            Line::from(vec![
                Span::styled(
                    " VISUAL ",
                    Style::default().fg(Color::Black).bg(Color::Magenta),
                ),
                Span::raw(" "),
                Span::styled(
                    "[j/k] extend  [y] yank  [Esc] cancel",
                    Style::default().fg(Color::DarkGray),
                ),
            ])
        }
        Mode::Normal | Mode::WordSelect => {
            let mode_str = match app.mode {
                Mode::Normal => "NORMAL",
                Mode::WordSelect => "WORD",
                _ => "",
            };

            // Show pending keys if any
            let pending = app.pending_keys();
            let pending_display = if pending.is_empty() {
                String::new()
            } else {
                format!(" {}", pending)
            };

            // Build display mode indicator
            let mode_indicator = if !app.show_translation {
                "HEB".to_string()
            } else if app.show_gloss {
                if app.show_original {
                    "GLO+IL".to_string() // Gloss with interlinear
                } else {
                    "GLO".to_string() // Gloss only
                }
            } else if app.show_original {
                "SEN+IL".to_string() // Sentence with interlinear
            } else {
                "SEN".to_string() // Sentence only (default Bible reading)
            };

            // Translation version indicator
            let version = &app.translation_version;
            let version_count = app.available_versions().len();
            let version_display = if version_count > 1 {
                format!("{} [1/{}]", version, version_count)
            } else {
                version.clone()
            };

            let mut spans = vec![
                Span::styled(
                    format!(" {} ", mode_str),
                    Style::default().fg(Color::Black).bg(Color::Cyan),
                ),
            ];

            // Show pending keys in yellow if any
            if !pending_display.is_empty() {
                spans.push(Span::styled(
                    pending_display,
                    Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
                ));
            }

            spans.extend([
                Span::raw(" "),
                Span::styled(
                    format!("[{}]", mode_indicator),
                    Style::default().fg(Color::Green),
                ),
                Span::raw(" "),
                Span::styled(
                    version_display,
                    Style::default().fg(Color::Yellow),
                ),
                Span::raw(" "),
            ]);

            // Current reference
            if let Some(reference) = app.current_reference() {
                spans.push(Span::styled(
                    reference.to_string(),
                    Style::default().fg(Color::White),
                ));
            }

            // Selected word indicator in word select mode
            if app.mode == Mode::WordSelect {
                if let Some(word) = app.current_word() {
                    spans.push(Span::raw(" "));
                    spans.push(Span::styled(
                        format!("«{}»", word.text),
                        Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
                    ));
                    if let Some(ref strongs) = word.strongs {
                        spans.push(Span::styled(
                            format!(" {}", strongs),
                            Style::default().fg(Color::Green),
                        ));
                    }
                }
            }

            // Search results indicator
            if !app.search_results.is_empty() {
                spans.push(Span::raw(" "));
                spans.push(Span::styled(
                    format!(
                        "[{}/{}]",
                        app.search_index + 1,
                        app.search_results.len()
                    ),
                    Style::default().fg(Color::Yellow),
                ));
            }

            // Concordance indicator
            if app.show_concordance {
                if let Some(ref word) = app.concordance_word {
                    let count = app.concordance_results().map(|r| r.len()).unwrap_or(0);
                    spans.push(Span::raw(" "));
                    spans.push(Span::styled(
                        format!("concordance: {} ({} refs)", word, count),
                        Style::default().fg(Color::Magenta),
                    ));
                }
            }

            // Notes indicator
            if app.current_verse_has_notes() {
                spans.push(Span::raw(" "));
                spans.push(Span::styled(
                    "[notes]",
                    Style::default().fg(Color::Yellow),
                ));
            }

            // Help hint on the right
            spans.push(Span::raw("  "));
            let help_text = if app.mode == Mode::WordSelect {
                "w/b=word *=concordance :morph v=exit"
            } else {
                "[t/]t=trans [o/]o=orig [g/]g=gloss"
            };
            spans.push(Span::styled(help_text, Style::default().fg(Color::DarkGray)));

            Line::from(spans)
        }
    };

    // Right-align status bar for Hebrew-only mode (RTL)
    let is_rtl = !app.show_translation;
    let alignment = if is_rtl {
        Alignment::Right
    } else {
        Alignment::Left
    };

    let paragraph = Paragraph::new(content).alignment(alignment);
    frame.render_widget(paragraph, area);
}
