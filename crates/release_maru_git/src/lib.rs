mod error;
pub use error::Error;

use std::path::PathBuf;
use git2::Repository;

pub struct Repo {
	inner: Repository,
}

impl Repo {
	pub fn new(cwd_dir: Option<PathBuf>) -> Result<Self, Error> {
		let cwd_dir = cwd_dir.unwrap_or_else(|| PathBuf::from("."));
		let repo = Repository::open(cwd_dir.as_path())?;
		Ok(Repo {
			inner: repo
		})
	}
	fn get_current_branch(&self) -> Option<String> {
		let head = self.inner.head().ok()?;
		head.shorthand().map(|s| s.to_owned())
	}
}