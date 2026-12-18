use std::{
    env, fs,
    io::{self, BufWriter, Write},
    path::{Path, PathBuf},
    process,
};

fn help() {
    println!("fh: Effortless file searching for agents and humans.");
    usage();
    process::exit(0)
}

fn version() {
    println!("fh {}", env!("CARGO_PKG_VERSION"));
    process::exit(0)
}

fn usage() {
    println!("Usage: `fh -[options] <filename>`")
}

fn search(filename: &str, root: &Path, out: &mut dyn Write) -> io::Result<()> {
    let mut stack = vec![root.to_path_buf()];

    while let Some(dir) = stack.pop() {
        let entries = match fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(e) => {
                println!("fh: `{}`: {e}", dir.display());
                continue;
            }
        };
        // println!("{:?}....{}", entries, filename);

        for entry in entries {
            let file = match entry {
                Ok(entry) => entry,
                Err(e) => {
                    println!("SOME ERORRRRR: {e}");
                    continue;
                }
            };

            let path: PathBuf = file.path();

            if let Some(file_name) = file.file_name().to_str() {
                if file_name.contains(filename) {
                    let res = path.strip_prefix(".").unwrap_or(&path);
                    writeln!(out, "fOUND: {}", res.display())?;
                }
            }

            if let Ok(file_type) = file.file_type() {
                if file_type.is_dir() {
                    stack.push(path);
                }
            }
        }
    }
    out.flush()
}

fn main() {
    let args: Vec<String> = env::args().collect();
    // println!("{:?}", args);

    if args.len() != 2 {
        usage();
        process::exit(1);
    }

    // filename is supposed to be first argument
    let arg = args[1].as_str();
    let filename = &arg;

    match arg {
        "-h" => help(),
        "-v" => version(),
        s if s.starts_with('-') => {
            usage();
            process::exit(1)
        },
        _ => println!("FILE NAME SEARCHING FOR>>> {}", filename),
    }

    let stdout = io::stdout();
    let mut out = BufWriter::new(stdout.lock());
    // println!("{:?}", out);

    if let Err(e) = search(filename, Path::new("."), &mut out) {
        println!("File not found. Error: {e}");
        process::exit(1);
    }

    // println!("Hello, world!");
}
