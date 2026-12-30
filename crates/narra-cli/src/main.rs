//! `narra`: pack, validate and inspect Narra packages.

use std::{
    error::Error,
    fmt::Display,
    fs::{self, File},
    io::{BufReader, Cursor},
    path::{Path, PathBuf},
    process::ExitCode,
};

use clap::{Parser, Subcommand};
use narra_core::{Diagnostic, Story};
use narra_pack::{Checked, Package};

/// Pack, validate and inspect Narra packages.
///
/// Exits with 0 on success, 1 if the package is invalid or cannot be read, and 2
/// for wrong usage.
#[derive(Parser)]
#[command(name = "narra", version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Build a .narra file from a source directory, if it is valid.
    Pack {
        /// Directory that contains manifest.json and story.json.
        source: PathBuf,
        /// File to write. Defaults to the directory's name in the current directory.
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Check a source directory or a .narra file against the specification.
    Validate {
        /// Source directory or .narra file.
        package: PathBuf,
    },
    /// Summarize a source directory or a .narra file.
    Inspect {
        /// Source directory or .narra file.
        package: PathBuf,
        /// Print the playback state at this time as JSON instead.
        #[arg(long, value_name = "MS")]
        at: Option<u32>,
    },
}

fn main() -> ExitCode {
    match run(Cli::parse().command) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {}", printable(error));
            ExitCode::FAILURE
        }
    }
}

fn run(command: Command) -> Result<(), Box<dyn Error>> {
    match command {
        Command::Pack { source, output } => {
            let package = load_dir(&source)?;
            check(&package)?;
            let output = match output {
                Some(output) => output,
                None => default_output(&source)?,
            };
            // In memory first, so that a failure does not leave half a file.
            let mut file = Cursor::new(Vec::new());
            package.write_to(&mut file)?;
            let file = file.into_inner();
            fs::write(&output, &file).map_err(|e| in_file(&output, &e))?;
            println!("{}: {} bytes", output.display(), file.len());
        }
        Command::Validate { package } => {
            check(&load(&package)?)?;
            println!("{}: valid", package.display());
        }
        Command::Inspect { package, at } => {
            let package = load(&package)?;
            let (checked, story) = check(&package)?;
            match at {
                Some(at) => println!("{}", serde_json::to_string_pretty(&story.state_at(at))?),
                None => summarize(&package, &checked, &story),
            }
        }
    }
    Ok(())
}

/// Prints every diagnostic, and fails if one is an error.
fn check(package: &Package) -> Result<(Checked, Story), Box<dyn Error>> {
    let mut checked = package.check();
    for diagnostic in &checked.diagnostics {
        eprintln!("{}", printable(diagnostic));
    }
    let errors = checked
        .diagnostics
        .iter()
        .filter(|d| Diagnostic::is_error(d))
        .count();
    match checked.story.take() {
        Some(story) if errors == 0 => Ok((checked, story)),
        _ => Err(format!("the package is invalid ({errors} errors)").into()),
    }
}

fn summarize(package: &Package, checked: &Checked, story: &Story) {
    let canvas = story.canvas();
    println!("format    {}", story.version());
    if let Some(manifest) = &checked.manifest {
        println!("title     {}", printable(&manifest.metadata.title));
        for (_, link) in manifest.text_links() {
            if let Some(language) = &link.language {
                println!("text      {} {}", printable(language), link.href);
            }
        }
    }
    println!("canvas    {}x{}", canvas.w, canvas.h);
    println!("duration  {} ms", story.duration_ms());
    println!("scenes");
    for scene in story.scenes() {
        println!("  {:>8} {:>8}  {}", scene.start_ms, scene.end_ms, scene.id);
    }
    println!("files");
    for (path, content) in package.files() {
        println!("  {:>8}  {path}", content.len());
    }
}

/// Text from a package, safe to print. Raw control characters could rewrite what the
/// terminal shows or fake a line of output, and bidirectional ones could reorder it.
fn printable(text: impl Display) -> String {
    let mut printable = String::new();
    for c in text.to_string().chars() {
        if c.is_control() || matches!(c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}') {
            printable.extend(c.escape_default());
        } else {
            printable.push(c);
        }
    }
    printable
}

fn load(path: &Path) -> Result<Package, Box<dyn Error>> {
    if path.is_dir() {
        return load_dir(path);
    }
    let file = File::open(path).map_err(|e| in_file(path, &e))?;
    Package::read_from(BufReader::new(file)).map_err(|e| in_file(path, &e))
}

/// Loads a source directory. Hidden files are left out, and so is a `mimetype` at
/// the top, as found in an unzipped package.
fn load_dir(root: &Path) -> Result<Package, Box<dyn Error>> {
    let mut package = Package::default();
    let mut pending = vec![(root.to_owned(), String::new())];
    while let Some((dir, prefix)) = pending.pop() {
        for entry in fs::read_dir(&dir).map_err(|e| in_file(&dir, &e))? {
            let entry = entry?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            let path = format!("{prefix}{name}");
            if name.starts_with('.') || path == "mimetype" {
                continue;
            }
            let kind = entry.file_type()?;
            if kind.is_dir() {
                pending.push((entry.path(), path + "/"));
            } else if kind.is_file() {
                let content = fs::read(entry.path()).map_err(|e| in_file(&entry.path(), &e))?;
                package.insert(path, content)?;
            } else {
                return Err(in_file(&entry.path(), &"not a regular file"));
            }
        }
    }
    Ok(package)
}

fn default_output(source: &Path) -> Result<PathBuf, Box<dyn Error>> {
    let source = fs::canonicalize(source).map_err(|e| in_file(source, &e))?;
    let name = source.file_name().ok_or("use --output to name the file")?;
    let mut name = name.to_owned();
    name.push(".narra");
    Ok(name.into())
}

fn in_file(path: &Path, error: &dyn Display) -> Box<dyn Error> {
    format!("{}: {error}", path.display()).into()
}
