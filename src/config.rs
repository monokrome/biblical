use crate::tui::InputStyle;

/// How previews are displayed
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PreviewMode {
    #[default]
    Popup,
    Panel,
}

/// Application configuration
#[derive(Debug, Clone)]
pub struct Config {
    pub input_style: InputStyle,
    /// Whether previews are enabled
    pub previews: bool,
    /// How previews are displayed (popup or panel)
    pub preview_mode: PreviewMode,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            input_style: InputStyle::Simple,
            previews: true,
            preview_mode: PreviewMode::Popup,
        }
    }
}

impl Config {
    /// Load configuration from prefer
    pub async fn load() -> Self {
        let mut config = Self::default();

        if let Ok(prefs) = prefer::load("biblical").await {
            if let Ok(style) = prefs.get::<String>("input_style") {
                config.input_style = match style.to_lowercase().as_str() {
                    "vi" => InputStyle::Vi,
                    "simple" | "easy" => InputStyle::Simple,
                    _ => InputStyle::Simple,
                };
            }

            // Load previews setting
            if let Ok(previews) = prefs.get::<bool>("previews") {
                config.previews = previews;
            }

            // Load preview mode: "panel" or "popup"
            if let Ok(mode) = prefs.get::<String>("previewMode") {
                config.preview_mode = match mode.to_lowercase().as_str() {
                    "panel" => PreviewMode::Panel,
                    _ => PreviewMode::Popup,
                };
            }
        }

        config
    }

    /// Load configuration synchronously using prefer
    pub fn load_sync() -> Self {
        tokio::runtime::Runtime::new()
            .map(|rt| rt.block_on(Self::load()))
            .unwrap_or_default()
    }
}
