use clap::Parser;

#[derive(Parser, Debug)]
#[command(version, about = "Repair EPUB files for Kindle", long_about = None)]
pub struct Args {
    #[arg(required = true)]
    pub filenames: Vec<std::path::PathBuf>,
    /// Language to use when package language metadata is missing or invalid.
    #[arg(long, default_value = "en", value_parser = parse_language)]
    pub language: String,
    /// Replace existing output files after a successful repair.
    #[arg(long)]
    pub force: bool,
}

fn parse_language(value: &str) -> Result<String, String> {
    crate::epub::validate_language(value)?;
    Ok(value.to_owned())
}
