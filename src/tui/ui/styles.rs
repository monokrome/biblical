use ratatui::style::{Color, Modifier, Style};

/// Header text (titles, section headers)
pub fn header() -> Style {
    Style::default()
        .fg(Color::Cyan)
        .add_modifier(Modifier::BOLD)
}

/// Emphasized/highlighted text
pub fn emphasis() -> Style {
    Style::default()
        .fg(Color::Yellow)
        .add_modifier(Modifier::BOLD)
}

/// Muted/secondary text
pub fn muted() -> Style {
    Style::default().fg(Color::DarkGray)
}

/// Normal body text
pub fn normal() -> Style {
    Style::default().fg(Color::White)
}

/// Selected/highlighted item
pub fn selected() -> Style {
    Style::default()
        .fg(Color::Black)
        .bg(Color::Cyan)
        .add_modifier(Modifier::BOLD)
}

/// Error text
pub fn error() -> Style {
    Style::default().fg(Color::Red)
}

/// Warning text
pub fn warning() -> Style {
    Style::default().fg(Color::Yellow)
}

/// Success/positive indicator
pub fn success() -> Style {
    Style::default().fg(Color::Green)
}

/// Link/reference text
pub fn link() -> Style {
    Style::default().fg(Color::Cyan)
}

/// Verse number styling
pub fn verse_number() -> Style {
    Style::default()
        .fg(Color::DarkGray)
        .add_modifier(Modifier::BOLD)
}

/// Hebrew/Greek original text
pub fn original_text() -> Style {
    Style::default().fg(Color::White)
}

/// English gloss/translation
pub fn gloss() -> Style {
    Style::default().fg(Color::Cyan)
}

/// Strong's number
pub fn strongs() -> Style {
    Style::default().fg(Color::Magenta)
}

/// Morphology code
pub fn morphology() -> Style {
    Style::default().fg(Color::DarkGray)
}

/// Word currently selected
pub fn word_selected() -> Style {
    Style::default()
        .bg(Color::Yellow)
        .fg(Color::Black)
        .add_modifier(Modifier::BOLD)
}

/// Tag/label text
pub fn tag() -> Style {
    Style::default().fg(Color::Cyan)
}

/// Separator/divider
pub fn separator() -> Style {
    Style::default().fg(Color::DarkGray)
}

/// Status bar mode indicator
pub fn mode_normal() -> Style {
    Style::default()
        .fg(Color::Black)
        .bg(Color::Green)
        .add_modifier(Modifier::BOLD)
}

pub fn mode_command() -> Style {
    Style::default()
        .fg(Color::Black)
        .bg(Color::Yellow)
        .add_modifier(Modifier::BOLD)
}

pub fn mode_search() -> Style {
    Style::default()
        .fg(Color::Black)
        .bg(Color::Cyan)
        .add_modifier(Modifier::BOLD)
}

pub fn mode_visual() -> Style {
    Style::default()
        .fg(Color::Black)
        .bg(Color::Magenta)
        .add_modifier(Modifier::BOLD)
}

pub fn mode_word_select() -> Style {
    Style::default()
        .fg(Color::Black)
        .bg(Color::Blue)
        .add_modifier(Modifier::BOLD)
}

pub fn mode_download() -> Style {
    Style::default()
        .fg(Color::Black)
        .bg(Color::Cyan)
        .add_modifier(Modifier::BOLD)
}

/// Key hint in help text
pub fn key_hint() -> Style {
    Style::default()
        .fg(Color::Cyan)
        .add_modifier(Modifier::BOLD)
}

/// Description text in help
pub fn help_description() -> Style {
    Style::default().fg(Color::Gray)
}

/// Cached/downloaded indicator
pub fn cached() -> Style {
    Style::default().fg(Color::Green)
}

/// Downloading indicator
pub fn downloading() -> Style {
    Style::default().fg(Color::Yellow)
}

/// Not cached indicator
pub fn not_cached() -> Style {
    Style::default().fg(Color::Gray)
}
