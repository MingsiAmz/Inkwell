pub enum CliCommand {
    Build { input: String, output: String },
    New { dir: String },
    Version,
}

// pub fn run(args: Vec<String>) -> SitegenResult<()>;
