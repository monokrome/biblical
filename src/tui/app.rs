use anyhow::Result;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::config::Config;
use crate::model::{Book, BookId, Reference};
use crate::notes::{Note, NoteIndex};
use crate::parse::{ByzantineParser, GlossIndex, LxxParser, NagHammadiParser, OsisParser, Parser, TaggedTranslationIndex, TaggedVerse, TranslationIndex};
use crate::sources::{self, GitSource, Source, SourceInfo};
use crate::tui::event::EventHandler;
use crate::tui::keybindings::{Action, InputStyle, KeyHandler};

// Display is controlled by separate boolean settings:
// - show_translation: whether to show English text
// - show_original: whether to show Hebrew/original text
// - show_gloss: when translation is on, word-by-word (true) vs sentence (false)

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Normal,
    Command,
    Search,
    WordSelect,
    Visual, // Visual mode for selecting verse ranges
    Download,
    BookList,
}

/// State for a downloadable source in the download manager
#[derive(Debug, Clone)]
pub struct DownloadSourceState {
    pub info: SourceInfo,
    pub cached: bool,
    pub selected: bool,
    pub downloading: bool,
    pub progress: Option<u8>,
    pub error: Option<String>,
}

impl DownloadSourceState {
    fn new(info: SourceInfo, cached: bool) -> Self {
        Self {
            info,
            cached,
            selected: false,
            downloading: false,
            progress: None,
            error: None,
        }
    }
}

pub struct App {
    pub running: bool,
    pub mode: Mode,

    // Navigation state
    pub books: Vec<Book>,
    pub book_index: usize,
    pub chapter_index: usize,
    pub verse_index: usize,
    pub word_index: usize,
    pub scroll_offset: usize,
    pub visible_height: usize, // Set during render to enable auto-scroll

    // Book list popup state
    pub book_list_index: usize,

    // Visual mode selection
    pub visual_start: Option<Reference>,
    pub visual_end: Option<Reference>,

    // Command line
    pub command_input: String,
    pub command_cursor: usize,

    // Search
    pub search_query: String,
    pub search_results: Vec<Reference>,
    pub search_index: usize,

    // Concordance
    pub concordance: HashMap<String, Vec<Reference>>,
    pub show_concordance: bool,
    pub concordance_word: Option<String>,

    // Jump history
    pub jump_history: Vec<Reference>,
    pub jump_index: usize,

    // Display options
    pub show_morphology: bool,
    pub show_strongs: bool,
    pub show_translation: bool, // Show English text
    pub show_original: bool,    // Show Hebrew/original text
    pub show_gloss: bool,       // Word-by-word (true) vs sentence translation (false)

    // Gloss data
    pub gloss_index: GlossIndex,

    // Translation data
    pub translation_index: TranslationIndex,
    pub tagged_translation_index: TaggedTranslationIndex, // KJV with per-word Strong's
    pub translation_version: String, // Current version name (e.g., "kjv", "s-pat-m-mey")

    // Notes
    pub notes_index: NoteIndex,
    pub show_notes: bool,

    // Study notes (translator notes, alternate readings)
    pub show_study_notes: bool,
    pub show_alternate_inline: bool, // Show alternate readings inline in text

    // Preview settings (shared across features)
    pub previews_enabled: bool,
    pub preview_mode_panel: bool, // true = panel, false = popup

    // Download manager
    pub download_sources: Vec<DownloadSourceState>,
    pub download_selected: usize,
    lib_dir: PathBuf,

    // Key handler - pub for status line display
    pub key_handler: KeyHandler,
}

impl App {
    pub fn new(lib_dir: &Path) -> Result<Self> {
        let config = Config::load_sync();
        let books = Self::load_books(lib_dir)?;
        let concordance = Self::build_concordance(&books);
        let gloss_index = Self::load_glosses(lib_dir);
        let translation_index = TranslationIndex::load(lib_dir);
        let tagged_translation_index = TaggedTranslationIndex::load(lib_dir);
        let notes_index = Self::load_notes(lib_dir);
        let download_sources = Self::init_download_sources(lib_dir);

        Ok(Self {
            running: true,
            mode: Mode::Normal,

            books,
            book_index: 0,
            chapter_index: 0,
            verse_index: 0,
            word_index: 0,
            scroll_offset: 0,
            visible_height: 20, // Will be updated during render

            book_list_index: 0,

            visual_start: None,
            visual_end: None,

            command_input: String::new(),
            command_cursor: 0,

            search_query: String::new(),
            search_results: Vec::new(),
            search_index: 0,

            concordance,
            show_concordance: false,
            concordance_word: None,

            jump_history: Vec::new(),
            jump_index: 0,

            show_morphology: false,
            show_strongs: false,
            show_translation: true,  // Default to showing English
            show_original: false,    // Default to not showing Hebrew interlinear
            show_gloss: false,       // Default to sentence translation (normal Bible reading)

            gloss_index,

            translation_index,
            tagged_translation_index,
            translation_version: "kjv".to_string(), // Default to KJV

            notes_index,
            show_notes: false,

            show_study_notes: false,
            show_alternate_inline: false,

            previews_enabled: config.previews,
            preview_mode_panel: config.preview_mode == crate::config::PreviewMode::Panel,

            download_sources,
            download_selected: 0,
            lib_dir: lib_dir.to_path_buf(),

            key_handler: KeyHandler::with_style(config.input_style),
        })
    }

