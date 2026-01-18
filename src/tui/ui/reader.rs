use ratatui::{
    layout::{Alignment, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Paragraph, Wrap},
    Frame,
};

use super::styles;
use crate::model::Verse;
use crate::parse::StudyNote;
use crate::tui::{App, Mode};

pub fn render(app: &mut App, frame: &mut Frame, area: Rect) {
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
    lines.push(Line::from(Span::styled(
        format!("{} {}", book.title, chapter.number),
        styles::header(),
    )));
    lines.push(Line::from(""));

    // Render verses
    let ctx = RenderContext {
        chapter_num: chapter.number,
        current_verse_idx: app.verse_index,
        word_select_mode: app.mode == Mode::WordSelect,
        selected_word_idx: app.word_index,
        show_translation: app.show_translation,
        show_original: app.show_original,
        show_gloss: app.show_gloss,
        show_strongs: app.show_strongs,
        show_alternate_inline: app.show_alternate_inline,
    };

    for (verse_idx, verse) in chapter.verses.iter().enumerate() {
        let verse_lines = render_verse(app, verse, verse_idx, &ctx);
        lines.extend(verse_lines);
    }

    let title = app
        .current_reference()
        .map(|r| r.to_string())
        .unwrap_or_else(|| "Reader".to_string());

    let is_rtl = !app.show_translation;
    let alignment = if is_rtl { Alignment::Right } else { Alignment::Left };

    let block = if is_rtl {
        Block::default().title(title).title_alignment(Alignment::Right)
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

/// Context for rendering a verse
struct RenderContext {
    chapter_num: u16,
    current_verse_idx: usize,
    word_select_mode: bool,
    selected_word_idx: usize,
    show_translation: bool,
    show_original: bool,
    show_gloss: bool,
    show_strongs: bool,
    show_alternate_inline: bool,
}

fn render_verse(app: &App, verse: &Verse, verse_idx: usize, ctx: &RenderContext) -> Vec<Line<'static>> {
    let is_current = verse_idx == ctx.current_verse_idx;
    let verse_num = verse.reference.verse;

    let has_study_notes = app
        .get_tagged_verse(ctx.chapter_num, verse_num)
        .map(|tv| !tv.notes.is_empty())
        .unwrap_or(false);

    let mut spans = vec![render_verse_number(verse_num, is_current, has_study_notes)];

    // Render verse content based on display mode
    let content_spans = if !ctx.show_translation {
        render_hebrew_only(app, verse, verse_idx, ctx)
    } else if ctx.show_strongs {
        render_with_strongs(app, verse, verse_idx, ctx)
    } else if ctx.show_gloss {
        render_gloss_mode(app, verse, verse_idx, ctx)
    } else {
        render_sentence_mode(app, verse, verse_idx, ctx)
    };
    spans.extend(content_spans);

    let mut result = vec![Line::from(spans)];

    // Interlinear: show Hebrew below when both translation and original are enabled
    if ctx.show_translation && ctx.show_original && is_current {
        result.push(render_interlinear_hebrew(verse));
    }

    result
}

fn render_verse_number(verse_num: u16, is_current: bool, has_study_notes: bool) -> Span<'static> {
    if has_study_notes {
        let style = if is_current {
            styles::emphasis()
        } else {
            styles::warning()
        };
        Span::styled(format!("{}* ", verse_num), style)
    } else {
        let style = if is_current {
            styles::header()
        } else {
            styles::verse_number()
        };
        Span::styled(format!("{} ", verse_num), style)
    }
}

fn word_style(is_current_verse: bool, is_selected: bool) -> Style {
    if is_selected {
        styles::word_selected()
    } else if is_current_verse {
        Style::default().add_modifier(Modifier::BOLD)
    } else {
        Style::default()
    }
}

