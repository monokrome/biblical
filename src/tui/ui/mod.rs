mod book_list;
mod command;
mod download;
mod notes;
mod reader;
mod study_notes;
mod word_detail;

use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    Frame,
};

use super::{App, Mode};

pub fn render(app: &mut App, frame: &mut Frame) {
    // Download mode is a full-screen overlay
    if app.mode == Mode::Download {
        render_with_download_overlay(app, frame);
        return;
    }

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(1),    // Main content
            Constraint::Length(1), // Status/command line
        ])
        .split(frame.area());

    // Render main content area (full width, no sidebar)
    if app.show_notes {
        // Split for notes panel
        let reader_chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
            .split(chunks[0]);

        reader::render(app, frame, reader_chunks[0]);
        notes::render(app, frame, reader_chunks[1]);
    } else if app.show_study_notes && app.preview_mode_panel {
        // Split for study notes panel
        let reader_chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
            .split(chunks[0]);

        reader::render(app, frame, reader_chunks[0]);
        study_notes::render_panel(app, frame, reader_chunks[1]);
    } else if app.show_concordance {
        // Split reader area for concordance view
        let reader_chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
            .split(chunks[0]);

        reader::render(app, frame, reader_chunks[0]);
        render_concordance(app, frame, reader_chunks[1]);
    } else if app.mode == Mode::WordSelect {
        // Split reader area for word detail
        let reader_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Percentage(70), Constraint::Percentage(30)])
            .split(chunks[0]);

        reader::render(app, frame, reader_chunks[0]);
        word_detail::render(app, frame, reader_chunks[1]);
    } else if app.mode == Mode::Visual {
        // Visual mode - same as normal but reader highlights selection
        reader::render(app, frame, chunks[0]);
    } else {
        reader::render(app, frame, chunks[0]);
    }

    // Render study notes popup automatically when previews enabled and verse has notes
    if app.show_study_notes && !app.preview_mode_panel && app.current_verse_has_study_notes() {
        study_notes::render_popup(app, frame, chunks[0]);
    }

    // Render command/status line
    command::render(app, frame, chunks[1]);

    // Render book list popup if open
    if app.mode == Mode::BookList {
        book_list::render(app, frame, frame.area());
    }
}

fn render_concordance(app: &App, frame: &mut Frame, area: Rect) {
    use ratatui::{
        style::{Color, Modifier, Style},
        text::{Line, Span},
        widgets::{Block, List, ListItem},
    };

    let title = app
        .concordance_word
        .as_ref()
        .map(|w| format!("Concordance: {}", w))
        .unwrap_or_else(|| "Concordance".to_string());

    let items: Vec<ListItem> = app
        .concordance_results()
        .map(|refs| {
            refs.iter()
                .take(100) // Limit display
                .map(|r| {
                    ListItem::new(Line::from(vec![Span::styled(
                        r.to_string(),
                        Style::default().fg(Color::Cyan),
                    )]))
                })
                .collect()
        })
        .unwrap_or_default();

    let count = app.concordance_results().map(|r| r.len()).unwrap_or(0);

    let list = List::new(items)
        .block(Block::default().title(format!("{} ({} occurrences)", title, count)))
        .highlight_style(Style::default().add_modifier(Modifier::REVERSED));

    frame.render_widget(list, area);
}

fn render_with_download_overlay(app: &mut App, frame: &mut Frame) {
    // First render the normal UI as background
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(1)])
        .split(frame.area());

    reader::render(app, frame, chunks[0]);
    command::render(app, frame, chunks[1]);

    // Then render the download overlay on top
    download::render(app, frame, frame.area());
}
