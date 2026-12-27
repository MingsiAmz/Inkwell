use std::{fs, process::ExitCode};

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
            if args.len() < 4 && !fs::exists("./config.cfg")? {
                return Err(SitegenError::Cli {
                    message: "using: build input_dir output_dir".to_string(),
                });
            }
            let config = fs::read_to_string("./config.cfg")?;
            let mut input = "";
            let mut output = "";

            if config.len() > 0 {
                for line in config.lines() {
                    let Some((k, v)) = line.split_once(":") else {continue};
                    match k.trim() {
                        "input_dir" => input = &v.trim(),
                        "output_dir" => output = &v.trim(),
                        _ => {}
                    }
                }
            } else {
                input = &args[2];
                output = &args[3]
            }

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
        "default" => {
            if args.len() < 4 {
                return Err(SitegenError::Cli { 
                    message: "using: default input_dir output_dir".to_string(),
                });
            }
            
            let input_dir = format!("input_dir:{}", args[2]);
            let output_dir = format!("output_dir:{}", args[3]);
            let config = format!("{input_dir}\n{output_dir}");
            
            let _ = fs::write("./config.cfg", config);
            println!("setting config: \n{input_dir} \n{output_dir}");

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
            message: format!("not found command: {}", args[1]),
        }),
    }
}
