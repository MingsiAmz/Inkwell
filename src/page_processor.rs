use std::{fs, path::PathBuf};

use crate::error::{SitegenError, SitegenResult};

pub trait PageProcessor: std::fmt::Debug + Send + Sync {
    fn name(&self) -> &str;
    fn process(&self, content: &str) -> SitegenResult<String>;
}

pub struct ProcessorRegistry {
    processors: Vec<Box<dyn PageProcessor>>,
}

pub trait ProcessorRegistryApi {
    fn new() -> Self;
    fn registry(&mut self, processor: Box<dyn PageProcessor>);
    fn process(&self, name: &str, content: &str) -> SitegenResult<String>;
    fn names(&self) -> Vec<&str>;
}

impl ProcessorRegistryApi for ProcessorRegistry {
    fn new() -> Self {
        Self {
            processors: Vec::new(),
        }
    }

    fn registry(&mut self, processor: Box<dyn PageProcessor>) {
        self.processors.push(processor);
    }

    fn process(&self, name: &str, content: &str) -> SitegenResult<String> {
        if !fs::exists("./template").unwrap_or(false) {
            let _ = fs::create_dir("./template");
        }
        let pt = PathBuf::from("./template/").join(name);
        let p = self
            .processors
            .iter()
            .find(|i| i.name() == name)
            .ok_or_else(|| SitegenError::NotFound { path: pt })?;
        p.process(content)
    }

    fn names(&self) -> Vec<&str> {
        self.processors.iter().map(|i| i.name()).collect()
    }
}


pub struct MarkdownProcessor {}

