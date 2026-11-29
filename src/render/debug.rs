use bevy::{color::palettes::css, prelude::*};

use crate::{
    landmark::Landmark,
    loc::{Dir, Loc},
    signal::{Aspect, ObservableBound, Signal},
    track::{TrackNode, TrackSegment, TrackVariant, switch::NodeVariant},
    train::{Car, Train, axle::Axle},
    zone::{AxleCounter, Zone, ZoneStatus},
};

pub struct DebugRenderPlugin;

impl Plugin for DebugRenderPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, init_config).add_systems(
            Update,
            (
                render_tracks,
                render_trains,
                render_signals,
                render_zones,
                render_facing.run_if(should_render_directions),
                render_locations.run_if(should_render_locations),
                render_switches,
            )
                .chain(),
        );
    }
}

#[derive(Resource, Default)]
pub struct RenderConfig {
    pub directions: bool,
    pub locations: bool,
    pub blocks: bool,
}

fn should_render_directions(config: Res<RenderConfig>) -> bool {
    config.directions
}

fn should_render_locations(config: Res<RenderConfig>) -> bool {
    config.locations
}

fn init_config(mut commands: Commands) {
    commands.insert_resource(RenderConfig::default());
}

fn render_tracks(
    mut gizmos: Gizmos,
    nodes: Query<&Transform, With<TrackNode>>,
    segments: Query<(Entity, &TrackSegment)>,
) {
    for (e_segment, segment) in segments {
        let a = nodes.get(segment.nodes.0).unwrap().translation.xy(); // pretty common use case to get a node's position, maybe make a SystemParam
        let b = nodes.get(segment.nodes.1).unwrap().translation.xy();
        match segment.variant {
            TrackVariant::Straight => {
                gizmos.line_2d(a, b, css::DIM_GRAY);
            }
            TrackVariant::Curved {
                center,
                angle: _,
                radius: _,
            } => {
                let center = nodes.get(center).unwrap().translation;
                gizmos.short_arc_2d_between(center.xy(), a, b, css::DIM_GRAY);
            }
        };
        let center = (a + b) / 2.0;
        gizmos.text_2d(center, &e_segment.to_string(), 5.0, Vec2::ZERO, css::AQUA);
    }
}

fn render_trains(
    mut gizmos: Gizmos,
    trains: Query<(Entity, &Transform, &Train)>,
    cars: Query<(Entity, &Transform), (With<Car>, Without<Train>)>,
    rear_axles: Query<&Transform, (With<Axle>, Without<Car>, Without<Train>)>,
    children: Query<&Children>,
) {
    for (e_train, train_pos, train) in trains {
        let Ok(c_train) = children.get(e_train) else {
            continue;
        };

        let cars: Vec<(Entity, Vec2)> = c_train
            .iter()
            .filter_map(|e| cars.get(e).ok())
            .map(|(e, t)| (e, t.translation.xy()))
            .collect();

        for (e_car, car_pos) in cars {
            let Ok(c_car) = children.get(e_car) else {
                continue;
            };

            let rear_pos: Vec2 = c_car
                .iter()
                .filter_map(|e| rear_axles.get(e).ok())
                .map(|t| t.translation.xy())
                .collect::<Vec<Vec2>>()[0]; // CLEANUP
            render_car(&mut gizmos, car_pos, rear_pos, train);
        }

        let car_pos = train_pos.translation.xy();
        let rear_pos: Vec2 = c_train
            .iter()
            .filter_map(|e| rear_axles.get(e).ok())
            .map(|t| t.translation.xy())
            .collect::<Vec<Vec2>>()[0]; // CLEANUP
        render_car(&mut gizmos, car_pos, rear_pos, train);
    }
}

#[allow(unused)]
fn render_car(gizmos: &mut Gizmos, car_pos: Vec2, rear_pos: Vec2, train: &Train) {
    let center = car_pos - (car_pos - rear_pos) / 2.0;
    let angle = (car_pos - rear_pos).to_angle();
    gizmos.rect_2d(
        Isometry2d::new(center, Rot2::radians(angle)),
        Vec2::new(70.0, 20.0), // USE TRAIN VALUES
        css::GRAY,
    );
}

