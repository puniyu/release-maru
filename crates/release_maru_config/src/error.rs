use std::io;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
	#[error("io error: {0}")]
	Io(#[from] io::Error),

	#[error("TOML parse error: {0}")]
	Deserialize(#[from] toml::de::Error),
}
