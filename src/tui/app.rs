use anyhow::Result;
use std::collections::HashMap;
use std::path::Path;

use crate::config::Config;
use crate::model::{Book, Reference};
use crate::notes::{Note, NoteIndex};
use crate::parse::{GlossIndex, TaggedTranslationIndex, TaggedVerse, TranslationIndex};
use crate::tui::download::DownloadManager;
use crate::tui::event::EventHandler;
use crate::tui::input::{Action, InputStyle, KeyHandler};
use crate::tui::loading;

pub use crate::tui::download::DownloadSourceState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Normal,
    Command,
    Search,
    WordSelect,
    Visual,
    Download,
    BookList,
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
    pub visible_height: usize,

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
    pub show_translation: bool,
    pub show_original: bool,
    pub show_gloss: bool,

    // Gloss data
    pub gloss_index: GlossIndex,

    // Translation data
    pub translation_index: TranslationIndex,
    pub tagged_translation_index: TaggedTranslationIndex,
    pub translation_version: String,

    // Notes
    pub notes_index: NoteIndex,
    pub show_notes: bool,

    // Study notes
    pub show_study_notes: bool,
    pub show_alternate_inline: bool,

    // Preview settings
    pub previews_enabled: bool,
    pub preview_mode_panel: bool,

    // Download manager
    pub download_manager: DownloadManager,

    // Key handler
    pub key_handler: KeyHandler,
}