    fn init_download_sources(lib_dir: &Path) -> Vec<DownloadSourceState> {
        sources::all_sources()
            .into_iter()
            .map(|info| {
                let cached = lib_dir.join(&info.name).join(".git").exists();
                DownloadSourceState::new(info, cached)
            })
            .collect()
    }

    fn load_books(lib_dir: &Path) -> Result<Vec<Book>> {
        // Use HashMap for deduplication - first source wins for each BookId
        let mut book_map: HashMap<BookId, Book> = HashMap::new();

        // Load Hebrew Bible from OSHB (primary OT source)
        let oshb_path = lib_dir.join("oshb/wlc");
        if oshb_path.exists() {
            let parser = OsisParser::new();
            match parser.parse_directory(&oshb_path) {
                Ok(parsed) => {
                    tracing::info!("Loaded {} OT books from OSHB", parsed.len());
                    for book in parsed {
                        book_map.entry(book.id).or_insert(book);
                    }
                }
                Err(e) => tracing::warn!("Failed to load OSHB: {}", e),
            }
        }

        // Load Greek NT from Byzantine (primary NT source)
        let byzantine_parser = ByzantineParser::new();
        match byzantine_parser.parse_directory(lib_dir) {
            Ok(parsed) => {
                tracing::info!("Loaded {} NT books from Byzantine", parsed.len());
                for book in parsed {
                    book_map.entry(book.id).or_insert(book);
                }
            }
            Err(e) => tracing::warn!("Failed to load Byzantine: {}", e),
        }

        // Load LXX (Septuagint) - adds deuterocanonical books not in OSHB
        let lxx_parser = LxxParser::new();
        match lxx_parser.parse_directory(lib_dir) {
            Ok(parsed) => {
                let before = book_map.len();
                for book in parsed {
                    book_map.entry(book.id).or_insert(book);
                }
                tracing::info!("Added {} books from LXX", book_map.len() - before);
            }
            Err(e) => tracing::warn!("Failed to load LXX: {}", e),
        }

        // Load Nag Hammadi texts
        let nh_parser = NagHammadiParser::new();
        match nh_parser.parse_directory(lib_dir) {
            Ok(parsed) => {
                tracing::info!("Loaded {} Nag Hammadi texts", parsed.len());
                for book in parsed {
                    book_map.entry(book.id).or_insert(book);
                }
            }
            Err(e) => tracing::warn!("Failed to load Nag Hammadi: {}", e),
        }

        // Extract and sort chronologically
        let mut books: Vec<Book> = book_map.into_values().collect();
        books.sort_by_key(|b| book_order(&b.id));

        tracing::info!("Total: {} unique books", books.len());
        Ok(books)
    }

    fn load_glosses(lib_dir: &Path) -> GlossIndex {
        let gloss_path = lib_dir.join("open-hebrew-bible/BHSA-with-extended-features.csv.zip");
        if gloss_path.exists() {
            match GlossIndex::load_from_zip(&gloss_path) {
                Ok(index) => {
                    tracing::info!("Loaded {} glosses", index.len());
                    return index;
                }
                Err(e) => {
                    tracing::warn!("Failed to load glosses: {}", e);
                }
            }
        }
        GlossIndex::new()
    }

    fn load_notes(_lib_dir: &Path) -> NoteIndex {
        // Notes are stored relative to the binary/working directory, not lib_dir
        let notes_path = Path::new("notes");
        if notes_path.exists() {
            let index = crate::notes::load_notes(notes_path);
            tracing::info!("Loaded {} notes", index.len());
            index
        } else {
            NoteIndex::default()
        }
    }

    fn build_concordance(books: &[Book]) -> HashMap<String, Vec<Reference>> {
        let mut concordance: HashMap<String, Vec<Reference>> = HashMap::new();

        for book in books {
            for chapter in &book.chapters {
                for verse in &chapter.verses {
                    for (word_idx, word) in verse.words.iter().enumerate() {
                        let reference = Reference::with_word(
                            verse.reference.book,
                            verse.reference.chapter,
                            verse.reference.verse,
                            word_idx as u16,
                        );

                        // Index by lemma if available
                        if let Some(ref lemma) = word.lemma {
                            concordance
                                .entry(lemma.clone())
                                .or_default()
                                .push(reference.clone());
                        }

                        // Index by Strong's number
                        if let Some(ref strongs) = word.strongs {
                            concordance
                                .entry(strongs.clone())
                                .or_default()
                                .push(reference.clone());
                        }

                        // Index by lowercase text
                        let text_key = word.text.to_lowercase();
                        concordance.entry(text_key).or_default().push(reference);
                    }
                }
            }
        }

        concordance
    }

