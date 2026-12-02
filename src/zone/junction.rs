use bevy::prelude::*;

use crate::{
    error::SimError::{self, BrokenNodeReference, InvalidNodeVariant},
    signal::{Aspect, control::SignalControl},
    track::switch::{LockedSwitch, NodeVariant, SwitchUpdate},
    zone::{
        Zone, ZoneStatus, ZoneUpdate, builder::ZonesBuilt, junction::Junction::Merge2_1,
        store::SwitchJunctionLookup,
    },
};

pub struct JunctionPlugin;

impl Plugin for JunctionPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreStartup, SwitchJunctionLookup::init)
            .add_observer(preset_signals)
            .add_observer(zone_updated)
            .add_observer(switch_updated);
    }
}

#[derive(Component, Debug)]
pub enum Junction {
    Split1_2 {
        signal: Entity,
        switch: Entity,
    },
    Merge2_1 {
        signals: [Entity; 2],
        switch: Entity,
        control: usize,
    },
}

impl Junction {
    fn signal_aspect(&self, commands: &mut Commands, status: ZoneStatus) {
        let (control, signals) = match self {
            Junction::Split1_2 { signal, .. } => {
                commands.trigger(SignalControl {
                    signal: *signal,
                    aspect: match status {
                        ZoneStatus::Clear => Aspect::Green,
                        ZoneStatus::Occupied => Aspect::Red,
                    },
                });
                return;
            }
            Merge2_1 {
                signals, control, ..
            } => (*control, signals),
        };

        for i in 0..signals.len() {
            let aspect = match status {
                ZoneStatus::Clear => {
                    if control == i {
                        Aspect::Green
                    } else {
                        Aspect::Red
                    }
                }
                ZoneStatus::Occupied => Aspect::Red,
            };
            commands.trigger(SignalControl {
                signal: signals[i],
                aspect: aspect,
            });
        }
    }

    fn set_control(&mut self, new: usize) {
        match self {
            Junction::Split1_2 { .. } => {}
            Merge2_1 { control, .. } => *control = new,
        }
    }

    fn set_switches(
        &self,
        commands: &mut Commands,
        status: ZoneStatus,
        switches: &Query<&NodeVariant>,
    ) -> Result<(), SimError> {
        let e_switch = match self {
            Junction::Split1_2 { switch, .. } => switch,
            Merge2_1 { switch, .. } => switch,
        };

        let Ok(switch) = switches.get(*e_switch) else {
            return Err(BrokenNodeReference(*e_switch));
        };
        let NodeVariant::Switch { .. } = switch else {
            return Err(InvalidNodeVariant(*e_switch));
        };

        match status {
            ZoneStatus::Clear => commands.entity(*e_switch).remove::<LockedSwitch>(),
            ZoneStatus::Occupied => commands.entity(*e_switch).insert(LockedSwitch),
        };

        Ok(())
    }
}

fn preset_signals(
    _built: On<ZonesBuilt>,
    mut commands: Commands,
    junctions: Query<(&Zone, &Junction)>,
) {
    for (zone, junction) in junctions {
        junction.signal_aspect(&mut commands, zone.status());
    }
}

fn zone_updated(
    update: On<ZoneUpdate>,
    mut commands: Commands,
    junctions: Query<&Junction>,
    switches: Query<&NodeVariant>,
) {
    let ZoneUpdate {
        zone: e_junction,
        status,
    } = update.event();

    let Ok(junction) = junctions.get(*e_junction) else {
        return;
    };

    junction.signal_aspect(&mut commands, *status);
    if let Err(e) = junction.set_switches(&mut commands, *status, &switches) {
        eprintln!(
            "Problem setting switches on zone[{}] status \"{:?}\": {:?}",
            e_junction, status, e
        );
        return;
    }
}

fn switch_updated(
    updated: On<SwitchUpdate>,
    mut commands: Commands,
    mut junctions: Query<(&mut Junction, &Zone)>,
    junction_lookup: Res<SwitchJunctionLookup>,
) {
    let SwitchUpdate {
        switch: e_switch,
        control: new_control,
    } = *updated.event();

    let Some(e_junction) = junction_lookup.get(&e_switch) else {
        return;
    };
    let Ok((mut junction, zone)) = junctions.get_mut(*e_junction) else {
        return;
    };
    junction.set_control(new_control);
    junction.signal_aspect(&mut commands, zone.status());
}
