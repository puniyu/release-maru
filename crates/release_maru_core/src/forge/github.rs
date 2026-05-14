pub struct GitHubForge {
    api_url: String,
    token: String,
}

impl GitHubForge {
    pub fn new(api_url: String, token: String) -> Self {
        Self {
            api_url,
            token,
        }
    }
}

impl super::Forge for GitHubForge {
    fn api_url(&self) -> &str {
        self.api_url.as_str()
    }

    fn auth_token(&self) -> &str {
        self.token.as_str()
    }
}