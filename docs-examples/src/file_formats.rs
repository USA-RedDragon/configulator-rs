use std::path::PathBuf;

use configulator::{ConfigulatorError, FileLoader, HasShadow};
use serde::de::DeserializeOwned;

pub struct CommentedJson;

impl<C> FileLoader<C> for CommentedJson
where
    C: HasShadow,
    C::Shadow: DeserializeOwned,
{
    fn load(&self, contents: &str) -> Result<C::Shadow, ConfigulatorError> {
        let without_comments = contents
            .lines()
            .filter(|line| !line.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n");
        serde_json::from_str(&without_comments).map_err(|e| ConfigulatorError::DecodeError {
            path: PathBuf::new(),
            message: e.to_string(),
        })
    }
}

pub fn loader_for<C>(path: &std::path::Path) -> Box<dyn FileLoader<C>>
where
    C: HasShadow + 'static,
    C::Shadow: DeserializeOwned,
{
    match path.extension().and_then(|e| e.to_str()) {
        Some("toml") => configulator::serde_loader(|s| toml::from_str(s)),
        Some("json") => configulator::serde_loader(|s| serde_json::from_str(s)),
        _ => configulator::serde_loader(|s| serde_yaml_ng::from_str(s)),
    }
}
