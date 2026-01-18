use std::path::Path;

use git2::{build::RepoBuilder, FetchOptions, RemoteCallbacks, Repository};
use indicatif::{ProgressBar, ProgressStyle};

use super::{Result, Source, SourceInfo};

pub struct GitSource {
    info: SourceInfo,
    silent: bool,
}

impl GitSource {
    pub fn new(info: SourceInfo) -> Self {
        Self { info, silent: false }
    }

    pub fn new_silent(info: SourceInfo) -> Self {
        Self { info, silent: true }
    }

    pub fn from_url(name: &str, url: &str) -> Self {
        Self {
            info: SourceInfo {
                name: name.to_string(),
                description: String::new(),
                url: url.to_string(),
                license: String::new(),
                format: super::SourceFormat::PlainText,
            },
            silent: false,
        }
    }

    fn clone_with_progress(&self, dest: &Path) -> Result<Repository> {
        let pb = if self.silent {
            ProgressBar::hidden()
        } else {
            let pb = ProgressBar::new(100);
            pb.set_style(
                ProgressStyle::default_bar()
                    .template("[{elapsed_precise}] {bar:40.cyan/blue} {pos:>3}% {msg}")
                    .unwrap()
                    .progress_chars("##-"),
            );
            pb.set_message(format!("Cloning {}", self.info.name));
            pb
        };

        let mut callbacks = RemoteCallbacks::new();
        callbacks.transfer_progress(|stats| {
            let received = stats.received_objects();
            let total = stats.total_objects();
            if total > 0 {
                let pct = (received as u64 * 100) / total as u64;
                pb.set_position(pct);
            }
            true
        });

        let mut fetch_opts = FetchOptions::new();
        fetch_opts.remote_callbacks(callbacks);
        fetch_opts.depth(1); // Shallow clone

        let repo = RepoBuilder::new()
            .fetch_options(fetch_opts)
            .clone(&self.info.url, dest)?;

        if !self.silent {
            pb.finish_with_message(format!("Cloned {}", self.info.name));
        }
        Ok(repo)
    }

    fn update_repo(&self, dest: &Path) -> Result<()> {
        let repo = Repository::open(dest)?;
        let mut remote = repo.find_remote("origin")?;

        let pb = if self.silent {
            ProgressBar::hidden()
        } else {
            let pb = ProgressBar::new_spinner();
            pb.set_message(format!("Updating {}", self.info.name));
            pb
        };

        let mut callbacks = RemoteCallbacks::new();
        callbacks.transfer_progress(|_stats| {
            pb.tick();
            true
        });

        let mut fetch_opts = FetchOptions::new();
        fetch_opts.remote_callbacks(callbacks);

        remote.fetch(&["main", "master"], Some(&mut fetch_opts), None)?;

        if !self.silent {
            pb.finish_with_message(format!("Updated {}", self.info.name));
        }
        Ok(())
    }
}

impl Source for GitSource {
    fn name(&self) -> &str {
        &self.info.name
    }

    fn description(&self) -> &str {
        &self.info.description
    }

    fn fetch(&self, dest: &Path) -> Result<()> {
        if self.is_cached(dest) {
            self.update_repo(dest)?;
        } else {
            std::fs::create_dir_all(dest)?;
            self.clone_with_progress(dest)?;
        }
        Ok(())
    }

    fn is_cached(&self, dest: &Path) -> bool {
        dest.join(".git").exists()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_git_source_creation() {
        let source = GitSource::from_url("test", "https://github.com/test/repo.git");
        assert_eq!(source.name(), "test");
    }
}
