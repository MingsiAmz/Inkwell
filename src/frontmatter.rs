use std::{collections::HashMap, fs};

use crate::error::{SitegenError, SitegenResult};

pub trait FrontmatterApi {
    fn parse_content(text: &str) -> SitegenResult<(HashMap<String, String>, String)>;
    fn parse_file(
        path: &std::path::Path,
    ) -> SitegenResult<(std::collections::HashMap<String, String>, String)>;
}

pub struct Frontmatter {}

impl FrontmatterApi for Frontmatter {
    // analyze have frontmatter the file
    fn parse_content(text: &str) -> SitegenResult<(HashMap<String, String>, String)> {
        let mut meta = HashMap::new();
        let text = text.trim_start_matches('\u{feff}');

        if !text.starts_with("---") {
            return Ok((meta, text.to_string()));
        }

        // skip the first three lines and find the "---" on the last line
        let after_open = text[3..].trim_start_matches(['\r', '\n']);
        // use enumerate to get value and key, key type is usize
        let close_idx = match after_open
            .lines()
            .enumerate()
            .find(|(_, line)| line.trim_end_matches('\r') == "---")
        {
            Some((i, _)) => after_open
                .lines()
                .take(i)
                .map(|l| l.len() + 1)
                .sum::<usize>(),
            None => {
                return Err(SitegenError::Frontmatter {
                    path: std::path::PathBuf::from("<content>"),
                    message: "unclosed frontmatter: missing closing ---".to_string(),
                });
            }
        };

        // use partition to split it in two, when the conditions are met join the left else right
        let (front_line, rest_line): (Vec<_>, Vec<_>) = after_open
            .lines()
            .enumerate()
            .partition(|(i, _)| *i < close_idx);

        // Get start text and body content
        let front_raw = front_line
            .iter()
            .map(|(_, l)| *l)
            .collect::<Vec<_>>()
            .join("\n");
        let body = rest_line
            .iter()
            .map(|(_, l)| *l)
            .collect::<Vec<_>>()
            .join("\n");
        let body = body.trim_start_matches(['\r', '\n']).to_string();

        // analyze the text line by line
        for line in front_raw.lines() {
            let line = line.trim();

            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            if let Some((k, v)) = line.split_once(':') {
                let key = k.trim().to_string();
                let mut value = v.trim().to_string();

                if value.len() >= 2 {
                    let is_double = value.starts_with('"') && value.ends_with('"');
                    let is_single = value.starts_with('\'') && value.ends_with('\'');
                    if is_double || is_single {
                        value = value[1..value.len() - 1].to_string();
                    }
                }

                meta.insert(key, value);
            }
        }

        Ok((meta, body))
    }

    fn parse_file(
        path: &std::path::Path,
    ) -> SitegenResult<(std::collections::HashMap<String, String>, String)> {
        let text = match fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) => {
                return Err(SitegenError::Io {
                    path: path.to_path_buf(),
                    source: e,
                });
            }
        };
        Self::parse_content(&text)
    }
}
