use ratatui::{
    layout::{Alignment, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Paragraph, Wrap},
    Frame,
};

use crate::parse::StudyNote;
use crate::tui::{App, Mode};

/// Apply alternate readings from study notes to verse text
/// Notes format: "phrase…: Heb. alternate" or "phrase: alternate"
fn apply_alternate_readings(text: &str, notes: &[StudyNote]) -> String {
    let mut result = text.to_string();

    for note in notes {
        // Parse note: find the phrase before ":" and the alternate after
        if let Some(colon_pos) = note.content.find(':') {
            let phrase = note.content[..colon_pos].trim();
            let alternate = note.content[colon_pos + 1..].trim();

            // Clean up the phrase (remove ellipsis markers like "…")
            let clean_phrase = phrase
                .trim_end_matches('…')
                .trim_end_matches("...")
                .trim();

            // Try to find and replace the phrase in the text (case-insensitive)
            if !clean_phrase.is_empty() && clean_phrase.len() > 2 {
                // Find the phrase in the text
                if let Some(pos) = result.to_lowercase().find(&clean_phrase.to_lowercase()) {
                    // Find the end of the phrase in the original text
                    // Look for the next punctuation or end of similar words
                    let phrase_end = find_phrase_end(&result, pos, clean_phrase.len());

                    // Replace with the alternate, keeping brackets to show it's alternate
                    let replacement = format!("[{}]", alternate);
                    result = format!(
                        "{}{}{}",
                        &result[..pos],
                        replacement,
                        &result[phrase_end..]
                    );
                }
            }
        }
    }

    result
}

/// Find where a phrase ends in text, handling partial matches
fn find_phrase_end(text: &str, start: usize, min_len: usize) -> usize {
    let remaining = &text[start..];
    let mut end = min_len;

    // Extend to word boundary
    for (i, c) in remaining.char_indices().skip(min_len) {
        if c.is_whitespace() || c == ',' || c == '.' || c == ';' || c == ':' {
            end = i;
            break;
        }
        end = i + c.len_utf8();
    }

    start + end
}

