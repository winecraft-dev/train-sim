use bevy::{platform::collections::HashSet, prelude::*};

use crate::{
    landmark::LandmarkPassed,
    zone::{block::BlockPlugin, junction::JunctionPlugin, store::ZoneStore},
};

pub mod block;
pub mod builder;
pub mod junction;
pub mod store;

pub struct AxleCounterPlugin;

impl Plugin for AxleCounterPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(BlockPlugin)
            .add_plugins(JunctionPlugin)
            .add_systems(PreStartup, ZoneStore::init)
            .add_observer(axle_crossed);
    }
}

#[derive(Component)]
pub struct AxleCounter {
    zone: Entity,
}

#[derive(Component, Default)]
pub struct Zone {
    pub axles: HashSet<Entity>,
}

#[derive(Debug, Clone, Copy)]
pub enum ZoneStatus {
    Clear,
    #[allow(unused)]
    Occupied(usize),
}

impl Zone {
    pub fn status(&self) -> ZoneStatus {
        match self.axles.len() {
            0 => ZoneStatus::Clear,
            _ => ZoneStatus::Occupied(self.axles.len()),
        }
    }

    pub fn crossed(&mut self, axle: Entity, entry: bool) -> Option<ZoneStatus> {
        // TODO
        if entry {
            if self.axles.contains(&axle) {
            } else {
                self.axles.insert(axle);
            }
        } else {
            if self.axles.remove(&axle) {
            } else {
            }
        }
        None
    }
}

#[derive(Event)]
pub struct ZoneUpdate {
    zone: Entity,
    status: ZoneStatus,
}

#[allow(unused)]
fn axle_crossed(
    crossed: On<LandmarkPassed>,
    mut commands: Commands,
    counters: Query<&AxleCounter>,
    mut zones: Query<&mut Zone>,
) {
    let passed = crossed.event();

    let (e_zone, mut zone) = match counters.get(passed.landmark) {
        Ok(c) => match zones.get_mut(c.zone) {
            Ok(z) => (c.zone, z),
            Err(_) => return,
        },
        Err(_) => return,
    };

    let res = zone.crossed(passed.axle, passed.aligned);
    // emit event
}
