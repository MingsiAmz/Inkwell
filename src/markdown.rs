use pulldown_cmark::{Options, Parser, html};

use crate::error::SitegenResult;

pub trait MarkdownApi {
    fn render(text: &str) -> SitegenResult<String>;
}

pub struct Markdown {}

impl MarkdownApi for Markdown {
    fn render(text: &str) -> SitegenResult<String> {
        // use pulldown_cmark tool render markdown to html
        // add render options
        let mut options = Options::empty();
        options.insert(Options::ENABLE_TABLES);
        options.insert(Options::ENABLE_STRIKETHROUGH);
        options.insert(Options::ENABLE_TASKLISTS);

        let parser = Parser::new_ext(text, options);
        let mut html_output = String::with_capacity(text.len() * 2);
        html::push_html(&mut html_output, parser);

        Ok(html_output)
    }
}
