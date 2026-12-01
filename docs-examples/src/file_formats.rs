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
