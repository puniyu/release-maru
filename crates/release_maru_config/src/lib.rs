mod package;
pub use package::PackageConfig;
mod workspace;
pub use workspace::WorkspaceConfig;
mod changelog;
pub use changelog::ChangelogConfig;
mod error;
pub use error::Error;

use std::path::Path;
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;

#[derive(Debug,Default, Serialize, Deserialize)]
pub struct Config {
	#[serde(default)]
	workspace: WorkspaceConfig,
	#[serde(default, rename = "package")]
	packages: Vec<PackageConfig>,
	#[serde(default)]
	changelog: ChangelogConfig
}


impl Config {
	pub fn load_from_path(path: impl AsRef<Path>) -> Result<Self, Error> {
		let content = std::fs::read_to_string(path)?;
		toml::from_str(&content).map_err(Error::Deserialize)
	}
	pub fn load_from_str(value: &str) -> Result<Self, Error> {
		toml::from_str(value).map_err(Error::Deserialize)
	}

	pub fn workspace(&self) -> WorkspaceConfig {
		self.workspace.clone()
	}
	pub fn packages(&self) -> impl Iterator<Item = PackageConfig> {
		self.packages.iter().map(|pkg| {
			PackageConfig {
				name: pkg.name.clone(),
				git_release_enable: pkg.git_release_enable.as_ref().or(self.workspace.git_release_enable.as_ref()).cloned(),
				git_release_name: pkg.git_release_name.as_ref().or(self.workspace.git_release_name.as_ref()).cloned(),
			}
		})
	}

	pub fn changelog(&self) -> ChangelogConfig {
		self.changelog.clone()
	}
}


pub(crate) const fn default_git_release_enable() -> Option<bool> {
	Some(true)
}
pub(crate) const fn default_git_release_name() -> Option<SmolStr> {
	None
}
