use crate::{error::SitegenResult, page_processor::ProcessorRegistry};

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
