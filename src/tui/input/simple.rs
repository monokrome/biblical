use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::tui::Mode;

use super::{Action, InputHandler};

/// Simple/basic input handler with arrow key navigation
pub struct SimpleHandler;

impl SimpleHandler {
    pub fn new() -> Self {
        Self
    }
}

impl InputHandler for SimpleHandler {
    fn handle(&mut self, key: KeyEvent, mode: Mode) -> Action {
        match key.code {
            // Navigation with arrow keys
            KeyCode::Down => Action::NextVerse,
            KeyCode::Up => Action::PrevVerse,
            KeyCode::Right => {
                if mode == Mode::WordSelect {
                    Action::NextWord
                } else {
                    Action::NextChapter
                }
            }
            KeyCode::Left => {
                if mode == Mode::WordSelect {
                    Action::PrevWord
                } else {
                    Action::PrevChapter
                }
            }
            KeyCode::PageDown => Action::PageDown,
            KeyCode::PageUp => Action::PageUp,
            KeyCode::Home => Action::FirstVerse,
            KeyCode::End => Action::LastVerse,

            // Enter for selection/confirmation
            KeyCode::Enter => {
                if mode == Mode::WordSelect {
                    Action::ShowConcordance
                } else {
                    Action::SelectWord
                }
            }

            // Escape to cancel/go back
            KeyCode::Esc => Action::Cancel,

            // Basic shortcuts
            KeyCode::Char('q') | KeyCode::Char('Q') => Action::Quit,
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => Action::Quit,

            // Search with Ctrl+F
            KeyCode::Char('f') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                Action::EnterSearch
            }

            // Colon still enters command mode
            KeyCode::Char(':') => Action::EnterCommand,

            // Tab for book list
            KeyCode::Tab => Action::OpenBookList,

            // Function key shortcuts for toggles
            KeyCode::F(1) => Action::ToggleTranslation,
            KeyCode::F(2) => Action::ToggleOriginal,
            KeyCode::F(3) => Action::ToggleGloss,
            KeyCode::F(4) => Action::ToggleNotes,
            KeyCode::F(5) => Action::ToggleConcordance,
            KeyCode::F(6) => Action::ToggleStudyNotes,
            KeyCode::F(7) => Action::ToggleStudyNotesPanel,
            KeyCode::F(8) => Action::ToggleAlternateInline,

            // n/N for search
            KeyCode::Char('n') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                Action::NextSearchResult
            }
            KeyCode::Char('p') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                Action::PrevSearchResult
            }

            _ => Action::None,
        }
    }

    fn pending_display(&self) -> String {
        String::new()
    }

    fn take_count(&mut self) -> u32 {
        1
    }

    fn has_count(&self) -> bool {
        false
    }

    fn clear_pending(&mut self) {
        // No state to clear
    }
}

impl Default for SimpleHandler {
    fn default() -> Self {
        Self::new()
    }
}
