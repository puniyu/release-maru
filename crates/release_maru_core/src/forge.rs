mod github;
pub use github::GitHubForge;


pub trait Forge {
    fn api_url(&self) -> &str;
    fn auth_token(&self) -> &str;
}