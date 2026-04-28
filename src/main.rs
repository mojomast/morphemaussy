use clap::{Parser, Subcommand};
use morphema::{classify_practice_mix, MorphemaEngine, VocabularyWord};

#[derive(Parser, Debug)]
#[command(name = "morphema")]
#[command(about = "Morphological vocabulary transfer engine demo")]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Segment a word into reusable morphemes
    Segment { word: String },
    /// Generate a transfer prompt for a word
    Prompt { word: String },
    /// Build a study sheet from comma-separated WORD,DEFINITION lines
    Sheet { entries: Vec<String> },
}

fn main() {
    let cli = Cli::parse();
    let mut engine = MorphemaEngine::starter();
    match cli.command.unwrap_or(Command::Segment {
        word: "biology".to_string(),
    }) {
        Command::Segment { word } => {
            let seg = engine.segment(&word);
            println!("{}", seg.word);
            println!("{}", seg.literal_construction);
            println!("confidence: {:.0}%", seg.confidence * 100.0);
            if !seg.ambiguity_flags.is_empty() {
                println!("cautions: {}", seg.ambiguity_flags.join("; "));
            }
        }
        Command::Prompt { word } => {
            let prompt = engine.transfer_prompt(&word);
            println!("{}", prompt.question);
            println!("hint: {}", prompt.expected_hint);
            if let Some(w) = prompt.trap_warning {
                println!("warning: {}", w);
            }
            println!("mix: {}", classify_practice_mix(&[]));
        }
        Command::Sheet { entries } => {
            if entries.is_empty() {
                engine.add_word(VocabularyWord::new("biology", "study of life"));
                engine.add_word(VocabularyWord::new("audible", "able to be heard"));
            } else {
                engine.import_plaintext(&entries.join("\n"));
            }
            print!("{}", engine.study_sheet());
        }
    }
}
