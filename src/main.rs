use std::path::PathBuf;

use biblical::parse::{ByzantineParser, LxxParser, NagHammadiParser, OsisParser, Parser as TextParser};
use biblical::sources::{self, GitSource, Source, SourceFormat};
use clap::{Parser, Subcommand};
use tracing_subscriber::EnvFilter;

#[derive(Parser)]
#[command(name = "biblical")]
#[command(about = "Biblical text library for scholarly study")]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    /// Library directory for downloaded sources
    #[arg(long, default_value = "lib", global = true)]
    lib_dir: PathBuf,

    /// Data directory for parsed JSON
    #[arg(long, default_value = "data", global = true)]
    data_dir: PathBuf,
}

#[derive(Subcommand)]
enum Commands {
    /// Open interactive TUI reader (default)
    Read,
    /// Download source texts
    Download {
        /// Source to download (or "all")
        source: String,
    },
    /// List available sources
    Sources,
    /// Parse downloaded sources to canonical JSON
    Parse {
        /// Source to parse (or "all")
        source: String,
    },
    /// Render text to output format
    Render {
        /// Book or passage reference
        reference: String,
        /// Output format (json, text, markdown, html)
        #[arg(short, long, default_value = "text")]
        format: String,
    },
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    // Default to TUI if no command specified
    let command = cli.command.unwrap_or(Commands::Read);

    match command {
        Commands::Read => {
            biblical::tui::run(&cli.lib_dir)?;
        }
        Commands::Download { source } => {
            init_logging();
            download_source(&source, &cli.lib_dir)?;
        }
        Commands::Sources => {
            list_sources();
        }
        Commands::Parse { source } => {
            init_logging();
            parse_source(&source, &cli.lib_dir, &cli.data_dir)?;
        }
        Commands::Render { reference, format } => {
            render_text(&reference, &format, &cli.data_dir)?;
        }
    }

    Ok(())
}

fn init_logging() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();
}

fn download_source(name: &str, lib_dir: &PathBuf) -> anyhow::Result<()> {
    if name == "all" {
        for info in sources::all_sources() {
            let dest = lib_dir.join(&info.name);
            println!("Downloading {} to {:?}...", info.name, dest);
            let source = GitSource::new(info);
            source.fetch(&dest)?;
        }
    } else {
        let info =
            sources::get_source(name).ok_or_else(|| anyhow::anyhow!("Unknown source: {}", name))?;
        let dest = lib_dir.join(&info.name);
        println!("Downloading {} to {:?}...", info.name, dest);
        let source = GitSource::new(info);
        source.fetch(&dest)?;
    }
    Ok(())
}

fn list_sources() {
    println!("Available sources:\n");
    for info in sources::all_sources() {
        println!("  {} - {}", info.name, info.description);
        println!("    License: {}", info.license);
        println!("    URL: {}", info.url);
        println!();
    }
}

fn parse_source(name: &str, lib_dir: &PathBuf, data_dir: &PathBuf) -> anyhow::Result<()> {
    std::fs::create_dir_all(data_dir)?;

    if name == "all" {
        for info in sources::all_sources() {
            if let Err(e) = parse_single_source(&info.name, lib_dir, data_dir) {
                tracing::warn!("Failed to parse {}: {}", info.name, e);
            }
        }
    } else {
        parse_single_source(name, lib_dir, data_dir)?;
    }

    Ok(())
}

/// Returns (parser, parse_path) for a given source
fn get_parser(name: &str, format: SourceFormat, lib_dir: &PathBuf, source_path: &PathBuf) -> Option<(Box<dyn TextParser>, PathBuf)> {
    match (name, format) {
        // Specialized parsers that need lib_dir as base
        ("byzantine", _) => Some((Box::new(ByzantineParser::new()), lib_dir.clone())),
        ("lxx-swete", _) => Some((Box::new(LxxParser::new()), lib_dir.clone())),
        // Format-based parsers
        (_, SourceFormat::OsisXml) => Some((Box::new(OsisParser::new()), source_path.clone())),
        ("nag-hammadi", SourceFormat::PlainText) => {
            Some((Box::new(NagHammadiParser::new()), source_path.clone()))
        }
        // JSON sources are loaded at runtime, no parsing needed
        (_, SourceFormat::Json) => None,
        _ => None,
    }
}

