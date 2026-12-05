use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RegionAdvice {
    pub runs_in: String,
    pub database_in: String,
    pub move_to: String,
    pub move_to_code: String,
}

pub struct Place {
    pub database_region: &'static str,
    pub server_region: &'static str,
    pub city: &'static str,
}