impl App {
    pub fn new(lib_dir: &Path) -> Result<Self> {
        let config = Config::load_sync();
        let books = loading::load_books(lib_dir)?;
        let concordance = Self::build_concordance(&books);
        let gloss_index = loading::load_glosses(lib_dir);
        let translation_index = TranslationIndex::load(lib_dir);
        let tagged_translation_index = TaggedTranslationIndex::load(lib_dir);
        let notes_index = loading::load_notes(lib_dir);
        let download_manager = DownloadManager::new(lib_dir);

        Ok(Self {
            running: true,
            mode: Mode::Normal,

            books,
            book_index: 0,
            chapter_index: 0,
            verse_index: 0,
            word_index: 0,
            scroll_offset: 0,
            visible_height: 20,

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
            show_translation: true,
            show_original: false,
            show_gloss: false,

            gloss_index,

            translation_index,
            tagged_translation_index,
            translation_version: "kjv".to_string(),

            notes_index,
            show_notes: false,

            show_study_notes: false,
            show_alternate_inline: false,

            previews_enabled: config.previews,
            preview_mode_panel: config.preview_mode == crate::config::PreviewMode::Panel,

            download_manager,

            key_handler: KeyHandler::with_style(config.input_style),
        })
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

                        if let Some(ref lemma) = word.lemma {
                            concordance.entry(lemma.clone()).or_default().push(reference.clone());
                        }

                        if let Some(ref strongs) = word.strongs {
                            concordance.entry(strongs.clone()).or_default().push(reference.clone());
                        }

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
                if action != Action::None {
                    let count = self.key_handler.take_count();
                    self.execute_action_with_count(action, count);
                }
            }
        }
        Ok(())
    }

    pub fn input_style(&self) -> InputStyle {
        self.key_handler.input_style
    }

    pub fn set_input_style(&mut self, style: InputStyle) {
        self.key_handler.input_style = style;
    }

    pub fn pending_keys(&self) -> String {
        self.key_handler.pending_display()
    }

    // Expose download_sources for UI rendering
    pub fn download_sources(&self) -> &[DownloadSourceState] {
        &self.download_manager.sources
    }

    pub fn download_selected(&self) -> usize {
        self.download_manager.selected
    }

    fn execute_action_with_count(&mut self, action: Action, count: u32) {
        match action {
            Action::Quit => self.running = false,

            // Navigation with count support
            Action::NextVerse => (0..count).for_each(|_| self.next_verse()),
            Action::PrevVerse => (0..count).for_each(|_| self.prev_verse()),
            Action::NextChapter => (0..count).for_each(|_| self.next_chapter()),
            Action::PrevChapter => (0..count).for_each(|_| self.prev_chapter()),
            Action::NextBook => (0..count).for_each(|_| self.next_book()),
            Action::PrevBook => (0..count).for_each(|_| self.prev_book()),
            Action::NextWord => (0..count).for_each(|_| self.next_word()),
            Action::PrevWord => (0..count).for_each(|_| self.prev_word()),
            Action::ScrollDown => (0..count).for_each(|_| self.scroll_down()),
            Action::ScrollUp => (0..count).for_each(|_| self.scroll_up()),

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

            // Download manager
            Action::CloseDownload => self.mode = Mode::Normal,
            Action::DownloadNext => self.download_manager.next(),
            Action::DownloadPrev => self.download_manager.prev(),
            Action::DownloadToggle => self.download_manager.toggle(),
            Action::DownloadStart => self.download_manager.download_selected(),
            Action::DownloadAll => self.download_manager.download_all(),
            Action::DownloadSelectAll => self.download_manager.select_all(),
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

    fn ensure_verse_visible(&mut self) {
        let header_lines = 2;
        let verse_line = header_lines + self.verse_index;
        let visible_end = self.scroll_offset + self.visible_height;
        let margin = 2;

        if verse_line < self.scroll_offset + margin {
            self.scroll_offset = verse_line.saturating_sub(margin);
        } else if verse_line + margin >= visible_end {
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
        if let Some(book) = self.current_book() {
            if let Some(next) = self.translation_index.next_version(&self.translation_version, book.id) {
                self.translation_version = next.to_string();
            }
        }
    }

    fn handle_confirm(&mut self) {
        match self.mode {
            Mode::Command => {
                self.execute_command();
                if self.mode == Mode::Command {
                    self.mode = Mode::Normal;
                }
            }
            Mode::Search => {
                self.execute_search();
                self.mode = Mode::Normal;
            }
            Mode::WordSelect => {
                self.show_word_concordance();
            }
            Mode::Visual => {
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
        if self.mode == Mode::Visual {
            self.visual_start = None;
            self.visual_end = None;
        }
        self.mode = Mode::Normal;
        self.command_input.clear();
        self.search_query.clear();
    }

    fn yank_visual_selection(&mut self) {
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
            "e" | "edit" => {
                let ref_str = args.join(" ");
                if let Ok(reference) = ref_str.parse::<Reference>() {
                    self.goto_reference(&reference);
                }
            }
            "q" | "quit" => self.running = false,
            "morph" => self.show_morphology = !self.show_morphology,
            "strongs" | "s" => {
                if args.is_empty() {
                    self.show_strongs = !self.show_strongs;
                } else {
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
            "download" | "dl" => self.open_download(),
            "vi" => self.key_handler.input_style = InputStyle::Vi,
            "simple" | "easy" => self.key_handler.input_style = InputStyle::Simple,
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

        if let Some(refs) = self.concordance.get(strongs) {
            self.search_results = refs.clone();
            self.search_index = 0;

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

    fn open_download(&mut self) {
        self.download_manager.refresh_cache_status();
        self.download_manager.reset_selection();
        self.mode = Mode::Download;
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
        self.concordance_word.as_ref().and_then(|w| self.concordance.get(w))
    }

    pub fn get_gloss(&self, chapter: u16, verse: u16, word_index: usize) -> Option<&crate::parse::WordGloss> {
        let book = self.current_book()?;
        self.gloss_index.get(book.id, chapter, verse, word_index)
    }

    pub fn get_verse_translation(&self, chapter: u16, verse: u16) -> Option<&str> {
        let book = self.current_book()?;
        self.translation_index.get(&self.translation_version, book.id, chapter, verse)
    }

    pub fn get_tagged_verse(&self, chapter: u16, verse: u16) -> Option<&TaggedVerse> {
        let book = self.current_book()?;
        self.tagged_translation_index.get(book.id, chapter, verse)
    }

    pub fn available_versions(&self) -> &[String] {
        if let Some(book) = self.current_book() {
            self.translation_index.versions_for_book(book.id)
        } else {
            &[]
        }
    }

    pub fn current_verse_notes(&self) -> Option<&Vec<Note>> {
        let book = self.current_book()?;
        let chapter = book.chapters.get(self.chapter_index)?;
        let verse = chapter.verses.get(self.verse_index)?;
        self.notes_index.get_verse_notes(book.id, chapter.number, verse.reference.verse)
    }

    pub fn current_verse_has_notes(&self) -> bool {
        self.current_verse_notes().is_some()
    }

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

    pub fn current_verse_has_study_notes(&self) -> bool {
        self.current_study_notes().is_some()
    }

    pub fn get_strongs_notes(&self, strongs: &str) -> Option<&Vec<Note>> {
        self.notes_index.get_strongs_notes(strongs)
    }
}
