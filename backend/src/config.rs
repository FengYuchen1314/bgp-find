use std::env;

#[derive(Clone, Debug)]
pub struct Config {
    pub bind_addr: String,
    pub bgp_api_base: String,
    pub static_dir: Option<String>,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            bind_addr: env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".into()),
            bgp_api_base: env::var("BGP_API_BASE")
                .unwrap_or_else(|_| "https://bgp-view.jam114514.me".into()),
            static_dir: env::var("STATIC_DIR").ok(),
        }
    }
}