    pub fn handle_events(&mut self, events: &EventHandler) -> Result<()> {
        if let Some(event) = events.next()? {
            if let crossterm::event::Event::Key(key) = event {
                let action = self.key_handler.handle(key, self.mode);
                // Only consume count when we have an actual action
                if action != Action::None {
                    let count = self.key_handler.take_count();
                    self.execute_action_with_count(action, count);
                }
            }
        }
        Ok(())
    }

    /// Get input style for display
    pub fn input_style(&self) -> InputStyle {
        self.key_handler.input_style
    }

    /// Set input style
    pub fn set_input_style(&mut self, style: InputStyle) {
        self.key_handler.input_style = style;
    }

    /// Get pending key display for status line
    pub fn pending_keys(&self) -> String {
        self.key_handler.pending_display()
    }

    fn execute_action_with_count(&mut self, action: Action, count: u32) {
        match action {
            Action::Quit => self.running = false,

            // Navigation with count support
            Action::NextVerse => {
                for _ in 0..count {
                    self.next_verse();
                }
            }
            Action::PrevVerse => {
                for _ in 0..count {
                    self.prev_verse();
                }
            }
            Action::NextChapter => {
                for _ in 0..count {
                    self.next_chapter();
                }
            }
            Action::PrevChapter => {
                for _ in 0..count {
                    self.prev_chapter();
                }
            }
            Action::NextBook => {
                for _ in 0..count {
                    self.next_book();
                }
            }
            Action::PrevBook => {
                for _ in 0..count {
                    self.prev_book();
                }
            }
            Action::NextWord => {
                for _ in 0..count {
                    self.next_word();
                }
            }
            Action::PrevWord => {
                for _ in 0..count {
                    self.prev_word();
                }
            }
            Action::ScrollDown => {
                for _ in 0..count {
                    self.scroll_down();
                }
            }
            Action::ScrollUp => {
                for _ in 0..count {
                    self.scroll_up();
                }
            }

            Action::FirstVerse => self.first_verse(),
            Action::LastVerse => self.last_verse(),
            Action::PageDown => self.page_down(),
            Action::PageUp => self.page_up(),
            Action::EnterCommand => self.enter_command_mode(),
            Action::EnterSearch => self.enter_search_mode(),
            Action::EnterSearchBackward => self.enter_search_mode(),
            Action::SelectWord => self.toggle_word_mode(),
            Action::ShowConcordance => self.show_word_concordance(),
            Action::ToggleMorphology => self.show_morphology = !self.show_morphology,
            Action::ToggleTranslation => self.show_translation = !self.show_translation,
            Action::ToggleOriginal => self.show_original = !self.show_original,
            Action::ToggleGloss => self.show_gloss = !self.show_gloss,
            Action::EnableTranslation => self.show_translation = true,
            Action::DisableTranslation => self.show_translation = false,
            Action::EnableOriginal => self.show_original = true,
            Action::DisableOriginal => self.show_original = false,
            Action::EnableGloss => self.show_gloss = true,
            Action::DisableGloss => self.show_gloss = false,
            Action::ToggleNotes => self.show_notes = !self.show_notes,
            Action::ToggleConcordance => self.show_concordance = !self.show_concordance,
            Action::ToggleStrongs => self.show_strongs = !self.show_strongs,
            Action::ToggleStudyNotes => self.show_study_notes = !self.show_study_notes,
            Action::ToggleStudyNotesPanel => self.preview_mode_panel = !self.preview_mode_panel,
            Action::ToggleAlternateInline => self.show_alternate_inline = !self.show_alternate_inline,
            Action::EnableNotes => self.show_notes = true,
            Action::DisableNotes => self.show_notes = false,
            Action::EnableConcordance => self.show_concordance = true,
            Action::DisableConcordance => self.show_concordance = false,
            Action::EnableStrongs => self.show_strongs = true,
            Action::DisableStrongs => self.show_strongs = false,
            Action::OpenBookList => self.open_book_list(),
            Action::BookListNext => self.book_list_next(),
            Action::BookListPrev => self.book_list_prev(),
            Action::BookListSelect => self.book_list_select(),
            Action::BookListClose => self.close_book_list(),
            Action::Confirm => self.handle_confirm(),
            Action::Cancel => self.handle_cancel(),
            Action::CharInput(c) => self.handle_char_input(c),
            Action::Backspace => self.handle_backspace(),
            Action::JumpBack => self.jump_back(),
            Action::JumpForward => self.jump_forward(),
            Action::NextSearchResult => self.next_search_result(),
            Action::PrevSearchResult => self.prev_search_result(),
            Action::ToggleTranslationVersion => self.toggle_translation_version(),

            // Vim-specific actions
            Action::SetMark(c) => self.set_mark(c),
            Action::JumpToMark(c) => self.jump_to_mark(c),
            Action::EnterVisual => self.enter_visual_mode(),
            Action::YankReference => self.yank_reference(),
            Action::YankVerseText => self.yank_verse_text(),

            // Download manager (opened via :download command)
            Action::CloseDownload => self.close_download(),
            Action::DownloadNext => self.download_next(),
            Action::DownloadPrev => self.download_prev(),
            Action::DownloadToggle => self.download_toggle(),
            Action::DownloadStart => self.download_start(),
            Action::DownloadAll => self.download_all(),
            Action::DownloadSelectAll => self.download_select_all(),
            Action::None => {}
        }
    }

