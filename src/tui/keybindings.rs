use std::collections::HashMap;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::model::Reference;

use super::Mode;

/// Input style preference
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InputStyle {
    Vi,
    #[default]
    Simple,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    None,
    Quit,

    // Navigation
    NextVerse,
    PrevVerse,
    NextChapter,
    PrevChapter,
    NextBook,
    PrevBook,
    FirstVerse,
    LastVerse,
    NextWord,
    PrevWord,

    // Scrolling
    ScrollDown,
    ScrollUp,
    PageDown,
    PageUp,

    // Mode switching
    EnterCommand,
    EnterSearch,
    EnterSearchBackward,
    SelectWord,
    OpenBookList,

    // Actions
    Confirm,
    Cancel,
    CharInput(char),
    Backspace,

    // Concordance
    ShowConcordance,

    // Display toggles (unimpaired style: [x=on, ]x=off, yox=toggle)
    ToggleMorphology,
    ToggleTranslation,
    ToggleOriginal,
    ToggleGloss,
    ToggleNotes,
    ToggleConcordance,
    ToggleStrongs,
    ToggleStudyNotes,
    ToggleStudyNotesPanel, // Switch between popup and panel mode
    ToggleAlternateInline, // Swap to alternate translation inline
    EnableTranslation,
    DisableTranslation,
    EnableOriginal,
    DisableOriginal,
    EnableGloss,
    DisableGloss,
    EnableNotes,
    DisableNotes,
    EnableConcordance,
    DisableConcordance,
    EnableStrongs,
    DisableStrongs,

    // Jump history
    JumpBack,
    JumpForward,

    // Search navigation
    NextSearchResult,
    PrevSearchResult,

    // Translation version
    ToggleTranslationVersion,

    // Download manager
    CloseDownload,
    DownloadNext,
    DownloadPrev,
    DownloadToggle,
    DownloadStart,
    DownloadAll,
    DownloadSelectAll,

    // Book list
    BookListNext,
    BookListPrev,
    BookListSelect,
    BookListClose,

    // Vim-specific
    SetMark(char),
    JumpToMark(char),
    EnterVisual,
    YankReference,
    YankVerseText,
}

pub struct KeyHandler {
    pub input_style: InputStyle,

    // Vim pending states
    pending_g: bool,
    pending_y: bool,
    pending_yo: bool,
    pending_open_bracket: bool,  // [
    pending_close_bracket: bool, // ]
    pending_m: bool,             // m - set mark
    pending_quote: bool,         // ' - jump to mark
    pending_backtick: bool,      // ` - jump to mark (exact position)

    // Count accumulator (e.g., 5j moves 5 verses)
    count: Option<u32>,

    // Marks storage
    marks: HashMap<char, Reference>,
}

impl KeyHandler {
    /// Get the current pending state as a string for display
    pub fn pending_display(&self) -> String {
        let mut s = String::new();

        if let Some(n) = self.count {
            s.push_str(&n.to_string());
        }

        if self.pending_g {
            s.push('g');
        }
        if self.pending_y {
            s.push('y');
        }
        if self.pending_yo {
            s.push_str("yo");
        }
        if self.pending_open_bracket {
            s.push('[');
        }
        if self.pending_close_bracket {
            s.push(']');
        }
        if self.pending_m {
            s.push('m');
        }
        if self.pending_quote {
            s.push('\'');
        }
        if self.pending_backtick {
            s.push('`');
        }

        s
    }

    /// Get the current count, consuming it
    pub fn take_count(&mut self) -> u32 {
        self.count.take().unwrap_or(1)
    }

    /// Check if there's a pending count
    pub fn has_count(&self) -> bool {
        self.count.is_some()
    }

    /// Set a mark
    pub fn set_mark(&mut self, c: char, reference: Reference) {
        self.marks.insert(c, reference);
    }

    /// Get a mark
    pub fn get_mark(&self, c: char) -> Option<&Reference> {
        self.marks.get(&c)
    }

    /// Clear all pending state
    fn clear_pending(&mut self) {
        self.pending_g = false;
        self.pending_y = false;
        self.pending_yo = false;
        self.pending_open_bracket = false;
        self.pending_close_bracket = false;
        self.pending_m = false;
        self.pending_quote = false;
        self.pending_backtick = false;
        self.count = None;
    }
}

impl KeyHandler {
    pub fn new() -> Self {
        Self::with_style(InputStyle::Vi)
    }

    pub fn with_style(style: InputStyle) -> Self {
        Self {
            input_style: style,
            pending_g: false,
            pending_y: false,
            pending_yo: false,
            pending_open_bracket: false,
            pending_close_bracket: false,
            pending_m: false,
            pending_quote: false,
            pending_backtick: false,
            count: None,
            marks: HashMap::new(),
        }
    }

