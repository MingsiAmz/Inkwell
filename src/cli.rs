use std::{fs, process::ExitCode};

use crate::{
    cli::CliCommand::{Build, New, Version},
    error::{SitegenError, SitegenResult},
    page_processor::{MarkdownProcessor, ProcessorRegistry, ProcessorRegistryApi},
    renderer::{Site, SiteApi},
};

pub enum CliCommand {
    Build { input: String, output: String },
    New { dir: String },
    Version,
}

fn parse_command(args: &Vec<String>) -> SitegenResult<CliCommand> {
    if args.is_empty() {
        return Err(SitegenError::Cli {
            message: "using: inkwell <build|new|version|default> ...".to_string(),
        });
    }

    match args[0].as_str() {
        "version" => Ok(CliCommand::Version),
        "build" => {
            let (input, output) = if args.len() >= 4 {
                let i = args[1].clone();
                let o = args[2].clone();
                let _ = fs::write("./config.cfg", format!("input_dir:{}\noutput_dir:{}", i, o));
                (i, o)
            } else {
                let config = fs::read_to_string("./config.cfg").map_err(|e| SitegenError::Cli {
                    message: format!("read config feild: {e}"),
                })?;
                let mut input = None;
                let mut output = None;

                for line in config.lines() {
                    let Some((k, v)) = line.split_once(":") else {
                        continue;
                    };
                    match k.trim() {
                        "input_dir" => input = Some(v.trim().to_string()),
                        "output_dir" => output = Some(v.trim().to_string()),
                        _ => {}
                    }
                }

                let i = input.ok_or_else(|| SitegenError::Cli {
                    message: "config not found input_dir".into(),
                })?;
                let o = output.ok_or_else(|| SitegenError::Cli {
                    message: "config not found output_dir".into(),
                })?;

                (i, o)
            };

            Ok(CliCommand::Build { input, output })
        }
        "new" => Ok(CliCommand::New {
            dir: args[1].to_string(),
        }),
        _ => Err(SitegenError::Cli {
            message: format!("not found command: {}", args[1]),
        }),
    }
}

pub fn run(args: Vec<String>) -> SitegenResult<ExitCode> {
    if args.is_empty() {
        return Err(SitegenError::Cli {
            message: "using: inkwell <build|new|version> ...".to_string(),
        });
    }

    let cmd = parse_command(&args)?;

    match cmd {
        Version => {
            println!("inkwell 0.1.0");
            Ok(ExitCode::SUCCESS)
        }
        Build { input, output } => {
            let mut registry = ProcessorRegistry::new();
            registry.registry(Box::new(MarkdownProcessor {}));

            let site = Site {
                input_dir: std::path::PathBuf::from(input),
                output_dir: std::path::PathBuf::from(output),
                registry: std::sync::Arc::new(registry),
            };

            let pages = site.build()?;
            println!("build {} pages", pages.len());
            Ok(ExitCode::SUCCESS)
        }
        New { dir } => {
            std::fs::create_dir_all(&dir).map_err(|e| SitegenError::Io {
                path: std::path::PathBuf::from(&dir),
                source: e,
            })?;
            println!("mkdir: {}", dir);
            Ok(ExitCode::SUCCESS)
        }
    }
}