fn render_hebrew_only(_app: &App, verse: &Verse, verse_idx: usize, ctx: &RenderContext) -> Vec<Span<'static>> {
    let is_current = verse_idx == ctx.current_verse_idx;
    let word_count = verse.words.len();
    let mut spans = Vec::new();

    for (rev_idx, word) in verse.words.iter().rev().enumerate() {
        let word_idx = word_count - 1 - rev_idx;
        let is_selected = is_current && ctx.word_select_mode && word_idx == ctx.selected_word_idx;

        spans.push(Span::styled(word.text.clone(), word_style(is_current, is_selected)));

        if ctx.show_strongs {
            if let Some(ref strongs) = word.strongs {
                spans.push(Span::styled(format!("[{}]", strongs), styles::muted()));
            }
        }

        spans.push(Span::raw(" "));
    }

    spans
}

fn render_with_strongs(app: &App, verse: &Verse, verse_idx: usize, ctx: &RenderContext) -> Vec<Span<'static>> {
    let is_current = verse_idx == ctx.current_verse_idx;
    let verse_num = verse.reference.verse;

    if ctx.show_gloss {
        render_gloss_with_strongs(app, verse, verse_idx, ctx)
    } else if let Some(tagged_verse) = app.get_tagged_verse(ctx.chapter_num, verse_num) {
        render_tagged_sentence(tagged_verse, is_current)
    } else {
        render_sentence_fallback(app, verse, is_current, ctx)
    }
}

fn render_gloss_with_strongs(app: &App, verse: &Verse, verse_idx: usize, ctx: &RenderContext) -> Vec<Span<'static>> {
    let is_current = verse_idx == ctx.current_verse_idx;
    let verse_num = verse.reference.verse;
    let mut spans = Vec::new();

    for (word_idx, word) in verse.words.iter().enumerate() {
        let is_selected = is_current && ctx.word_select_mode && word_idx == ctx.selected_word_idx;

        let gloss_text = app
            .get_gloss(ctx.chapter_num, verse_num, word_idx)
            .map(|g| g.gloss.clone())
            .unwrap_or_else(|| word.text.clone());

        spans.push(Span::styled(gloss_text, word_style(is_current, is_selected)));

        if let Some(ref strongs) = word.strongs {
            spans.push(Span::styled(format!("[{}]", strongs), styles::strongs()));
        }

        spans.push(Span::raw(" "));
    }

    spans
}

fn render_tagged_sentence(tagged_verse: &crate::parse::TaggedVerse, is_current: bool) -> Vec<Span<'static>> {
    let text_style = if is_current {
        Style::default().add_modifier(Modifier::BOLD)
    } else {
        Style::default()
    };

    let mut spans = Vec::new();
    for tagged_word in &tagged_verse.words {
        spans.push(Span::styled(tagged_word.text.clone(), text_style));

        for strongs in &tagged_word.strongs {
            spans.push(Span::styled(format!("[{}]", strongs), styles::strongs()));
        }

        spans.push(Span::raw(" "));
    }

    spans
}

fn render_sentence_fallback(app: &App, verse: &Verse, is_current: bool, ctx: &RenderContext) -> Vec<Span<'static>> {
    let text_style = if is_current {
        Style::default().add_modifier(Modifier::BOLD)
    } else {
        Style::default()
    };

    let verse_num = verse.reference.verse;

    if let Some(translation) = app.get_verse_translation(ctx.chapter_num, verse_num) {
        vec![Span::styled(translation.to_string(), text_style)]
    } else {
        verse
            .words
            .iter()
            .flat_map(|word| {
                vec![
                    Span::styled(word.text.clone(), text_style),
                    Span::raw(" "),
                ]
            })
            .collect()
    }
}

fn render_gloss_mode(app: &App, verse: &Verse, verse_idx: usize, ctx: &RenderContext) -> Vec<Span<'static>> {
    let is_current = verse_idx == ctx.current_verse_idx;
    let verse_num = verse.reference.verse;
    let mut spans = Vec::new();

    for (word_idx, word) in verse.words.iter().enumerate() {
        let is_selected = is_current && ctx.word_select_mode && word_idx == ctx.selected_word_idx;

        let gloss_text = app
            .get_gloss(ctx.chapter_num, verse_num, word_idx)
            .map(|g| g.gloss.clone())
            .unwrap_or_else(|| word.text.clone());

        spans.push(Span::styled(gloss_text, word_style(is_current, is_selected)));
        spans.push(Span::raw(" "));
    }

    spans
}

