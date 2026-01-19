use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::tui::Mode;

use super::{Action, InputHandler};

/// Pending operator state for vim-style multi-key commands
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum PendingState {
    #[default]
    None,
    G,              // g prefix (gg, gt, go)
    Y,              // y prefix (yy, yr, yo)
    Yo,             // yo prefix (yon, yoc, yom, etc.)
    OpenBracket,    // [ prefix
    CloseBracket,   // ] prefix
    Mark,           // m prefix (set mark)
    Quote,          // ' prefix (jump to mark)
    Backtick,       // ` prefix (jump to mark exact)
}

/// Vim-style input handler with counts, marks, and operators
pub struct VimHandler {
    pending: PendingState,
    count: Option<u32>,
}

impl VimHandler {
    pub fn new() -> Self {
        Self {
            pending: PendingState::None,
            count: None,
        }
    }

    fn handle_pending_mark_jump(&mut self, key: KeyEvent) -> Action {
        if let KeyCode::Char(c) = key.code {
            if c.is_ascii_lowercase() {
                return Action::JumpToMark(c);
            }
        }
        Action::None
    }

    fn handle_pending_set_mark(&mut self, key: KeyEvent) -> Action {
        if let KeyCode::Char(c) = key.code {
            if c.is_ascii_lowercase() {
                return Action::SetMark(c);
            }
        }
        Action::None
    }

    fn handle_pending_g(&mut self, key: KeyEvent) -> Action {
        match key.code {
            KeyCode::Char('g') => Action::FirstVerse,
            KeyCode::Char('t') => Action::ToggleTranslation,
            KeyCode::Char('o') => Action::ToggleOriginal,
            _ => Action::None,
        }
    }

    fn handle_pending_y(&mut self, key: KeyEvent) -> Option<Action> {
        match key.code {
            KeyCode::Char('o') => {
                self.pending = PendingState::Yo;
                None // Continue to yo state
            }
            KeyCode::Char('y') => Some(Action::YankVerseText),
            KeyCode::Char('r') => Some(Action::YankReference),
            _ => Some(Action::None),
        }
    }

    fn handle_pending_yo(&mut self, key: KeyEvent) -> Action {
        match key.code {
            KeyCode::Char('n') => Action::ToggleNotes,
            KeyCode::Char('c') => Action::ToggleConcordance,
            KeyCode::Char('m') => Action::ToggleMorphology,
            KeyCode::Char('s') => Action::ToggleStrongs,
            KeyCode::Char('t') => Action::ToggleTranslation,
            KeyCode::Char('o') => Action::ToggleOriginal,
            KeyCode::Char('g') => Action::ToggleGloss,
            KeyCode::Char('v') => Action::ToggleTranslationVersion,
            KeyCode::Char('p') => Action::ToggleStudyNotes,
            KeyCode::Char('P') => Action::ToggleStudyNotesPanel,
            KeyCode::Char('a') => Action::ToggleAlternateInline,
            _ => Action::None,
        }
    }

    fn handle_pending_open_bracket(&mut self, key: KeyEvent) -> Action {
        match key.code {
            KeyCode::Char('t') => Action::EnableTranslation,
            KeyCode::Char('o') => Action::EnableOriginal,
            KeyCode::Char('g') => Action::EnableGloss,
            KeyCode::Char('n') => Action::EnableNotes,
            KeyCode::Char('c') => Action::EnableConcordance,
            KeyCode::Char('s') => Action::EnableStrongs,
            KeyCode::Char('[') => Action::PrevBook,
            _ => Action::None,
        }
    }

    fn handle_pending_close_bracket(&mut self, key: KeyEvent) -> Action {
        match key.code {
            KeyCode::Char('t') => Action::DisableTranslation,
            KeyCode::Char('o') => Action::DisableOriginal,
            KeyCode::Char('g') => Action::DisableGloss,
            KeyCode::Char('n') => Action::DisableNotes,
            KeyCode::Char('c') => Action::DisableConcordance,
            KeyCode::Char('s') => Action::DisableStrongs,
            KeyCode::Char(']') => Action::NextBook,
            _ => Action::None,
        }
    }

    fn try_accumulate_count(&mut self, key: KeyEvent) -> bool {
        if let KeyCode::Char(c) = key.code {
            if c.is_ascii_digit() {
                let digit = c.to_digit(10).unwrap();
                if self.count.is_some() || digit > 0 {
                    self.count = Some(self.count.unwrap_or(0) * 10 + digit);
                    return true;
                }
            }
        }
        false
    }