pub fn render(app: &mut App, frame: &mut Frame, area: Rect) {
    // Update visible height for auto-scrolling
    app.visible_height = area.height as usize;
    let Some(book) = app.current_book() else {
        render_empty(frame, area);
        return;
    };

    let Some(chapter) = book.chapters.get(app.chapter_index) else {
        render_empty(frame, area);
        return;
    };

    let mut lines: Vec<Line> = Vec::new();

    // Chapter heading
    lines.push(Line::from(vec![Span::styled(
        format!("{} {}", book.title, chapter.number),
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD),
    )]));
    lines.push(Line::from(""));

    // Verses
    for (verse_idx, verse) in chapter.verses.iter().enumerate() {
        let is_current_verse = verse_idx == app.verse_index;
        let verse_num = verse.reference.verse;

        // Check if this verse has study notes (alternate readings)
        let has_study_notes = app
            .get_tagged_verse(chapter.number, verse_num)
            .map(|tv| !tv.notes.is_empty())
            .unwrap_or(false);

        let mut spans: Vec<Span> = Vec::new();

        // Verse number - add marker if has study notes
        let verse_num_style = if is_current_verse {
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().add_modifier(Modifier::DIM)
        };

        if has_study_notes {
            // Show asterisk marker for verses with alternate readings
            spans.push(Span::styled(
                format!("{}* ", verse.reference.verse),
                if is_current_verse {
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(Color::Yellow)
                },
            ));
        } else {
            spans.push(Span::styled(
                format!("{} ", verse.reference.verse),
                verse_num_style,
            ));
        }

        // Words
        let chapter_num = chapter.number;

        // Display modes:
        // - !show_translation = Hebrew only (RTL)
        // - show_translation && !show_gloss = Sentence translation
        // - show_translation && show_gloss = Word-by-word gloss
        // - show_original adds interlinear Hebrew below (when translation is on)

        if !app.show_translation {
            // Hebrew-only mode (RTL): display words in reversed order
            let word_count = verse.words.len();
            for (rev_idx, word) in verse.words.iter().rev().enumerate() {
                let word_idx = word_count - 1 - rev_idx;
                let is_selected =
                    is_current_verse && app.mode == Mode::WordSelect && word_idx == app.word_index;

                let word_style = if is_selected {
                    Style::default()
                        .bg(Color::Cyan)
                        .fg(Color::Black)
                        .add_modifier(Modifier::BOLD)
                } else if is_current_verse {
                    Style::default().add_modifier(Modifier::BOLD)
                } else {
                    Style::default()
                };

                spans.push(Span::styled(word.text.clone(), word_style));

                if app.show_strongs {
                    if let Some(ref strongs) = word.strongs {
                        spans.push(Span::styled(
                            format!("[{}]", strongs),
                            Style::default().add_modifier(Modifier::DIM),
                        ));
                    }
                }

                spans.push(Span::raw(" "));
            }
        } else if app.show_strongs {
            // Strong's enabled - check gloss toggle first
            if app.show_gloss {
                // Word-by-word glosses with Strong's from Hebrew words
                for (word_idx, word) in verse.words.iter().enumerate() {
                    let is_selected =
                        is_current_verse && app.mode == Mode::WordSelect && word_idx == app.word_index;

                    let word_style = if is_selected {
                        Style::default()
                            .bg(Color::Cyan)
                            .fg(Color::Black)
                            .add_modifier(Modifier::BOLD)
                    } else if is_current_verse {
                        Style::default().add_modifier(Modifier::BOLD)
                    } else {
                        Style::default()
                    };

                    let gloss_text = app
                        .get_gloss(chapter_num, verse_num, word_idx)
                        .map(|g| g.gloss.clone())
                        .unwrap_or_else(|| word.text.clone());
                    spans.push(Span::styled(gloss_text, word_style));

                    if let Some(ref strongs) = word.strongs {
                        spans.push(Span::styled(
                            format!("[{}]", strongs),
                            Style::default().fg(Color::Magenta),
                        ));
                    }

                    spans.push(Span::raw(" "));
                }
            } else if let Some(tagged_verse) = app.get_tagged_verse(chapter_num, verse_num) {
                // KJV sentence with per-word Strong's numbers
                let text_style = if is_current_verse {
                    Style::default().add_modifier(Modifier::BOLD)
                } else {
                    Style::default()
                };

                for tagged_word in &tagged_verse.words {
                    spans.push(Span::styled(&tagged_word.text, text_style));

                    // Show Strong's numbers
                    for strongs in &tagged_word.strongs {
                        spans.push(Span::styled(
                            format!("[{}]", strongs),
                            Style::default().fg(Color::Magenta),
                        ));
                    }

                    spans.push(Span::raw(" "));
                }
            } else {
                // Strong's on but no tagged data - show sentence without Strong's
                let text_style = if is_current_verse {
                    Style::default().add_modifier(Modifier::BOLD)
                } else {
                    Style::default()
                };

                if let Some(translation) = app.get_verse_translation(chapter_num, verse_num) {
                    spans.push(Span::styled(translation, text_style));
                } else {
                    // Final fallback
                    for word in &verse.words {
                        spans.push(Span::styled(word.text.clone(), text_style));
                        spans.push(Span::raw(" "));
                    }
                }
            }
        } else if app.show_gloss {
            // Gloss mode without Strong's
            for (word_idx, word) in verse.words.iter().enumerate() {
                let is_selected =
                    is_current_verse && app.mode == Mode::WordSelect && word_idx == app.word_index;

                let word_style = if is_selected {
                    Style::default()
                        .bg(Color::Cyan)
                        .fg(Color::Black)
                        .add_modifier(Modifier::BOLD)
                } else if is_current_verse {
                    Style::default().add_modifier(Modifier::BOLD)
                } else {
                    Style::default()
                };

                let gloss_text = app
                    .get_gloss(chapter_num, verse_num, word_idx)
                    .map(|g| g.gloss.clone())
                    .unwrap_or_else(|| word.text.clone());
                spans.push(Span::styled(gloss_text, word_style));
                spans.push(Span::raw(" "));
            }
        } else {
            // Sentence translation mode
            let base_style = if is_current_verse {
                Style::default().add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };

            if let Some(translation) = app.get_verse_translation(chapter_num, verse_num) {
                // Check if we should swap in alternate readings
                if app.show_alternate_inline && is_current_verse {
                    if let Some(tagged_verse) = app.get_tagged_verse(chapter_num, verse_num) {
                        if !tagged_verse.notes.is_empty() {
                            // Apply alternate readings to the text
                            let modified = apply_alternate_readings(translation, &tagged_verse.notes);
                            spans.push(Span::styled(
                                modified,
                                base_style.fg(Color::Yellow),
                            ));
                        } else {
                            spans.push(Span::styled(translation, base_style));
                        }
                    } else {
                        spans.push(Span::styled(translation, base_style));
                    }
                } else {
                    spans.push(Span::styled(translation, base_style));
                }
            } else {
                // Fallback to word-by-word gloss if no sentence translation available
                for (word_idx, word) in verse.words.iter().enumerate() {
                    let gloss_text = app
                        .get_gloss(chapter_num, verse_num, word_idx)
                        .map(|g| g.gloss.clone())
                        .unwrap_or_else(|| word.text.clone());
                    spans.push(Span::styled(gloss_text, base_style));
                    spans.push(Span::raw(" "));
                }
            }
        }

        lines.push(Line::from(spans));

        // Interlinear mode: show Hebrew below when both translation and original are enabled
        if app.show_translation && app.show_original && is_current_verse {
            let mut hebrew_spans: Vec<Span> = Vec::new();
            hebrew_spans.push(Span::raw("   ")); // Indent to align with verse content

            // Display Hebrew words in RTL order (reversed)
            for word in verse.words.iter().rev() {
                hebrew_spans.push(Span::styled(
                    &word.text,
                    Style::default()
                        .fg(Color::Cyan)
                        .add_modifier(Modifier::ITALIC),
                ));
                hebrew_spans.push(Span::raw(" "));
            }

            lines.push(Line::from(hebrew_spans));
        }
    }

    let title = app
        .current_reference()
        .map(|r| r.to_string())
        .unwrap_or_else(|| "Reader".to_string());

    // Right-align for Hebrew-only mode (RTL)
    let is_rtl = !app.show_translation;
    let alignment = if is_rtl {
        Alignment::Right
    } else {
        Alignment::Left
    };

    let block = if is_rtl {
        Block::default()
            .title(title)
            .title_alignment(Alignment::Right)
    } else {
        Block::default().title(title)
    };

    let paragraph = Paragraph::new(lines)
        .block(block)
        .wrap(Wrap { trim: false })
        .scroll((app.scroll_offset as u16, 0))
        .alignment(alignment);

    frame.render_widget(paragraph, area);
}

fn render_empty(frame: &mut Frame, area: Rect) {
    let paragraph = Paragraph::new("No text loaded. Run 'biblical download all' first.")
        .block(Block::default().title("Reader"))
        .style(Style::default().add_modifier(Modifier::DIM));

    frame.render_widget(paragraph, area);
}