fn render_switches(
    mut gizmos: Gizmos,
    segments: Query<&TrackSegment>,
    switches: Query<(Entity, &Transform, &NodeVariant)>,
    nodes: Query<&Transform, With<TrackNode>>,
) {
    for (e_switch, transform, switch) in switches {
        let position = transform.translation.xy();
        gizmos.circle_2d(position, 1.0, css::BLACK);
        match switch {
            NodeVariant::Switch {
                control,
                inlet: _,
                outlet,
            } => {
                // repeated block of code :3
                let active = outlet[*control];
                let active_segment = segments.get(active).unwrap();
                let select_node = active_segment.opposite(e_switch).unwrap();
                let select_pos = nodes.get(select_node).unwrap().translation.xy();
                let direction = (select_pos - position).normalize() * 55.0;
                gizmos.rounded_rect_2d(position, Vec2::new(5.0, 5.0), css::DARK_CYAN);
                gizmos.arrow_2d(position, position + direction, css::BLUE);
            }
            _ => {}
        };
    }
}

fn render_facing(
    mut gizmos: Gizmos,
    facing: Query<(&Loc, &Transform)>,
    segments: Query<&TrackSegment>,
    switches: Query<&Transform>,
) {
    for (loc, facing_pos) in facing {
        let facing_pos = facing_pos.translation.xy();
        let segment = segments.get(loc.track).unwrap();
        let facing_switch = match loc.dir {
            Dir::A => segment.nodes.0,
            Dir::B => segment.nodes.1,
        };
        let switch_pos = switches.get(facing_switch).unwrap().translation.xy();
        let arrow_pos = (switch_pos - facing_pos).normalize() * 20.0 + facing_pos;
        gizmos.arrow_2d(facing_pos, arrow_pos, css::ORANGE);
    }
}

fn render_locations(
    mut gizmos: Gizmos,
    locations: Query<(&Transform, Option<&Landmark>), With<Loc>>,
) {
    for (transform, landmark) in locations {
        let color = match landmark {
            Some(_) => css::PURPLE,
            None => css::HOT_PINK,
        };
        gizmos.circle_2d(transform.translation.xy(), 1.0, color);
    }
}

fn render_signals(
    mut gizmos: Gizmos,
    signals: Query<(&Transform, &Signal)>,
    obv_bounds: Query<&Transform, With<ObservableBound>>,
) {
    for (pos, signal) in signals {
        let pos = pos.translation.xy();
        let color = match signal.aspect {
            Aspect::Red => css::RED,
            Aspect::Green => css::GREEN,
        };

        gizmos.circle_2d(pos, 10.0, color);
    }

    for pos in obv_bounds {
        let pos = pos.translation.xy();
        gizmos.cross_2d(pos, 5.0, css::RED);
    }
}

fn render_zones(
    mut gizmos: Gizmos,
    zones: Query<(Entity, &Zone)>,
    counters: Query<&Transform, With<AxleCounter>>,
    children: Query<&Children>,
) {
    for (e_zone, zone) in zones {
        let Ok(children) = children.get(e_zone) else {
            continue;
        };
        let counter_positions: Vec<Vec2> = children
            .iter()
            .filter_map(|e| counters.get(e).ok())
            .map(|t| t.translation.xy())
            .collect();

        let mut occupation: usize = 0;
        let color = match zone.status() {
            ZoneStatus::Clear => css::MAGENTA,
            ZoneStatus::Occupied => {
                occupation = zone.axles.len();
                css::DARK_MAGENTA
            }
        };

        let center: Vec2 = counter_positions.iter().sum::<Vec2>() / counter_positions.len() as f32;
        for cpos in counter_positions {
            gizmos.line_2d(cpos, center, css::MEDIUM_PURPLE);
        }
        gizmos.text_2d(
            center,
            &format!("<{}>", occupation),
            12.0,
            Vec2::ZERO,
            color,
        );
    }
}
