use std::process::ExitCode;

use crate::{
    error::{SitegenError, SitegenResult},
    page_processor::{MarkdownProcessor, ProcessorRegistry, ProcessorRegistryApi},
    renderer::{Site, SiteApi},
};

pub enum CliCommand {
    Build { input: String, output: String },
    New { dir: String },
    Version,
}

pub fn run(args: Vec<String>) -> SitegenResult<ExitCode> {
    if args.len() < 2 {
        return Err(SitegenError::Cli {
            message: "using: inkwell <build|new|version> ...".to_string(),
        });
    }
    match args[1].as_str() {
        "version" => {
            println!("inkwell 0.1.0");
            Ok(ExitCode::SUCCESS)
        }
        "build" => {
            if args.len() < 4 {
                return Err(SitegenError::Cli {
                    message: "using: inkwell build ".to_string(),
                });
            }
            let input = &args[2];
            let output = &args[3];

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
        "new" => {
            if args.len() < 3 {
                return Err(SitegenError::Cli {
                    message: "using: inkwell new <dir>".to_string(),
                });
            }
            let dir = &args[2];
            std::fs::create_dir_all(dir).map_err(|e| SitegenError::Io {
                path: std::path::PathBuf::from(dir),
                source: e,
            })?;
            println!("mkdir: {}", dir);
            Ok(ExitCode::SUCCESS)
        }
        _ => Err(SitegenError::Cli {
            message: "not found command: {}".to_string(),
        }),
    }
}
