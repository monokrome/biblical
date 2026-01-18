mod simple;
mod vim;

use std::collections::HashMap;

use crossterm::event::KeyEvent;

use crate::model::Reference;
use crate::tui::Mode;

pub use simple::SimpleHandler;
pub use vim::VimHandler;

/// Actions that can be triggered by key input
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

    // Display toggles
    ToggleMorphology,
    ToggleTranslation,
    ToggleOriginal,
    ToggleGloss,
    ToggleNotes,
    ToggleConcordance,
    ToggleStrongs,
    ToggleStudyNotes,
    ToggleStudyNotesPanel,
    ToggleAlternateInline,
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

/// Input style preference
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InputStyle {
    Vi,
    #[default]
    Simple,
}

/// Trait for handling keyboard input
pub trait InputHandler {
    /// Handle a key event and return the resulting action
    fn handle(&mut self, key: KeyEvent, mode: Mode) -> Action;

    /// Get display string for pending keys (e.g., "2j" or "gg")
    fn pending_display(&self) -> String;

    /// Get accumulated count, consuming it
    fn take_count(&mut self) -> u32;

    /// Check if there's a pending count
    fn has_count(&self) -> bool;

    /// Clear all pending state
    fn clear_pending(&mut self);
}

/// Shared functionality for mark management
pub struct MarkManager {
    marks: HashMap<char, Reference>,
}

impl MarkManager {
    pub fn new() -> Self {
        Self {
            marks: HashMap::new(),
        }
    }

    pub fn set(&mut self, c: char, reference: Reference) {
        self.marks.insert(c, reference);
    }

    pub fn get(&self, c: char) -> Option<&Reference> {
        self.marks.get(&c)
    }
}

impl Default for MarkManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Combined key handler that delegates to the appropriate input handler
pub struct KeyHandler {
    pub input_style: InputStyle,
    vim: VimHandler,
    simple: SimpleHandler,
    marks: MarkManager,
}

impl KeyHandler {
    pub fn new() -> Self {
        Self::with_style(InputStyle::Vi)
    }

    pub fn with_style(style: InputStyle) -> Self {
        Self {
            input_style: style,
            vim: VimHandler::new(),
            simple: SimpleHandler::new(),
            marks: MarkManager::new(),
        }
    }

    pub fn handle(&mut self, key: KeyEvent, mode: Mode) -> Action {
        match mode {
            Mode::Normal | Mode::WordSelect | Mode::Visual => match self.input_style {
                InputStyle::Vi => self.vim.handle(key, mode),
                InputStyle::Simple => self.simple.handle(key, mode),
            },
            Mode::Command | Mode::Search => handle_text_input(key),
            Mode::Download => handle_download(key),
            Mode::BookList => handle_book_list(key),
        }
    }

    pub fn pending_display(&self) -> String {
        match self.input_style {
            InputStyle::Vi => self.vim.pending_display(),
            InputStyle::Simple => self.simple.pending_display(),
        }
    }

    pub fn take_count(&mut self) -> u32 {
        match self.input_style {
            InputStyle::Vi => self.vim.take_count(),
            InputStyle::Simple => self.simple.take_count(),
        }
    }

    pub fn set_mark(&mut self, c: char, reference: Reference) {
        self.marks.set(c, reference);
    }

    pub fn get_mark(&self, c: char) -> Option<&Reference> {
        self.marks.get(c)
    }
}

impl Default for KeyHandler {
    fn default() -> Self {
        Self::new()
    }
}

/// Handle text input mode (command line, search)
fn handle_text_input(key: KeyEvent) -> Action {
    use crossterm::event::KeyCode;

    match key.code {
        KeyCode::Enter => Action::Confirm,
        KeyCode::Esc => Action::Cancel,
        KeyCode::Backspace => Action::Backspace,
        KeyCode::Char(c) => Action::CharInput(c),
        _ => Action::None,
    }
}

/// Handle download manager mode
fn handle_download(key: KeyEvent) -> Action {
    use crossterm::event::KeyCode;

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

/// Handle book list mode
fn handle_book_list(key: KeyEvent) -> Action {
    use crossterm::event::KeyCode;

    match key.code {
        KeyCode::Char('j') | KeyCode::Down => Action::BookListNext,
        KeyCode::Char('k') | KeyCode::Up => Action::BookListPrev,
        KeyCode::Enter => Action::BookListSelect,
        KeyCode::Char('q') | KeyCode::Esc | KeyCode::Tab => Action::BookListClose,
        _ => Action::None,
    }
}
