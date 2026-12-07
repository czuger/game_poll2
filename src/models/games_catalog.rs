use std::path::Path;

use indexmap::IndexMap;
use serde::Deserialize;

use crate::error::Error;

/// Location of the catalog, relative to the project root.
const CATALOG_PATH: &str = "games/games.json";

/// Catalog new guilds are seeded from (`games/games.json`).
#[derive(Debug, Clone, Deserialize)]
pub struct GamesCatalog {
    /// Games by key.
    pub games: IndexMap<String, CatalogGame>,
    /// Keys of the games every new poll starts with.
    pub poll_default: Vec<String>,
}

/// Game entry of the catalog file.
#[derive(Debug, Clone, Deserialize)]
pub struct CatalogGame {
    /// Full name.
    pub long: String,
    /// Button label.
    pub short: String,
    /// `Board` or `Miniatures`.
    #[serde(rename = "type", default)]
    pub kind: Option<String>,
}

impl GamesCatalog {
    /// Reads the catalog from `games/games.json` under `project_root`.
    ///
    /// # Errors
    ///
    /// Fails when the file cannot be read or parsed.
    pub fn load(project_root: &Path) -> Result<GamesCatalog, Error> {
        let path = project_root.join(CATALOG_PATH);
        let content = std::fs::read_to_string(&path).map_err(|source| Error::Io {
            path: path.clone(),
            source,
        })?;
        serde_json::from_str(&content).map_err(|source| Error::Json { path, source })
    }

    /// Whether `key` is part of the default poll games.
    pub fn is_default(&self, key: &str) -> bool {
        self.poll_default
            .iter()
            .any(|default_key| default_key == key)
    }
}