    fn handle_normal_key(&mut self, key: KeyEvent, mode: Mode) -> Action {
        match key.code {
            // Quit
            KeyCode::Char('q') if mode == Mode::Normal => Action::Quit,
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => Action::Quit,

            // Vertical navigation
            KeyCode::Char('j') | KeyCode::Down => Action::NextVerse,
            KeyCode::Char('k') | KeyCode::Up => Action::PrevVerse,

            // Word navigation (only in WordSelect mode)
            KeyCode::Char('l') | KeyCode::Right if mode == Mode::WordSelect => Action::NextWord,
            KeyCode::Char('h') | KeyCode::Left if mode == Mode::WordSelect => Action::PrevWord,
            KeyCode::Char('w') if mode == Mode::WordSelect => Action::NextWord,
            KeyCode::Char('b') if mode == Mode::WordSelect => Action::PrevWord,
            KeyCode::Char('a') if mode == Mode::WordSelect => Action::ToggleAlternateInline,
            KeyCode::Char('0') if mode == Mode::WordSelect && self.count.is_none() => {
                Action::FirstVerse
            }
            KeyCode::Char('$') if mode == Mode::WordSelect => Action::LastVerse,

            // Chapter navigation
            KeyCode::Char('}') => Action::NextChapter,
            KeyCode::Char('{') => Action::PrevChapter,

            // Pending state triggers
            KeyCode::Char('[') => {
                self.pending = PendingState::OpenBracket;
                Action::None
            }
            KeyCode::Char(']') => {
                self.pending = PendingState::CloseBracket;
                Action::None
            }
            KeyCode::Char('g') => {
                self.pending = PendingState::G;
                Action::None
            }
            KeyCode::Char('G') => Action::LastVerse,

            // Scrolling
            KeyCode::Char('d') if key.modifiers.contains(KeyModifiers::CONTROL) => Action::PageDown,
            KeyCode::Char('u') if key.modifiers.contains(KeyModifiers::CONTROL) => Action::PageUp,
            KeyCode::Char('f') if key.modifiers.contains(KeyModifiers::CONTROL) => Action::PageDown,
            KeyCode::Char('b') if key.modifiers.contains(KeyModifiers::CONTROL) => Action::PageUp,
            KeyCode::Char('e') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                Action::ScrollDown
            }
            KeyCode::Char('y') if key.modifiers.contains(KeyModifiers::CONTROL) => Action::ScrollUp,

            // Mode switching
            KeyCode::Char(':') => Action::EnterCommand,
            KeyCode::Char('/') => Action::EnterSearch,
            KeyCode::Char('?') => Action::EnterSearchBackward,
            KeyCode::Enter if mode == Mode::WordSelect => Action::ShowConcordance,
            KeyCode::Char('v') if mode == Mode::Normal => Action::SelectWord,
            KeyCode::Char('V') if mode == Mode::Normal => Action::EnterVisual,

            // Marks
            KeyCode::Char('m') => {
                self.pending = PendingState::Mark;
                Action::None
            }
            KeyCode::Char('\'') => {
                self.pending = PendingState::Quote;
                Action::None
            }
            KeyCode::Char('`') => {
                self.pending = PendingState::Backtick;
                Action::None
            }

            // Yank prefix
            KeyCode::Char('y') => {
                self.pending = PendingState::Y;
                Action::None
            }

            // Concordance
            KeyCode::Char('*') => Action::ShowConcordance,

            // Jump history
            KeyCode::Char('o') if key.modifiers.contains(KeyModifiers::CONTROL) => Action::JumpBack,
            KeyCode::Char('i') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                Action::JumpForward
            }

            // Search results
            KeyCode::Char('n') => Action::NextSearchResult,
            KeyCode::Char('N') => Action::PrevSearchResult,

            // Book list
            KeyCode::Tab => Action::OpenBookList,

            // Escape cancels
            KeyCode::Esc => {
                self.clear_pending();
                Action::Cancel
            }

            _ => Action::None,
        }
    }
}

impl InputHandler for VimHandler {
    fn handle(&mut self, key: KeyEvent, mode: Mode) -> Action {
        // Handle pending states first
        match self.pending {
            PendingState::Quote | PendingState::Backtick => {
                self.pending = PendingState::None;
                return self.handle_pending_mark_jump(key);
            }
            PendingState::Mark => {
                self.pending = PendingState::None;
                return self.handle_pending_set_mark(key);
            }
            PendingState::G => {
                self.pending = PendingState::None;
                return self.handle_pending_g(key);
            }
            PendingState::Y => {
                if let Some(action) = self.handle_pending_y(key) {
                    self.pending = PendingState::None;
                    return action;
                }
                // pending state changed to Yo, continue
            }
            PendingState::Yo => {
                self.pending = PendingState::None;
                return self.handle_pending_yo(key);
            }
            PendingState::OpenBracket => {
                self.pending = PendingState::None;
                return self.handle_pending_open_bracket(key);
            }
            PendingState::CloseBracket => {
                self.pending = PendingState::None;
                return self.handle_pending_close_bracket(key);
            }
            PendingState::None => {}
        }

        // Try to accumulate count
        if self.try_accumulate_count(key) {
            return Action::None;
        }

        // Handle normal keys
        self.handle_normal_key(key, mode)
    }

    fn pending_display(&self) -> String {
        let mut s = String::new();

        if let Some(n) = self.count {
            s.push_str(&n.to_string());
        }

        match self.pending {
            PendingState::None => {}
            PendingState::G => s.push('g'),
            PendingState::Y => s.push('y'),
            PendingState::Yo => s.push_str("yo"),
            PendingState::OpenBracket => s.push('['),
            PendingState::CloseBracket => s.push(']'),
            PendingState::Mark => s.push('m'),
            PendingState::Quote => s.push('\''),
            PendingState::Backtick => s.push('`'),
        }

        s
    }

    fn take_count(&mut self) -> u32 {
        self.count.take().unwrap_or(1)
    }

    fn has_count(&self) -> bool {
        self.count.is_some()
    }

    fn clear_pending(&mut self) {
        self.pending = PendingState::None;
        self.count = None;
    }
}

impl Default for VimHandler {
    fn default() -> Self {
        Self::new()
    }
}
