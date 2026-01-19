use ratatui::{
    layout::Rect,
    style::Modifier,
    text::{Line, Span},
    widgets::{Block, Clear, List, ListItem, ListState},
    Frame,
};

use super::styles;
use crate::tui::App;

pub fn render(app: &App, frame: &mut Frame, area: Rect) {
    let panel_width = 24;
    let panel_area = Rect {
        x: area.x,
        y: area.y,
        width: panel_width.min(area.width),
        height: area.height.saturating_sub(1),
    };

    frame.render_widget(Clear, panel_area);

    let items: Vec<ListItem> = app
        .books
        .iter()
        .enumerate()
        .map(|(i, book)| {
            let style = if i == app.book_list_index {
                styles::emphasis().add_modifier(Modifier::BOLD)
            } else if i == app.book_index {
                styles::link()
            } else {
                styles::normal()
            };

            let prefix = if i == app.book_list_index {
                "▸ "
            } else if i == app.book_index {
                "• "
            } else {
                "  "
            };

            ListItem::new(Line::from(vec![Span::styled(
                format!("{}{}", prefix, book.id.abbreviation()),
                style,
            )]))
        })
        .collect();

    let list = List::new(items)
        .block(Block::default().title("Books"))
        .highlight_style(styles::selected().add_modifier(Modifier::BOLD));

    let mut state = ListState::default();
    state.select(Some(app.book_list_index));

    frame.render_stateful_widget(list, panel_area, &mut state);
}
