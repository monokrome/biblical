use ratatui::{
    layout::{Alignment, Rect},
    text::{Line, Span},
    widgets::Paragraph,
    Frame,
};

use super::styles;
use crate::tui::{App, Mode};

pub fn render(app: &App, frame: &mut Frame, area: Rect) {
    let content = match app.mode {
        Mode::Command => render_command_input(app),
        Mode::Search => render_search_input(app),
        Mode::Download => render_download_status(),
        Mode::BookList => render_book_list_status(),
        Mode::Visual => render_visual_status(),
        Mode::Normal | Mode::WordSelect => render_normal_status(app),
    };

    let is_rtl = !app.show_translation;
    let alignment = if is_rtl {
        Alignment::Right
    } else {
        Alignment::Left
    };

    let paragraph = Paragraph::new(content).alignment(alignment);
    frame.render_widget(paragraph, area);
}

fn render_command_input(app: &App) -> Line<'static> {
    Line::from(vec![
        Span::styled(":", styles::emphasis()),
        Span::styled(app.command_input.clone(), styles::normal()),
        Span::styled("█", styles::normal()),
    ])
}

fn render_search_input(app: &App) -> Line<'static> {
    Line::from(vec![
        Span::styled("/", styles::emphasis()),
        Span::styled(app.search_query.clone(), styles::normal()),
        Span::styled("█", styles::normal()),
    ])
}

fn render_download_status() -> Line<'static> {
    Line::from(vec![
        Span::styled(" DOWNLOAD ", styles::mode_download()),
        Span::raw(" "),
        Span::styled(
            "[j/k] navigate  [Space] toggle  [Enter] download  [a] all  [d] download all  [Esc] close",
            styles::muted(),
        ),
    ])
}

fn render_book_list_status() -> Line<'static> {
    Line::from(vec![
        Span::styled(" BOOKS ", styles::mode_command()),
        Span::raw(" "),
        Span::styled(
            "[j/k] navigate  [Enter] select  [Tab/Esc] close",
            styles::muted(),
        ),
    ])
}

fn render_visual_status() -> Line<'static> {
    Line::from(vec![
        Span::styled(" VISUAL ", styles::mode_visual()),
        Span::raw(" "),
        Span::styled("[j/k] extend  [y] yank  [Esc] cancel", styles::muted()),
    ])
}

fn render_normal_status(app: &App) -> Line<'static> {
    let mode_str = match app.mode {
        Mode::Normal => "NORMAL",
        Mode::WordSelect => "WORD",
        _ => "",
    };

    let pending = app.pending_keys();
    let mode_indicator = build_mode_indicator(app);
    let version_display = build_version_display(app);

    let mut spans = vec![Span::styled(format!(" {} ", mode_str), styles::mode_normal())];

    if !pending.is_empty() {
        spans.push(Span::styled(format!(" {}", pending), styles::emphasis()));
    }

    spans.extend([
        Span::raw(" "),
        Span::styled(format!("[{}]", mode_indicator), styles::success()),
        Span::raw(" "),
        Span::styled(version_display, styles::emphasis()),
        Span::raw(" "),
    ]);

    if let Some(reference) = app.current_reference() {
        spans.push(Span::styled(reference.to_string(), styles::normal()));
    }

    if app.mode == Mode::WordSelect {
        append_word_info(&mut spans, app);
    }

    append_search_info(&mut spans, app);
    append_concordance_info(&mut spans, app);
    append_notes_info(&mut spans, app);
    append_help_hint(&mut spans, app);

    Line::from(spans)
}

fn build_mode_indicator(app: &App) -> String {
    if !app.show_translation {
        "HEB".to_string()
    } else if app.show_gloss {
        if app.show_original {
            "GLO+IL".to_string()
        } else {
            "GLO".to_string()
        }
    } else if app.show_original {
        "SEN+IL".to_string()
    } else {
        "SEN".to_string()
    }
}

fn build_version_display(app: &App) -> String {
    let version = &app.translation_version;
    let version_count = app.available_versions().len();
    if version_count > 1 {
        format!("{} [1/{}]", version, version_count)
    } else {
        version.clone()
    }
}

fn append_word_info(spans: &mut Vec<Span<'static>>, app: &App) {
    if let Some(word) = app.current_word() {
        spans.push(Span::raw(" "));
        spans.push(Span::styled(format!("«{}»", word.text), styles::header()));
        if let Some(ref strongs) = word.strongs {
            spans.push(Span::styled(format!(" {}", strongs), styles::success()));
        }
    }
}

fn append_search_info(spans: &mut Vec<Span<'static>>, app: &App) {
    if !app.search_results.is_empty() {
        spans.push(Span::raw(" "));
        spans.push(Span::styled(
            format!("[{}/{}]", app.search_index + 1, app.search_results.len()),
            styles::emphasis(),
        ));
    }
}

fn append_concordance_info(spans: &mut Vec<Span<'static>>, app: &App) {
    if app.show_concordance {
        if let Some(ref word) = app.concordance_word {
            let count = app.concordance_results().map(|r| r.len()).unwrap_or(0);
            spans.push(Span::raw(" "));
            spans.push(Span::styled(
                format!("concordance: {} ({} refs)", word, count),
                styles::strongs(),
            ));
        }
    }
}

fn append_notes_info(spans: &mut Vec<Span<'static>>, app: &App) {
    if app.current_verse_has_notes() {
        spans.push(Span::raw(" "));
        spans.push(Span::styled("[notes]", styles::emphasis()));
    }
}

fn append_help_hint(spans: &mut Vec<Span<'static>>, app: &App) {
    spans.push(Span::raw("  "));
    let help_text = if app.mode == Mode::WordSelect {
        "w/b=word *=concordance :morph v=exit"
    } else {
        "[t/]t=trans [o/]o=orig [g/]g=gloss"
    };
    spans.push(Span::styled(help_text, styles::muted()));
}
