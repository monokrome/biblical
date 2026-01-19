use ratatui::{
    layout::Rect,
    style::Style,
    text::Line,
    widgets::{Block, Paragraph, Wrap},
    Frame,
};

/// Reusable side panel component
pub struct Panel<'a> {
    title: &'a str,
    title_style: Style,
    content: Vec<Line<'a>>,
    wrap: bool,
}

impl<'a> Panel<'a> {
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            title_style: Style::default(),
            content: Vec::new(),
            wrap: true,
        }
    }

    pub fn title_style(mut self, style: Style) -> Self {
        self.title_style = style;
        self
    }

    pub fn content(mut self, lines: Vec<Line<'a>>) -> Self {
        self.content = lines;
        self
    }

    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    pub fn render(self, frame: &mut Frame, area: Rect) {
        let block = Block::default()
            .title(self.title)
            .title_style(self.title_style);

        let paragraph = if self.wrap {
            Paragraph::new(self.content)
                .block(block)
                .wrap(Wrap { trim: false })
        } else {
            Paragraph::new(self.content).block(block)
        };

        frame.render_widget(paragraph, area);
    }
}
