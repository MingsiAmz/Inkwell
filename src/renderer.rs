use std::{collections::HashMap, fs, num::ParseFloatError};

use crate::{
    error::{SitegenError, SitegenResult},
    page_processor::{ProcessorRegistry, ProcessorRegistryApi},
};

pub struct RendererPage {
    pub source: std::path::PathBuf,
    pub output: std::path::PathBuf,
    pub frontmatter: std::collections::HashMap<String, String>,
    pub content: String,
}

pub struct Site {
    pub input_dir: std::path::PathBuf,
    pub output_dir: std::path::PathBuf,
    pub registry: std::sync::Arc<ProcessorRegistry>,
}

pub trait SiteApi {
    fn build(&self) -> SitegenResult<Vec<RendererPage>>;
}

impl SiteApi for Site {
    fn build(&self) -> SitegenResult<Vec<RendererPage>> {
        // vertify output dir exets
        if !fs::exists(&self.output_dir).unwrap_or(false) {
            std::fs::create_dir_all(&self.input_dir).map_err(|e| SitegenError::Io {
                path: self.input_dir.clone(),
                source: e,
            })?;
            std::fs::create_dir_all(&self.output_dir).map_err(|e| SitegenError::Io {
                path: self.input_dir.clone(),
                source: e,
            })?;
        }
        // read template dir and find *.md file
        let mut pages: Vec<RendererPage> = Vec::new();
        for item in fs::read_dir(&self.input_dir).map_err(|e| SitegenError::Io {
            path: self.input_dir.clone(),
            source: e,
        })? {
            let item = item.map_err(|e| SitegenError::Io {
                path: self.input_dir.clone(),
                source: e,
            })?;
            let path = item.path().clone();

            if !path.is_file() {
                continue;
            }

            let file_ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
            if !(file_ext == "md") {
                continue;
            }

            let content = fs::read_to_string(&path).map_err(|e| SitegenError::Io {
                path: path,
                source: e,
            })?;
            let html = self.registry.process("markdown", &content)?;

            let out_name = item
                .path()
                .clone()
                .file_name()
                .and_then(|e| e.to_str())
                .map(|n| n.trim_end_matches(".md").to_string() + ".html")
                .unwrap_or_else(|| "page.html".to_string());
            let out_path = self.output_dir.join(out_name);
            fs::write(&out_path, &html).map_err(|e| SitegenError::Io {
                path: out_path.clone(),
                source: e,
            })?;

            pages.push(RendererPage {
                source: item.path().clone(),
                output: out_path,
                frontmatter: HashMap::new(),
                content: html,
            });
        }
        // build
        Ok(pages)
    }
}
