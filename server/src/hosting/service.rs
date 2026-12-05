use super::model::RegionAdvice;
use super::region::region_advice;
use crate::coordinate::Coordinate;
use crate::households::model::Hosting;

const DATABASE_ADDRESS: &str = "TURSO_DATABASE_URL";
const SERVER_REGION: &str = "VERCEL_REGION";

impl Coordinate {
    pub fn region_advice(&self) -> Option<RegionAdvice> {
        if self.hosting() != Hosting::Cloud {
            return None;
        }
        let database_address = std::env::var(DATABASE_ADDRESS).ok()?;
        let server_region = std::env::var(SERVER_REGION).ok()?;
        region_advice(&database_address, &server_region)
    }
}