    // Navigation methods
    fn next_verse(&mut self) {
        if let Some(book) = self.books.get(self.book_index) {
            if let Some(chapter) = book.chapters.get(self.chapter_index) {
                if self.verse_index + 1 < chapter.verses.len() {
                    self.verse_index += 1;
                } else {
                    self.next_chapter();
                    self.verse_index = 0;
                }
            }
        }
        self.ensure_verse_visible();
    }

    fn prev_verse(&mut self) {
        if self.verse_index > 0 {
            self.verse_index -= 1;
        } else {
            self.prev_chapter();
            if let Some(book) = self.books.get(self.book_index) {
                if let Some(chapter) = book.chapters.get(self.chapter_index) {
                    self.verse_index = chapter.verses.len().saturating_sub(1);
                }
            }
        }
        self.ensure_verse_visible();
    }

    fn next_chapter(&mut self) {
        if let Some(book) = self.books.get(self.book_index) {
            if self.chapter_index + 1 < book.chapters.len() {
                self.chapter_index += 1;
                self.verse_index = 0;
            } else {
                self.next_book();
                self.chapter_index = 0;
                self.verse_index = 0;
            }
        }
        self.scroll_offset = 0;
    }

    fn prev_chapter(&mut self) {
        if self.chapter_index > 0 {
            self.chapter_index -= 1;
            self.verse_index = 0;
        } else {
            self.prev_book();
            if let Some(book) = self.books.get(self.book_index) {
                self.chapter_index = book.chapters.len().saturating_sub(1);
                self.verse_index = 0;
            }
        }
        self.scroll_offset = 0;
    }

    fn next_book(&mut self) {
        if self.book_index + 1 < self.books.len() {
            self.save_jump();
            self.book_index += 1;
            self.chapter_index = 0;
            self.verse_index = 0;
        }
    }

    fn prev_book(&mut self) {
        if self.book_index > 0 {
            self.save_jump();
            self.book_index -= 1;
            self.chapter_index = 0;
            self.verse_index = 0;
        }
    }

    fn first_verse(&mut self) {
        self.verse_index = 0;
    }

    fn last_verse(&mut self) {
        if let Some(book) = self.books.get(self.book_index) {
            if let Some(chapter) = book.chapters.get(self.chapter_index) {
                self.verse_index = chapter.verses.len().saturating_sub(1);
            }
        }
    }

    fn next_word(&mut self) {
        if let Some(verse) = self.current_verse() {
            if self.word_index + 1 < verse.words.len() {
                self.word_index += 1;
            }
        }
    }

    fn prev_word(&mut self) {
        if self.word_index > 0 {
            self.word_index -= 1;
        }
    }

    fn scroll_down(&mut self) {
        self.scroll_offset = self.scroll_offset.saturating_add(1);
    }

    fn scroll_up(&mut self) {
        self.scroll_offset = self.scroll_offset.saturating_sub(1);
    }

    /// Ensure the current verse is visible by adjusting scroll_offset
    fn ensure_verse_visible(&mut self) {
        // Header takes 2 lines (title + blank line)
        let header_lines = 2;
        // Verse N is at line (header_lines + verse_index)
        let verse_line = header_lines + self.verse_index;

        // Visible window: scroll_offset to (scroll_offset + visible_height - 1)
        let visible_end = self.scroll_offset + self.visible_height;

        // Keep margin from edges
        let margin = 2;

        if verse_line < self.scroll_offset + margin {
            // Verse is above visible area (or too close to top)
            self.scroll_offset = verse_line.saturating_sub(margin);
        } else if verse_line + margin >= visible_end {
            // Verse is below visible area (or too close to bottom)
            self.scroll_offset = (verse_line + margin + 1).saturating_sub(self.visible_height);
        }
    }

    fn page_down(&mut self) {
        self.scroll_offset = self.scroll_offset.saturating_add(20);
    }

    fn page_up(&mut self) {
        self.scroll_offset = self.scroll_offset.saturating_sub(20);
    }

    // Mode methods
    fn enter_command_mode(&mut self) {
        self.mode = Mode::Command;
        self.command_input.clear();
        self.command_cursor = 0;
    }

    fn enter_search_mode(&mut self) {
        self.mode = Mode::Search;
        self.search_query.clear();
    }

    fn toggle_word_mode(&mut self) {
        if self.mode == Mode::WordSelect {
            self.mode = Mode::Normal;
        } else {
            self.mode = Mode::WordSelect;
            self.word_index = 0;

            // In sentence mode, switch to gloss mode so individual words are visible
            // This allows the user to see which word is selected
            if self.show_translation && !self.show_gloss {
                self.show_gloss = true;
            }
        }
    }

    fn open_book_list(&mut self) {
        self.book_list_index = self.book_index;
        self.mode = Mode::BookList;
    }

