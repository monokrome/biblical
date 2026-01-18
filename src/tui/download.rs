use std::path::{Path, PathBuf};

use crate::sources::{self, GitSource, Source, SourceInfo};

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
    pub fn new(info: SourceInfo, cached: bool) -> Self {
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

/// Download manager state and operations
pub struct DownloadManager {
    pub sources: Vec<DownloadSourceState>,
    pub selected: usize,
    lib_dir: PathBuf,
}

impl DownloadManager {
    pub fn new(lib_dir: &Path) -> Self {
        let sources = sources::all_sources()
            .into_iter()
            .map(|info| {
                let cached = lib_dir.join(&info.name).join(".git").exists();
                DownloadSourceState::new(info, cached)
            })
            .collect();

        Self {
            sources,
            selected: 0,
            lib_dir: lib_dir.to_path_buf(),
        }
    }

    pub fn refresh_cache_status(&mut self) {
        for source in &mut self.sources {
            source.cached = self.lib_dir.join(&source.info.name).join(".git").exists();
        }
    }

    pub fn reset_selection(&mut self) {
        self.selected = 0;
    }

    pub fn next(&mut self) {
        if self.selected + 1 < self.sources.len() {
            self.selected += 1;
        }
    }

    pub fn prev(&mut self) {
        if self.selected > 0 {
            self.selected -= 1;
        }
    }

    pub fn toggle(&mut self) {
        if let Some(source) = self.sources.get_mut(self.selected) {
            if !source.cached {
                source.selected = !source.selected;
            }
        }
    }

    pub fn select_all(&mut self) {
        let any_unselected = self
            .sources
            .iter()
            .any(|s| !s.cached && !s.selected);

        for source in &mut self.sources {
            if !source.cached {
                source.selected = any_unselected;
            }
        }
    }

    pub fn download_selected(&mut self) {
        let selected_infos: Vec<SourceInfo> = self
            .sources
            .iter()
            .filter(|s| s.selected && !s.cached)
            .map(|s| s.info.clone())
            .collect();

        for info in selected_infos {
            self.do_download(&info);
        }
    }

    pub fn download_all(&mut self) {
        let uncached_infos: Vec<SourceInfo> = self
            .sources
            .iter()
            .filter(|s| !s.cached)
            .map(|s| s.info.clone())
            .collect();

        for info in uncached_infos {
            self.do_download(&info);
        }
    }

    fn do_download(&mut self, info: &SourceInfo) {
        let dest = self.lib_dir.join(&info.name);
        let git_source = GitSource::new_silent(info.clone());

        // Mark as downloading
        if let Some(source) = self.sources.iter_mut().find(|s| s.info.name == info.name) {
            source.downloading = true;
            source.error = None;
        }

        // Perform download (blocking for now)
        match git_source.fetch(&dest) {
            Ok(()) => {
                if let Some(source) = self.sources.iter_mut().find(|s| s.info.name == info.name) {
                    source.cached = true;
                    source.selected = false;
                    source.downloading = false;
                }
                tracing::info!("Downloaded {}", info.name);
            }
            Err(e) => {
                if let Some(source) = self.sources.iter_mut().find(|s| s.info.name == info.name) {
                    source.downloading = false;
                    source.error = Some(e.to_string());
                }
                tracing::error!("Failed to download {}: {}", info.name, e);
            }
        }
    }
}
