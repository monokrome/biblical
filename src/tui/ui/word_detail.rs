use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Paragraph},
    Frame,
};

use crate::tui::App;

pub fn render(app: &App, frame: &mut Frame, area: Rect) {
    let Some(word) = app.current_word() else {
        render_empty(frame, area);
        return;
    };

    let mut lines: Vec<Line> = Vec::new();

    // Word text (large)
    lines.push(Line::from(vec![Span::styled(
        &word.text,
        Style::default()
            .fg(Color::White)
            .add_modifier(Modifier::BOLD),
    )]));
    lines.push(Line::from(""));

    // Transliteration
    if let Some(ref translit) = word.transliteration {
        lines.push(Line::from(vec![
            Span::styled("Transliteration: ", Style::default().fg(Color::DarkGray)),
            Span::styled(translit, Style::default().fg(Color::Cyan)),
        ]));
    }

    // Lemma
    if let Some(ref lemma) = word.lemma {
        lines.push(Line::from(vec![
            Span::styled("Lemma: ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                lemma,
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::ITALIC),
            ),
        ]));
    }

    // Strong's number
    if let Some(ref strongs) = word.strongs {
        lines.push(Line::from(vec![
            Span::styled("Strong's: ", Style::default().fg(Color::DarkGray)),
            Span::styled(strongs, Style::default().fg(Color::Green)),
        ]));
    }

    // Gloss
    if let Some(ref gloss) = word.gloss {
        lines.push(Line::from(vec![
            Span::styled("Gloss: ", Style::default().fg(Color::DarkGray)),
            Span::styled(gloss, Style::default().fg(Color::White)),
        ]));
    }

    // Morphology
    if app.show_morphology {
        if let Some(ref morph) = word.morph {
            lines.push(Line::from(""));
            lines.push(Line::from(vec![Span::styled(
                "Morphology",
                Style::default()
                    .fg(Color::Magenta)
                    .add_modifier(Modifier::BOLD),
            )]));

            lines.push(Line::from(vec![
                Span::styled("Part of Speech: ", Style::default().fg(Color::DarkGray)),
                Span::styled(
                    format!("{:?}", morph.part_of_speech),
                    Style::default().fg(Color::White),
                ),
            ]));

            if let Some(person) = &morph.person {
                lines.push(Line::from(vec![
                    Span::styled("Person: ", Style::default().fg(Color::DarkGray)),
                    Span::styled(format!("{:?}", person), Style::default().fg(Color::White)),
                ]));
            }

            if let Some(number) = &morph.number {
                lines.push(Line::from(vec![
                    Span::styled("Number: ", Style::default().fg(Color::DarkGray)),
                    Span::styled(format!("{:?}", number), Style::default().fg(Color::White)),
                ]));
            }

            if let Some(gender) = &morph.gender {
                lines.push(Line::from(vec![
                    Span::styled("Gender: ", Style::default().fg(Color::DarkGray)),
                    Span::styled(format!("{:?}", gender), Style::default().fg(Color::White)),
                ]));
            }

            if let Some(tense) = &morph.tense {
                lines.push(Line::from(vec![
                    Span::styled("Tense: ", Style::default().fg(Color::DarkGray)),
                    Span::styled(format!("{:?}", tense), Style::default().fg(Color::White)),
                ]));
            }

            if let Some(voice) = &morph.voice {
                lines.push(Line::from(vec![
                    Span::styled("Voice: ", Style::default().fg(Color::DarkGray)),
                    Span::styled(format!("{:?}", voice), Style::default().fg(Color::White)),
                ]));
            }

            if let Some(mood) = &morph.mood {
                lines.push(Line::from(vec![
                    Span::styled("Mood: ", Style::default().fg(Color::DarkGray)),
                    Span::styled(format!("{:?}", mood), Style::default().fg(Color::White)),
                ]));
            }

            if let Some(case) = &morph.case {
                lines.push(Line::from(vec![
                    Span::styled("Case: ", Style::default().fg(Color::DarkGray)),
                    Span::styled(format!("{:?}", case), Style::default().fg(Color::White)),
                ]));
            }

            if let Some(stem) = &morph.hebrew_stem {
                lines.push(Line::from(vec![
                    Span::styled("Stem: ", Style::default().fg(Color::DarkGray)),
                    Span::styled(format!("{:?}", stem), Style::default().fg(Color::Yellow)),
                ]));
            }
        }
    }

    // Help hint
    lines.push(Line::from(""));
    lines.push(Line::from(vec![Span::styled(
        "* = concordance | v = exit word mode",
        Style::default().fg(Color::DarkGray),
    )]));

    let paragraph =
        Paragraph::new(lines).block(Block::default().title("Word Details"));

    frame.render_widget(paragraph, area);
}

fn render_empty(frame: &mut Frame, area: Rect) {
    let paragraph = Paragraph::new("Select a word with 'v' or Enter")
        .block(Block::default().title("Word Details"))
        .style(Style::default().fg(Color::DarkGray));

    frame.render_widget(paragraph, area);
}