    fn close_book_list(&mut self) {
        self.mode = Mode::Normal;
    }

    // Vim-specific methods
    fn set_mark(&mut self, c: char) {
        if let Some(reference) = self.current_reference() {
            self.key_handler.set_mark(c, reference);
        }
    }

    fn jump_to_mark(&mut self, c: char) {
        if let Some(reference) = self.key_handler.get_mark(c).cloned() {
            self.goto_reference(&reference);
        }
    }

    fn enter_visual_mode(&mut self) {
        self.visual_start = self.current_reference();
        self.visual_end = self.visual_start.clone();
        self.mode = Mode::Visual;
    }

    fn yank_reference(&mut self) {
        if let Some(reference) = self.current_reference() {
            let text = reference.to_string();
            self.copy_to_clipboard(&text);
        }
    }

    fn yank_verse_text(&mut self) {
        if let Some(verse) = self.current_verse() {
            let text = verse.plain_text();
            self.copy_to_clipboard(&text);
        }
    }

    fn copy_to_clipboard(&self, text: &str) {
        // Use OSC 52 escape sequence for clipboard (works in most modern terminals)
        use std::io::Write;
        let encoded = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, text);
        let _ = write!(std::io::stdout(), "\x1b]52;c;{}\x07", encoded);
        let _ = std::io::stdout().flush();
    }

    fn book_list_next(&mut self) {
        if self.book_list_index + 1 < self.books.len() {
            self.book_list_index += 1;
        }
    }

    fn book_list_prev(&mut self) {
        if self.book_list_index > 0 {
            self.book_list_index -= 1;
        }
    }

    fn book_list_select(&mut self) {
        if self.book_list_index < self.books.len() {
            self.save_jump();
            self.book_index = self.book_list_index;
            self.chapter_index = 0;
            self.verse_index = 0;
            self.mode = Mode::Normal;
        }
    }

    fn toggle_translation_version(&mut self) {
        // Cycle to next available version for current book
        if let Some(book) = self.current_book() {
            if let Some(next) = self
                .translation_index
                .next_version(&self.translation_version, book.id)
            {
                self.translation_version = next.to_string();
            }
        }
    }

    fn handle_confirm(&mut self) {
        match self.mode {
            Mode::Command => {
                self.execute_command();
                self.mode = Mode::Normal;
            }
            Mode::Search => {
                self.execute_search();
                self.mode = Mode::Normal;
            }
            Mode::WordSelect => {
                self.show_word_concordance();
            }
            Mode::Visual => {
                // Yank selected range and return to normal
                self.yank_visual_selection();
                self.mode = Mode::Normal;
            }
            Mode::BookList => {
                self.book_list_select();
            }
            Mode::Normal | Mode::Download => {}
        }
    }

    fn handle_cancel(&mut self) {
        // Clear visual selection if in visual mode
        if self.mode == Mode::Visual {
            self.visual_start = None;
            self.visual_end = None;
        }
        self.mode = Mode::Normal;
        self.command_input.clear();
        self.search_query.clear();
    }

    fn yank_visual_selection(&mut self) {
        // For now, yank the current verse. Full range selection TBD.
        if let Some(verse) = self.current_verse() {
            let text = verse.plain_text();
            self.copy_to_clipboard(&text);
        }
        self.visual_start = None;
        self.visual_end = None;
    }

    fn handle_char_input(&mut self, c: char) {
        match self.mode {
            Mode::Command => {
                self.command_input.insert(self.command_cursor, c);
                self.command_cursor += 1;
            }
            Mode::Search => {
                self.search_query.push(c);
            }
            _ => {}
        }
    }

    fn handle_backspace(&mut self) {
        match self.mode {
            Mode::Command => {
                if self.command_cursor > 0 {
                    self.command_cursor -= 1;
                    self.command_input.remove(self.command_cursor);
                }
            }
            Mode::Search => {
                self.search_query.pop();
            }
            _ => {}
        }
    }

    fn execute_command(&mut self) {
        let cmd = self.command_input.trim();
        let mut parts = cmd.split_whitespace();
        let verb = parts.next().unwrap_or("");
        let args: Vec<&str> = parts.collect();

        match verb {
            // Navigation
            "e" | "edit" => {
                let ref_str = args.join(" ");
                if let Ok(reference) = ref_str.parse::<Reference>() {
                    self.goto_reference(&reference);
                }
            }

            // Quit
            "q" | "quit" => self.running = false,

            // Display toggles
            "morph" => self.show_morphology = !self.show_morphology,
            "strongs" | "s" => {
                if args.is_empty() {
                    // Toggle Strong's display
                    self.show_strongs = !self.show_strongs;
                } else {
                    // Search for Strong's number (e.g., :strongs G3056 or :s H1234)
                    let strongs_num = args[0].to_uppercase();
                    self.search_strongs(&strongs_num);
                }
            }
            "translation" | "trans" => self.show_translation = !self.show_translation,
            "original" | "orig" => self.show_original = !self.show_original,
            "gloss" => self.show_gloss = !self.show_gloss,
            "interlinear" => {
                self.show_translation = true;
                self.show_original = true;
            }

            // Translation versions
            "kjv" => self.translation_version = "kjv".to_string(),
            "web" => self.translation_version = "web".to_string(),
            "version" | "v" => {
                let version = args.join(" ");
                if !version.is_empty() {
                    self.translation_version = version;
                }
            }
            "versions" => {
                if let Some(book) = self.current_book() {
                    let versions = self.translation_index.versions_for_book(book.id);
                    tracing::info!("Available versions for {}: {:?}", book.title, versions);
                }
            }

            // Managers
            "download" | "dl" => self.open_download(),

            // Input style
            "vi" => self.key_handler.input_style = InputStyle::Vi,
            "simple" | "easy" => self.key_handler.input_style = InputStyle::Simple,

            // Debug
            "marks" => tracing::info!("Marks: currently stored in key_handler"),

            _ => {}
        }
    }

    fn execute_search(&mut self) {
        self.search_results.clear();
        let query = self.search_query.to_lowercase();

        for book in &self.books {
            for chapter in &book.chapters {
                for verse in &chapter.verses {
                    let text = verse.plain_text().to_lowercase();
                    if text.contains(&query) {
                        self.search_results.push(verse.reference.clone());
                    }
                }
            }
        }

        self.search_index = 0;
        if !self.search_results.is_empty() {
            self.goto_reference(&self.search_results[0].clone());
        }
    }

    fn next_search_result(&mut self) {
        if !self.search_results.is_empty() {
            self.search_index = (self.search_index + 1) % self.search_results.len();
            let reference = self.search_results[self.search_index].clone();
            self.goto_reference(&reference);
        }
    }

    fn prev_search_result(&mut self) {
        if !self.search_results.is_empty() {
            self.search_index = if self.search_index == 0 {
                self.search_results.len() - 1
            } else {
                self.search_index - 1
            };
            let reference = self.search_results[self.search_index].clone();
            self.goto_reference(&reference);
        }
    }

    fn show_word_concordance(&mut self) {
        if let Some(word) = self.current_word() {
            let key = word
                .lemma
                .clone()
                .or_else(|| word.strongs.clone())
                .unwrap_or_else(|| word.text.to_lowercase());

            self.search_strongs(&key);
        }
    }

    fn search_strongs(&mut self, strongs: &str) {
        self.concordance_word = Some(strongs.to_string());
        self.show_concordance = true;

        // Also populate search results for n/N navigation
        if let Some(refs) = self.concordance.get(strongs) {
            self.search_results = refs.clone();
            self.search_index = 0;

            // Jump to first result
            if let Some(first) = refs.first().cloned() {
                self.goto_reference(&first);
            }
        } else {
            self.search_results.clear();
        }
    }

    // Jump history
    fn save_jump(&mut self) {
        if let Some(book) = self.books.get(self.book_index) {
            if let Some(chapter) = book.chapters.get(self.chapter_index) {
                if let Some(verse) = chapter.verses.get(self.verse_index) {
                    self.jump_history.truncate(self.jump_index);
                    self.jump_history.push(verse.reference.clone());
                    self.jump_index = self.jump_history.len();
                }
            }
        }
    }

    fn jump_back(&mut self) {
        if self.jump_index > 0 {
            self.jump_index -= 1;
            if let Some(reference) = self.jump_history.get(self.jump_index).cloned() {
                self.goto_reference_no_save(&reference);
            }
        }
    }

    fn jump_forward(&mut self) {
        if self.jump_index + 1 < self.jump_history.len() {
            self.jump_index += 1;
            if let Some(reference) = self.jump_history.get(self.jump_index).cloned() {
                self.goto_reference_no_save(&reference);
            }
        }
    }

    pub fn goto_reference(&mut self, reference: &Reference) {
        self.save_jump();
        self.goto_reference_no_save(reference);
    }

    fn goto_reference_no_save(&mut self, reference: &Reference) {
        for (i, book) in self.books.iter().enumerate() {
            if book.id == reference.book {
                self.book_index = i;
                self.chapter_index = reference.chapter.saturating_sub(1) as usize;
                self.verse_index = reference.verse.saturating_sub(1) as usize;
                if let Some(word) = reference.word {
                    self.word_index = word as usize;
                }
                break;
            }
        }
    }

    // Accessors
    pub fn current_book(&self) -> Option<&Book> {
        self.books.get(self.book_index)
    }

    pub fn current_verse(&self) -> Option<&crate::model::Verse> {
        self.books
            .get(self.book_index)?
            .chapters
            .get(self.chapter_index)?
            .verses
            .get(self.verse_index)
    }

    pub fn current_word(&self) -> Option<&crate::model::Word> {
        self.current_verse()?.words.get(self.word_index)
    }

    pub fn current_reference(&self) -> Option<Reference> {
        self.current_verse().map(|v| v.reference.clone())
    }

    pub fn concordance_results(&self) -> Option<&Vec<Reference>> {
        self.concordance_word
            .as_ref()
            .and_then(|w| self.concordance.get(w))
    }

    /// Get the gloss for a word at a specific position in the current book
    pub fn get_gloss(
        &self,
        chapter: u16,
        verse: u16,
        word_index: usize,
    ) -> Option<&crate::parse::WordGloss> {
        let book = self.current_book()?;
        self.gloss_index.get(book.id, chapter, verse, word_index)
    }

    /// Get the sentence translation for a verse using current translation version
    pub fn get_verse_translation(&self, chapter: u16, verse: u16) -> Option<&str> {
        let book = self.current_book()?;
        self.translation_index
            .get(&self.translation_version, book.id, chapter, verse)
    }

    /// Get a tagged verse with per-word Strong's numbers (KJV only)
    pub fn get_tagged_verse(&self, chapter: u16, verse: u16) -> Option<&TaggedVerse> {
        let book = self.current_book()?;
        self.tagged_translation_index.get(book.id, chapter, verse)
    }

    /// Get available translation versions for current book
    pub fn available_versions(&self) -> &[String] {
        if let Some(book) = self.current_book() {
            self.translation_index.versions_for_book(book.id)
        } else {
            &[]
        }
    }

    /// Get notes for the current verse
    pub fn current_verse_notes(&self) -> Option<&Vec<Note>> {
        let book = self.current_book()?;
        let chapter = book.chapters.get(self.chapter_index)?;
        let verse = chapter.verses.get(self.verse_index)?;
        self.notes_index
            .get_verse_notes(book.id, chapter.number, verse.reference.verse)
    }

    /// Check if current verse has notes
    pub fn current_verse_has_notes(&self) -> bool {
        self.current_verse_notes().is_some()
    }

    /// Get study notes (translator notes) for the current verse
    pub fn current_study_notes(&self) -> Option<&Vec<crate::parse::StudyNote>> {
        let book = self.current_book()?;
        let chapter = book.chapters.get(self.chapter_index)?;
        let verse = chapter.verses.get(self.verse_index)?;
        let tagged = self.tagged_translation_index.get(book.id, chapter.number, verse.reference.verse)?;
        if tagged.notes.is_empty() {
            None
        } else {
            Some(&tagged.notes)
        }
    }

    /// Check if current verse has study notes
    pub fn current_verse_has_study_notes(&self) -> bool {
        self.current_study_notes().is_some()
    }

    /// Get notes for a Strong's number
    pub fn get_strongs_notes(&self, strongs: &str) -> Option<&Vec<Note>> {
        self.notes_index.get_strongs_notes(strongs)
    }

    // Download manager methods
    fn open_download(&mut self) {
        // Refresh cache status before showing
        for source in &mut self.download_sources {
            source.cached = self.lib_dir.join(&source.info.name).join(".git").exists();
        }
        self.mode = Mode::Download;
        self.download_selected = 0;
    }

    fn close_download(&mut self) {
        self.mode = Mode::Normal;
    }

    fn download_next(&mut self) {
        if self.download_selected + 1 < self.download_sources.len() {
            self.download_selected += 1;
        }
    }

    fn download_prev(&mut self) {
        if self.download_selected > 0 {
            self.download_selected -= 1;
        }
    }

    fn download_toggle(&mut self) {
        if let Some(source) = self.download_sources.get_mut(self.download_selected) {
            if !source.cached {
                source.selected = !source.selected;
            }
        }
    }

    fn download_select_all(&mut self) {
        let any_unselected = self
            .download_sources
            .iter()
            .any(|s| !s.cached && !s.selected);

        for source in &mut self.download_sources {
            if !source.cached {
                source.selected = any_unselected;
            }
        }
    }

    fn download_start(&mut self) {
        // Download only selected sources
        let to_download: Vec<_> = self
            .download_sources
            .iter()
            .filter(|s| s.selected && !s.cached)
            .map(|s| s.info.clone())
            .collect();

        for info in to_download {
            self.do_download(&info);
        }
    }

    fn download_all(&mut self) {
        // Download all uncached sources
        let to_download: Vec<_> = self
            .download_sources
            .iter()
            .filter(|s| !s.cached)
            .map(|s| s.info.clone())
            .collect();

        for info in to_download {
            self.do_download(&info);
        }
    }

    fn do_download(&mut self, info: &SourceInfo) {
        let dest = self.lib_dir.join(&info.name);
        let git_source = GitSource::new(info.clone());

        // Mark as downloading
        if let Some(source) = self
            .download_sources
            .iter_mut()
            .find(|s| s.info.name == info.name)
        {
            source.downloading = true;
            source.error = None;
        }

        // Perform download (blocking)
        match git_source.fetch(&dest) {
            Ok(()) => {
                if let Some(source) = self
                    .download_sources
                    .iter_mut()
                    .find(|s| s.info.name == info.name)
                {
                    source.cached = true;
                    source.selected = false;
                    source.downloading = false;
                }
                tracing::info!("Downloaded {}", info.name);
            }
            Err(e) => {
                if let Some(source) = self
                    .download_sources
                    .iter_mut()
                    .find(|s| s.info.name == info.name)
                {
                    source.downloading = false;
                    source.error = Some(e.to_string());
                }
                tracing::error!("Failed to download {}: {}", info.name, e);
            }
        }
    }
}