    pub fn handle(&mut self, key: KeyEvent, mode: Mode) -> Action {
        match mode {
            Mode::Normal | Mode::WordSelect | Mode::Visual => {
                match self.input_style {
                    InputStyle::Vi => self.handle_vim(key, mode),
                    InputStyle::Simple => self.handle_simple(key, mode),
                }
            }
            Mode::Command | Mode::Search => self.handle_input(key),
            Mode::Download => self.handle_download(key),
            Mode::BookList => self.handle_book_list(key),
        }
    }

    /// Full Vim-style keybindings with counts, marks, and operators
    fn handle_vim(&mut self, key: KeyEvent, mode: Mode) -> Action {
        // Handle mark jump (')
        if self.pending_quote {
            self.pending_quote = false;
            if let KeyCode::Char(c) = key.code {
                if c.is_ascii_lowercase() {
                    return Action::JumpToMark(c);
                }
            }
            return Action::None;
        }

        // Handle mark jump exact (`)
        if self.pending_backtick {
            self.pending_backtick = false;
            if let KeyCode::Char(c) = key.code {
                if c.is_ascii_lowercase() {
                    return Action::JumpToMark(c);
                }
            }
            return Action::None;
        }

        // Handle set mark (m)
        if self.pending_m {
            self.pending_m = false;
            if let KeyCode::Char(c) = key.code {
                if c.is_ascii_lowercase() {
                    return Action::SetMark(c);
                }
            }
            return Action::None;
        }

        // Handle 'g' prefix commands
        if self.pending_g {
            self.pending_g = false;
            return match key.code {
                KeyCode::Char('g') => Action::FirstVerse,
                KeyCode::Char('t') => Action::ToggleTranslation, // gt = toggle translation
                KeyCode::Char('o') => Action::ToggleOriginal,    // go = toggle original
                _ => Action::None,
            };
        }

        // Handle 'y' prefix for yanking and toggles
        if self.pending_y {
            self.pending_y = false;
            match key.code {
                KeyCode::Char('o') => {
                    self.pending_yo = true;
                    return Action::None;
                }
                KeyCode::Char('y') => return Action::YankVerseText, // yy = yank verse
                KeyCode::Char('r') => return Action::YankReference, // yr = yank reference
                _ => return Action::None,
            }
        }

        if self.pending_yo {
            self.pending_yo = false;
            return match key.code {
                KeyCode::Char('n') => Action::ToggleNotes,              // yon = toggle notes
                KeyCode::Char('c') => Action::ToggleConcordance,        // yoc = toggle concordance
                KeyCode::Char('m') => Action::ToggleMorphology,         // yom = toggle morphology
                KeyCode::Char('s') => Action::ToggleStrongs,            // yos = toggle Strong's
                KeyCode::Char('t') => Action::ToggleTranslation,        // yot = toggle translation
                KeyCode::Char('o') => Action::ToggleOriginal,           // yoo = toggle original text
                KeyCode::Char('g') => Action::ToggleGloss,              // yog = toggle gloss mode
                KeyCode::Char('v') => Action::ToggleTranslationVersion, // yov = toggle KJV/WEB
                KeyCode::Char('p') => Action::ToggleStudyNotes,         // yop = toggle study notes preview
                KeyCode::Char('P') => Action::ToggleStudyNotesPanel,    // yoP = toggle panel/popup mode
                KeyCode::Char('a') => Action::ToggleAlternateInline,    // yoa = toggle alternate reading inline
                _ => Action::None,
            };
        }

        // Handle '[' prefix (enable/navigation)
        if self.pending_open_bracket {
            self.pending_open_bracket = false;
            return match key.code {
                KeyCode::Char('t') => Action::EnableTranslation, // [t = translation on
                KeyCode::Char('o') => Action::EnableOriginal,    // [o = original on
                KeyCode::Char('g') => Action::EnableGloss,       // [g = gloss on
                KeyCode::Char('n') => Action::EnableNotes,       // [n = notes on
                KeyCode::Char('c') => Action::EnableConcordance, // [c = concordance on
                KeyCode::Char('s') => Action::EnableStrongs,     // [s = Strong's on
                KeyCode::Char('[') => Action::PrevBook,          // [[ = prev book
                _ => Action::None,
            };
        }

        // Handle ']' prefix (disable/navigation)
        if self.pending_close_bracket {
            self.pending_close_bracket = false;
            return match key.code {
                KeyCode::Char('t') => Action::DisableTranslation, // ]t = translation off
                KeyCode::Char('o') => Action::DisableOriginal,    // ]o = original off
                KeyCode::Char('g') => Action::DisableGloss,       // ]g = gloss off
                KeyCode::Char('n') => Action::DisableNotes,       // ]n = notes off
                KeyCode::Char('c') => Action::DisableConcordance, // ]c = concordance off
                KeyCode::Char('s') => Action::DisableStrongs,     // ]s = Strong's off
                KeyCode::Char(']') => Action::NextBook,           // ]] = next book
                _ => Action::None,
            };
        }

        // Accumulate count prefix (1-9 starts, 0-9 continues)
        if let KeyCode::Char(c) = key.code {
            if c.is_ascii_digit() {
                let digit = c.to_digit(10).unwrap();
                if self.count.is_some() || digit > 0 {
                    self.count = Some(self.count.unwrap_or(0) * 10 + digit);
                    return Action::None;
                }
            }
        }

        match key.code {
            // Quit
            KeyCode::Char('q') if mode == Mode::Normal => Action::Quit,
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => Action::Quit,

            // Vertical navigation (respects count)
            KeyCode::Char('j') | KeyCode::Down => Action::NextVerse,
            KeyCode::Char('k') | KeyCode::Up => Action::PrevVerse,

            // Word navigation
            KeyCode::Char('l') | KeyCode::Right if mode == Mode::WordSelect => Action::NextWord,
            KeyCode::Char('h') | KeyCode::Left if mode == Mode::WordSelect => Action::PrevWord,
            KeyCode::Char('w') if mode == Mode::WordSelect => Action::NextWord,
            KeyCode::Char('b') if mode == Mode::WordSelect => Action::PrevWord,
            KeyCode::Char('a') if mode == Mode::WordSelect => Action::ToggleAlternateInline,
            KeyCode::Char('0') if mode == Mode::WordSelect && self.count.is_none() => {
                Action::FirstVerse // 0 goes to first word when no count
            }
            KeyCode::Char('$') if mode == Mode::WordSelect => Action::LastVerse, // $ goes to last word

            // Chapter navigation
            KeyCode::Char('}') => Action::NextChapter,
            KeyCode::Char('{') => Action::PrevChapter,

            // Book navigation ([[ and ]])
            KeyCode::Char('[') => {
                self.pending_open_bracket = true;
                Action::None
            }
            KeyCode::Char(']') => {
                self.pending_close_bracket = true;
                Action::None
            }

            // First/last
            KeyCode::Char('g') => {
                self.pending_g = true;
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
            KeyCode::Char('V') if mode == Mode::Normal => Action::EnterVisual, // Visual line mode

            // Marks
            KeyCode::Char('m') => {
                self.pending_m = true;
                Action::None
            }
            KeyCode::Char('\'') => {
                self.pending_quote = true;
                Action::None
            }
            KeyCode::Char('`') => {
                self.pending_backtick = true;
                Action::None
            }

            // Yank prefix
            KeyCode::Char('y') => {
                self.pending_y = true;
                Action::None
            }

            // Concordance
            KeyCode::Char('*') => Action::ShowConcordance,

            // Jump history (like Vim's jumplist)
            KeyCode::Char('o') if key.modifiers.contains(KeyModifiers::CONTROL) => Action::JumpBack,
            KeyCode::Char('i') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                Action::JumpForward
            }

            // Search results
            KeyCode::Char('n') => Action::NextSearchResult,
            KeyCode::Char('N') => Action::PrevSearchResult,

            // Book list (Tab is less vim-like but practical)
            KeyCode::Tab => Action::OpenBookList,

            // Escape always cancels/returns to normal
            KeyCode::Esc => {
                self.clear_pending();
                Action::Cancel
            }

            _ => Action::None,
        }
    }

