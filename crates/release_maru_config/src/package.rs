use serde::{Deserialize, Serialize};
use smol_str::SmolStr;
use crate::{default_git_release_enable, default_git_release_name};

#[derive(Debug, Serialize, Deserialize)]
pub struct PackageConfig  {
    pub name: SmolStr,
    #[serde(default = "default_git_release_enable", skip_serializing_if = "Option::is_none")]
    pub git_release_enable: Option<bool>,
    #[serde(default = "default_git_release_name", skip_serializing_if = "Option::is_none")]
    pub git_release_name : Option<SmolStr>
}