fn render_sentence_mode(app: &App, verse: &Verse, verse_idx: usize, ctx: &RenderContext) -> Vec<Span<'static>> {
    let is_current = verse_idx == ctx.current_verse_idx;
    let verse_num = verse.reference.verse;

    let base_style = if is_current {
        Style::default().add_modifier(Modifier::BOLD)
    } else {
        Style::default()
    };

    if let Some(translation) = app.get_verse_translation(ctx.chapter_num, verse_num) {
        let text = apply_alternate_if_needed(app, translation, ctx, is_current, verse_num);
        let style = if text != translation {
            base_style.fg(ratatui::style::Color::Yellow)
        } else {
            base_style
        };
        vec![Span::styled(text, style)]
    } else {
        // Fallback to word-by-word gloss
        verse
            .words
            .iter()
            .enumerate()
            .flat_map(|(word_idx, word)| {
                let gloss_text = app
                    .get_gloss(ctx.chapter_num, verse_num, word_idx)
                    .map(|g| g.gloss.clone())
                    .unwrap_or_else(|| word.text.clone());
                vec![Span::styled(gloss_text, base_style), Span::raw(" ")]
            })
            .collect()
    }
}

fn apply_alternate_if_needed(
    app: &App,
    translation: &str,
    ctx: &RenderContext,
    is_current: bool,
    verse_num: u16,
) -> String {
    if ctx.show_alternate_inline && is_current {
        if let Some(tagged_verse) = app.get_tagged_verse(ctx.chapter_num, verse_num) {
            if !tagged_verse.notes.is_empty() {
                return apply_alternate_readings(translation, &tagged_verse.notes);
            }
        }
    }
    translation.to_string()
}

fn render_interlinear_hebrew(verse: &Verse) -> Line<'static> {
    let mut spans = vec![Span::raw("   ")];

    for word in verse.words.iter().rev() {
        spans.push(Span::styled(
            word.text.clone(),
            styles::gloss().add_modifier(Modifier::ITALIC),
        ));
        spans.push(Span::raw(" "));
    }

    Line::from(spans)
}

fn apply_alternate_readings(text: &str, notes: &[StudyNote]) -> String {
    let mut result = text.to_string();

    for note in notes {
        if let Some(colon_pos) = note.content.find(':') {
            let phrase = note.content[..colon_pos].trim();
            let alternate = note.content[colon_pos + 1..].trim();

            let clean_phrase = phrase
                .trim_end_matches('…')
                .trim_end_matches("...")
                .trim();

            if !clean_phrase.is_empty() && clean_phrase.len() > 2 {
                if let Some(pos) = result.to_lowercase().find(&clean_phrase.to_lowercase()) {
                    let phrase_end = find_phrase_end(&result, pos, clean_phrase.len());
                    let replacement = format!("[{}]", alternate);
                    result = format!("{}{}{}", &result[..pos], replacement, &result[phrase_end..]);
                }
            }
        }
    }

    result
}

fn find_phrase_end(text: &str, start: usize, min_len: usize) -> usize {
    let remaining = &text[start..];
    let mut end = min_len;

    for (i, c) in remaining.char_indices().skip(min_len) {
        if c.is_whitespace() || c == ',' || c == '.' || c == ';' || c == ':' {
            end = i;
            break;
        }
        end = i + c.len_utf8();
    }

    start + end
}

fn render_empty(frame: &mut Frame, area: Rect) {
    let paragraph = Paragraph::new("No text loaded. Run 'biblical download all' first.")
        .block(Block::default().title("Reader"))
        .style(styles::muted());

    frame.render_widget(paragraph, area);
}