fn parse_single_source(name: &str, lib_dir: &PathBuf, data_dir: &PathBuf) -> anyhow::Result<()> {
    let info = sources::get_source(name)
        .ok_or_else(|| anyhow::anyhow!("Unknown source: {}", name))?;

    let source_path = lib_dir.join(&info.name);
    if !source_path.exists() {
        return Err(anyhow::anyhow!(
            "Source not downloaded. Run: biblical download {}",
            name
        ));
    }

    println!("Parsing {}...", info.name);

    let Some((parser, parse_path)) = get_parser(name, info.format, lib_dir, &source_path) else {
        if info.format == SourceFormat::Json {
            println!("  JSON translation (loaded at runtime, no parsing needed)");
        } else {
            println!("  No parser available for source: {}", name);
        }
        return Ok(());
    };

    let books = parser.parse_directory(&parse_path)?;

    if books.is_empty() {
        println!("  No books parsed from {}", name);
        return Ok(());
    }

    // Write each book to a separate JSON file
    let output_dir = data_dir.join(&info.name);
    std::fs::create_dir_all(&output_dir)?;

    for book in &books {
        let filename = format!("{:?}.json", book.id).to_lowercase();
        let output_path = output_dir.join(&filename);
        let json = serde_json::to_string_pretty(&book)?;
        std::fs::write(&output_path, json)?;
    }

    println!(
        "  Parsed {} books, written to {:?}",
        books.len(),
        output_dir
    );

    Ok(())
}

fn render_text(reference: &str, format: &str, data_dir: &PathBuf) -> anyhow::Result<()> {
    use biblical::model::Reference;

    // Parse the reference (e.g., "Gen 1:1", "John 3:16")
    let parsed_ref: Reference = reference
        .parse()
        .map_err(|e| anyhow::anyhow!("Invalid reference '{}': {}", reference, e))?;

    // Find the book data
    let book = find_book_data(parsed_ref.book, data_dir)?;

    // Find the chapter
    let chapter = book
        .chapters
        .iter()
        .find(|c| c.number == parsed_ref.chapter)
        .ok_or_else(|| {
            anyhow::anyhow!(
                "Chapter {} not found in {:?}",
                parsed_ref.chapter,
                parsed_ref.book
            )
        })?;

    // Find the verse
    let verse = chapter
        .verses
        .iter()
        .find(|v| v.reference.verse == parsed_ref.verse)
        .ok_or_else(|| {
            anyhow::anyhow!(
                "Verse {} not found in chapter {}",
                parsed_ref.verse,
                parsed_ref.chapter
            )
        })?;

    // Output in requested format
    match format {
        "json" => {
            println!("{}", serde_json::to_string_pretty(&verse)?);
        }
        "text" => {
            let text: String = verse
                .words
                .iter()
                .map(|w| w.text.as_str())
                .collect::<Vec<_>>()
                .join(" ");
            println!("{} {}", verse.reference, text);
        }
        "markdown" => {
            let text: String = verse
                .words
                .iter()
                .map(|w| w.text.as_str())
                .collect::<Vec<_>>()
                .join(" ");
            println!("**{}** {}", verse.reference, text);
        }
        "html" => {
            let text: String = verse
                .words
                .iter()
                .map(|w| w.text.as_str())
                .collect::<Vec<_>>()
                .join(" ");
            println!(
                "<p><strong>{}</strong> {}</p>",
                verse.reference, text
            );
        }
        _ => {
            return Err(anyhow::anyhow!("Unknown format: {}", format));
        }
    }

    Ok(())
}

fn find_book_data(book_id: biblical::model::BookId, data_dir: &PathBuf) -> anyhow::Result<biblical::model::Book> {
    // Search in all source subdirectories
    for entry in std::fs::read_dir(data_dir)? {
        let entry = entry?;
        if entry.path().is_dir() {
            let filename = format!("{:?}.json", book_id).to_lowercase();
            let book_path = entry.path().join(&filename);
            if book_path.exists() {
                let content = std::fs::read_to_string(&book_path)?;
                let book: biblical::model::Book = serde_json::from_str(&content)?;
                return Ok(book);
            }
        }
    }

    Err(anyhow::anyhow!(
        "Book {:?} not found. Run 'biblical parse <source>' first.",
        book_id
    ))
}
