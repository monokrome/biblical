use ratatui::{
    layout::Rect,
    style::Modifier,
    text::{Line, Span},
    widgets::{Block, Paragraph},
    Frame,
};

use super::styles;
use crate::tui::App;

pub fn render(app: &App, frame: &mut Frame, area: Rect) {
    let Some(word) = app.current_word() else {
        render_empty(frame, area);
        return;
    };

    let mut lines: Vec<Line> = Vec::new();

    // Word text
    lines.push(Line::from(vec![Span::styled(
        &word.text,
        styles::header().add_modifier(Modifier::BOLD),
    )]));
    lines.push(Line::from(""));

    // Transliteration
    if let Some(ref translit) = word.transliteration {
        lines.push(labeled_line("Transliteration: ", translit, styles::link()));
    }

    // Lemma
    if let Some(ref lemma) = word.lemma {
        lines.push(labeled_line(
            "Lemma: ",
            lemma,
            styles::gloss().add_modifier(Modifier::ITALIC),
        ));
    }

    // Strong's number
    if let Some(ref strongs) = word.strongs {
        lines.push(labeled_line("Strong's: ", strongs, styles::success()));
    }

    // Gloss
    if let Some(ref gloss) = word.gloss {
        lines.push(labeled_line("Gloss: ", gloss, styles::normal()));
    }

    // Morphology
    if app.show_morphology {
        if let Some(ref morph) = word.morph {
            lines.push(Line::from(""));
            lines.push(Line::from(vec![Span::styled(
                "Morphology",
                styles::morphology().add_modifier(Modifier::BOLD),
            )]));

            lines.push(morph_line("Part of Speech", format!("{:?}", morph.part_of_speech)));

            if let Some(person) = &morph.person {
                lines.push(morph_line("Person", format!("{:?}", person)));
            }
            if let Some(number) = &morph.number {
                lines.push(morph_line("Number", format!("{:?}", number)));
            }
            if let Some(gender) = &morph.gender {
                lines.push(morph_line("Gender", format!("{:?}", gender)));
            }
            if let Some(tense) = &morph.tense {
                lines.push(morph_line("Tense", format!("{:?}", tense)));
            }
            if let Some(voice) = &morph.voice {
                lines.push(morph_line("Voice", format!("{:?}", voice)));
            }
            if let Some(mood) = &morph.mood {
                lines.push(morph_line("Mood", format!("{:?}", mood)));
            }
            if let Some(case) = &morph.case {
                lines.push(morph_line("Case", format!("{:?}", case)));
            }
            if let Some(stem) = &morph.hebrew_stem {
                lines.push(Line::from(vec![
                    Span::styled("Stem: ", styles::muted()),
                    Span::styled(format!("{:?}", stem), styles::emphasis()),
                ]));
            }
        }
    }

    // Help hint
    lines.push(Line::from(""));
    lines.push(Line::from(vec![Span::styled(
        "* = concordance | v = exit word mode",
        styles::muted(),
    )]));

    let paragraph = Paragraph::new(lines).block(Block::default().title("Word Details"));
    frame.render_widget(paragraph, area);
}

fn labeled_line<'a>(label: &'a str, value: &'a str, value_style: ratatui::style::Style) -> Line<'a> {
    Line::from(vec![
        Span::styled(label, styles::muted()),
        Span::styled(value, value_style),
    ])
}

fn morph_line(label: &str, value: String) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("{}: ", label), styles::muted()),
        Span::styled(value, styles::normal()),
    ])
}

fn render_empty(frame: &mut Frame, area: Rect) {
    let paragraph = Paragraph::new("Select a word with 'v' or Enter")
        .block(Block::default().title("Word Details"))
        .style(styles::muted());

    frame.render_widget(paragraph, area);
}
