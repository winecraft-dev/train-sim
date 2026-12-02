use bevy::ecs::entity::Entity;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SimError {
    #[error("reference to landmark broken: {0}")]
    BrokenLandmarkReference(Entity),

    #[error("reference to segment broken: {0}")]
    BrokenSegmentReference(Entity),

    #[error("reference to node broken: {0}")]
    BrokenNodeReference(Entity),

    #[error("reference to nodes broken: {0:?}")]
    BrokenNodesReference(Vec<Entity>),

    #[error("reference to train car broken: {0}")]
    BrokenTrainCarReference(Entity),

    #[error("reference to train rear axle broken: {0}")]
    BrokenRearAxleReference(Entity),

    #[error("segments[{0}] not in store")]
    SegmentNotInStore(usize),

    #[error("node[{0}] not in store")]
    NodeNotInStore(usize),

    #[error("no neighboring track found")]
    NoNeighborSegment,

    #[error("node[{0}] not of segment[{1}]")]
    NodeNotOfSegment(Entity, Entity),

    #[error("invalid signal location: {0:?}")]
    InvalidSignalLoc(Box<SimError>),

    #[error("invalid observable bound location: {0:?}")]
    InvalidObservableBoundLoc(Box<SimError>),

    #[error("invalid train location: {0:?}")]
    InvalidTrainLoc(Box<SimError>),

    #[error("invalid junction variant ({0}:{1})")]
    InvalidJunctionVariant(usize, usize),

    #[error("invalid train axle location: {0:?}")]
    InvalidRearAxleLoc(Box<SimError>),

    #[error("invalid node variant, expected switch: {0:?}")]
    InvalidNodeVariant(Entity),

    #[error("no rear axle found for car: {0:?}")]
    NoRearAxle(Entity),

    #[error("no cars found for train: {0:?}")]
    NoCars(Entity),

    #[error("no switches provided for junction: {0:?}")]
    NoSwitchesForJunction(Entity),

    #[error("conversion from wire format failed: {0:?}")]
    WireConversionFailed(Box<SimError>),
}