    /// Simple mode with basic arrow key navigation
    fn handle_simple(&mut self, key: KeyEvent, mode: Mode) -> Action {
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

            // Colon still enters command mode (for :quit, :e, etc.)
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

            // n/N for search even in simple mode
            KeyCode::Char('n') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                Action::NextSearchResult
            }
            KeyCode::Char('p') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                Action::PrevSearchResult
            }

            _ => Action::None,
        }
    }

    fn handle_input(&mut self, key: KeyEvent) -> Action {
        match key.code {
            KeyCode::Enter => Action::Confirm,
            KeyCode::Esc => Action::Cancel,
            KeyCode::Backspace => Action::Backspace,
            KeyCode::Char(c) => Action::CharInput(c),
            _ => Action::None,
        }
    }

    fn handle_download(&mut self, key: KeyEvent) -> Action {
        match key.code {
            KeyCode::Char('j') | KeyCode::Down => Action::DownloadNext,
            KeyCode::Char('k') | KeyCode::Up => Action::DownloadPrev,
            KeyCode::Char(' ') => Action::DownloadToggle,
            KeyCode::Enter => Action::DownloadStart,
            KeyCode::Char('d') => Action::DownloadAll,
            KeyCode::Char('a') => Action::DownloadSelectAll,
            KeyCode::Char('q') | KeyCode::Esc => Action::CloseDownload,
            _ => Action::None,
        }
    }

    fn handle_book_list(&mut self, key: KeyEvent) -> Action {
        match key.code {
            KeyCode::Char('j') | KeyCode::Down => Action::BookListNext,
            KeyCode::Char('k') | KeyCode::Up => Action::BookListPrev,
            KeyCode::Enter => Action::BookListSelect,
            KeyCode::Char('q') | KeyCode::Esc | KeyCode::Tab => Action::BookListClose,
            _ => Action::None,
        }
    }
}

impl Default for KeyHandler {
    fn default() -> Self {
        Self::new()
    }
}
