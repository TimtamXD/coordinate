use super::model::{Place, RegionAdvice};

const DATABASE_REGION_PREFIX: &str = "aws-";

const fn place(
    database_region: &'static str,
    server_region: &'static str,
    city: &'static str,
) -> Place {
    Place {
        database_region,
        server_region,
        city,
    }
}

const PLACES: [Place; 19] = [
    place("us-east-1", "iad1", "Washington DC"),
    place("us-east-2", "cle1", "Cleveland"),
    place("us-west-1", "sfo1", "San Francisco"),
    place("us-west-2", "pdx1", "Portland"),
    place("ca-central-1", "yul1", "Montréal"),
    place("sa-east-1", "gru1", "São Paulo"),
    place("eu-west-1", "dub1", "Dublin"),
    place("eu-west-2", "lhr1", "London"),
    place("eu-west-3", "cdg1", "Paris"),
    place("eu-central-1", "fra1", "Frankfurt"),
    place("eu-north-1", "arn1", "Stockholm"),
    place("ap-south-1", "bom1", "Mumbai"),
    place("ap-southeast-1", "sin1", "Singapore"),
    place("ap-southeast-2", "syd1", "Sydney"),
    place("ap-northeast-1", "hnd1", "Tokyo"),
    place("ap-northeast-2", "icn1", "Seoul"),
    place("ap-east-1", "hkg1", "Hong Kong"),
    place("af-south-1", "cpt1", "Cape Town"),
    place("me-central-1", "dxb1", "Dubai"),
];

fn database_place(database_address: &str) -> Option<&'static Place> {
    let host = database_address
        .split("://")
        .nth(1)?
        .split(['/', ':'])
        .next()?;
    host.split('.')
        .filter_map(|label| label.strip_prefix(DATABASE_REGION_PREFIX))
        .find_map(|region| PLACES.iter().find(|place| place.database_region == region))
}

fn server_city(server_region: &str) -> String {
    PLACES
        .iter()
        .find(|place| place.server_region == server_region)
        .map_or_else(|| server_region.to_string(), |place| place.city.to_string())
}

pub fn region_advice(database_address: &str, server_region: &str) -> Option<RegionAdvice> {
    let database = database_place(database_address)?;
    if database.server_region == server_region {
        return None;
    }
    Some(RegionAdvice {
        runs_in: server_city(server_region),
        database_in: database.city.to_string(),
        move_to: database.city.to_string(),
        move_to_code: database.server_region.to_string(),
    })
}
