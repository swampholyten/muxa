#[derive(Debug, Clone)]
pub struct Config {
    pub database_url: String,

    pub service_host: String,
    pub service_port: String,

    pub jwt_secret: String,
}