fn book_order(id: &BookId) -> u8 {
    match id {
        BookId::Genesis => 1,
        BookId::Exodus => 2,
        BookId::Leviticus => 3,
        BookId::Numbers => 4,
        BookId::Deuteronomy => 5,
        BookId::Joshua => 6,
        BookId::Judges => 7,
        BookId::Ruth => 8,
        BookId::Samuel1 => 9,
        BookId::Samuel2 => 10,
        BookId::Kings1 => 11,
        BookId::Kings2 => 12,
        BookId::Chronicles1 => 13,
        BookId::Chronicles2 => 14,
        BookId::Ezra => 15,
        BookId::Nehemiah => 16,
        BookId::Esther => 17,
        BookId::Job => 18,
        BookId::Psalms => 19,
        BookId::Proverbs => 20,
        BookId::Ecclesiastes => 21,
        BookId::SongOfSolomon => 22,
        BookId::Isaiah => 23,
        BookId::Jeremiah => 24,
        BookId::Lamentations => 25,
        BookId::Ezekiel => 26,
        BookId::Daniel => 27,
        BookId::Hosea => 28,
        BookId::Joel => 29,
        BookId::Amos => 30,
        BookId::Obadiah => 31,
        BookId::Jonah => 32,
        BookId::Micah => 33,
        BookId::Nahum => 34,
        BookId::Habakkuk => 35,
        BookId::Zephaniah => 36,
        BookId::Haggai => 37,
        BookId::Zechariah => 38,
        BookId::Malachi => 39,

        // New Testament (starting at 40)
        BookId::Matthew => 40,
        BookId::Mark => 41,
        BookId::Luke => 42,
        BookId::John => 43,
        BookId::Acts => 44,
        BookId::Romans => 45,
        BookId::Corinthians1 => 46,
        BookId::Corinthians2 => 47,
        BookId::Galatians => 48,
        BookId::Ephesians => 49,
        BookId::Philippians => 50,
        BookId::Colossians => 51,
        BookId::Thessalonians1 => 52,
        BookId::Thessalonians2 => 53,
        BookId::Timothy1 => 54,
        BookId::Timothy2 => 55,
        BookId::Titus => 56,
        BookId::Philemon => 57,
        BookId::Hebrews => 58,
        BookId::James => 59,
        BookId::Peter1 => 60,
        BookId::Peter2 => 61,
        BookId::John1 => 62,
        BookId::John2 => 63,
        BookId::John3 => 64,
        BookId::Jude => 65,
        BookId::Revelation => 66,

        // Nag Hammadi (Codex order, starting at 100)
        BookId::PrayerOfApostlePaul => 101,
        BookId::ApocryphonOfJames => 102,
        BookId::GospelOfTruth => 103,
        BookId::TreatiseOnResurrection => 104,
        BookId::TripartiteTractate => 105,
        BookId::ApocryphonOfJohn => 106,
        BookId::GospelOfThomas => 107,
        BookId::GospelOfPhilip => 108,
        BookId::HypostasisOfArchons => 109,
        BookId::OnOriginOfWorld => 110,
        BookId::ExegesisOnSoul => 111,
        BookId::BookOfThomasContender => 112,
        BookId::GospelOfEgyptians => 113,
        BookId::EugnostosBlessed => 114,
        BookId::SophiaOfJesusChrist => 115,
        BookId::DialogueOfSavior => 116,
        BookId::ApocalypseOfPaul => 117,
        BookId::FirstApocalypseOfJames => 118,
        BookId::SecondApocalypseOfJames => 119,
        BookId::ApocalypseOfAdam => 120,
        BookId::ActsOfPeterTwelveApostles => 121,
        BookId::ThunderPerfectMind => 122,
        BookId::AuthoritativeTeaching => 123,
        BookId::ConceptOfGreatPower => 124,
        BookId::DiscourseOnEighthNinth => 125,
        BookId::PrayerOfThanksgiving => 126,
        BookId::AsclepiusExcerpt => 127,
        BookId::ParaphraseOfShem => 128,
        BookId::SecondTreatiseGreatSeth => 129,
        BookId::ApocalypseOfPeter => 130,
        BookId::TeachingsOfSilvanus => 131,
        BookId::ThreeStelesSeth => 132,
        BookId::Zostrianos => 133,
        BookId::LetterOfPeterToPhilip => 134,
        BookId::Melchizedek => 135,
        BookId::ThoughtOfNorea => 136,
        BookId::TestimonyOfTruth => 137,
        BookId::Marsanes => 138,
        BookId::InterpretationOfKnowledge => 139,
        BookId::ValentinianExposition => 140,
        BookId::Allogenes => 141,
        BookId::Hypsiphrone => 142,
        BookId::SentencesOfSextus => 143,
        BookId::TrimorphicProtennoia => 144,
        BookId::GospelOfMary => 150,
        BookId::PistisSOphia => 151,

        _ => 200,
    }
}
