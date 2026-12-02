use std::f32::consts::PI;

use bevy::{ecs::system::SystemParam, prelude::*};

use crate::{
    error::SimError::{self, BrokenNodesReference},
    track::{
        TrackNode, TrackSegment, TrackVariant,
        store::{NodeStore, SegmentStore},
    },
};

#[derive(Event)]
pub struct TrackNodesBuilt;

#[derive(Event)]
pub struct TrackBuilt;

#[derive(SystemParam)]
pub struct TrackBuilder<'w, 's> {
    node_store: ResMut<'w, NodeStore>,
    segment_store: ResMut<'w, SegmentStore>,
    commands: Commands<'w, 's>,
    node_transforms: Query<'w, 's, &'static Transform, With<TrackNode>>,
    nodes: Query<'w, 's, &'static mut TrackNode>,
}

impl<'w, 's> TrackBuilder<'w, 's> {
    pub fn node(&mut self, x: f32, y: f32) -> Entity {
        let e_node = self
            .commands
            .spawn((TrackNode::default(), Transform::from_xyz(x, y, 0.0)))
            .id();
        self.node_store.push(e_node);
        e_node
    }

    pub fn straight(&mut self, a: usize, b: usize) -> Result<Entity, SimError> {
        let e_nodes = [self.node_store.node(a)?, self.node_store.node(b)?];
        let nodes: Vec<Vec2> = match self.node_transforms.get_many(e_nodes) {
            Ok(n) => n.iter().map(|t| t.translation.xy()).collect(),
            Err(_) => return Err(BrokenNodesReference(e_nodes.to_vec())),
        };

        let length = Self::calculate_straight_length(nodes[0], nodes[1]);
        let node_angles = Self::calculate_straight_node_angles(nodes[0], nodes[1]);

        let e_segment = self
            .commands
            .spawn(TrackSegment {
                nodes: (e_nodes[0], e_nodes[1]),
                variant: TrackVariant::Straight,

                length,
                node_angles,
            })
            .id();

        self.segment_store.push(e_segment);
        self.propagate_neighbors(e_nodes, e_segment)?;
        Ok(e_segment)
    }

    pub fn curved(&mut self, a: usize, b: usize, c: usize) -> Result<Entity, SimError> {
        let e_nodes = [
            self.node_store.node(a)?,
            self.node_store.node(b)?,
            self.node_store.node(c)?,
        ];

        let nodes: Vec<Vec2> = match self.node_transforms.get_many(e_nodes) {
            Ok(n) => n.iter().map(|t| t.translation.xy()).collect(),
            Err(_) => return Err(BrokenNodesReference(e_nodes.to_vec())),
        };

        let (angle, radius, length) = Self::calculate_curved_data(nodes[0], nodes[1], nodes[2]);
        let node_angles = Self::calculate_curved_node_angles(nodes[0], nodes[1], nodes[2], angle);

        let e_segment = self
            .commands
            .spawn(TrackSegment {
                nodes: (e_nodes[0], e_nodes[1]),
                variant: TrackVariant::Curved {
                    center: e_nodes[2],
                    angle,
                    radius,
                },
                length,
                node_angles,
            })
            .id();

        self.segment_store.push(e_segment);
        self.propagate_neighbors(e_nodes, e_segment)?;
        Ok(e_segment)
    }

    pub fn nodes_built(&mut self) {
        self.commands.trigger(TrackNodesBuilt);
    }

    pub fn built(&mut self) {
        self.commands.trigger(TrackBuilt);
    }

    fn calculate_straight_length(a: Vec2, b: Vec2) -> f32 {
        (a - b).length()
    }

    fn calculate_curved_data(a: Vec2, b: Vec2, c: Vec2) -> (f32, f32, f32) {
        let angle_a = (a - c).to_angle();
        let angle_b = (b - c).to_angle();

        let angle = ((angle_b - angle_a + PI) % (2.0 * PI)) - PI;
        let radius = (a - c).length();
        let length = (angle * radius).abs();

        (angle, radius, length)
    }

    fn calculate_straight_node_angles(a: Vec2, b: Vec2) -> (f32, f32) {
        let a_angle = (b - a).to_angle();
        let b_angle = (a - b).to_angle();
        (a_angle, b_angle)
    }

    fn calculate_curved_node_angles(a: Vec2, b: Vec2, c: Vec2, angle: f32) -> (f32, f32) {
        let mut a_angle = (a - c).to_angle();
        let mut b_angle = (b - c).to_angle();

        if angle < 0.0 {
            a_angle -= PI / 2.0;
            b_angle += PI / 2.0;
        } else {
            a_angle += PI / 2.0;
            b_angle -= PI / 2.0;
        }

        (a_angle, b_angle)
    }

    fn propagate_neighbors<const N: usize>(
        &mut self,
        nodes: [Entity; N],
        segment: Entity,
    ) -> Result<(), SimError> {
        match self.nodes.get_many_mut(nodes) {
            Ok(mut n) => n.iter_mut().for_each(|n| n.neighbors.push(segment)),
            Err(_) => return Err(BrokenNodesReference(nodes.to_vec())),
        };
        Ok(())
    }
}
