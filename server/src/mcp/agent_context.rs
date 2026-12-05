use crate::coordinate::Coordinate;
use crate::household::Household;
use crate::members::model::Actor;

pub struct AgentContext {
    pub coordinate: Coordinate,
    pub household: Household,
    pub actor: Actor,
    pub network: String,
}
