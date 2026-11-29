use bevy::{ecs::system::SystemParam, prelude::*};

use crate::{
    error::SimError::{
        self, BrokenLandmarkReference, BrokenNodeReference, BrokenSegmentReference,
        NoNeighborSegment,
    },
    landmark::{Landmark, store::LandmarkStore},
    loc::{Dir, Loc, traverser::select_direction},
    track::{TrackSegment, switch::NodeVariant},
};

#[derive(SystemParam)]
pub struct Scanner<'w, 's> {
    segments: Query<'w, 's, &'static TrackSegment>,
    nodes: Query<'w, 's, &'static NodeVariant>,
    landmarks: Query<'w, 's, (Entity, &'static Loc), With<Landmark>>,
    store: Res<'w, LandmarkStore>,
}

type Passed = (Entity, bool);

impl<'w, 's> Scanner<'w, 's> {
    pub fn scan(&self, a: Loc, b: Loc) -> Result<Vec<Passed>, SimError> {
        let mut cursor = a;
        let mut passed: Vec<Passed> = Vec::new();

        for _ in 0..5 {
            // check all landmarks on the current track
            let same_track = cursor.track == b.track;
            let bound_a = cursor.distance;

            let e_landmarks = self.store.landmarks_on(&cursor.track);
            if e_landmarks.len() > 0 {
                match cursor.dir {
                    Dir::A => {
                        let bound_b = if same_track { b.distance } else { 0.0 };
                        for e_landmark in e_landmarks.iter().rev() {
                            let landmark = match self.landmarks.get(*e_landmark) {
                                Ok(l) => l,
                                Err(_) => return Err(BrokenLandmarkReference(*e_landmark)),
                            };
                            let ld = landmark.1.distance;

                            if bound_b <= ld && ld <= bound_a {
                                let aligned = landmark.1.dir == Dir::A;
                                passed.push((*e_landmark, aligned));
                            }
                        }
                    }
                    Dir::B => {
                        let bound_b = if same_track { b.distance } else { f32::MAX };
                        for e_landmark in e_landmarks.iter() {
                            let landmark = match self.landmarks.get(*e_landmark) {
                                Ok(l) => l,
                                Err(_) => return Err(BrokenLandmarkReference(*e_landmark)),
                            };
                            let ld = landmark.1.distance;
                            if bound_b >= ld && ld >= bound_a {
                                let aligned = landmark.1.dir == Dir::B;
                                passed.push((*e_landmark, aligned));
                            }
                        }
                    }
                };
            }
            // decide to either continue to next segment or break
            if same_track {
                break;
            }
            self.next_track(&mut cursor)?;
        }
        Ok(passed)
    }

    pub fn next_track(&self, loc: &mut Loc) -> Result<(), SimError> {
        let current_track = match self.segments.get(loc.track) {
            Ok(s) => s,
            Err(_) => return Err(BrokenSegmentReference(loc.track)),
        };
        let e_switch = match loc.dir {
            Dir::A => current_track.nodes.0,
            Dir::B => current_track.nodes.1,
        };
        let switch = match self.nodes.get(e_switch) {
            Ok(n) => n,
            Err(_) => return Err(BrokenNodeReference(e_switch)),
        };
        let e_next = match switch.next_segment(loc.track) {
            Some(s) => s,
            None => return Err(NoNeighborSegment),
        };
        let next_track = match self.segments.get(e_next) {
            Ok(s) => s,
            Err(_) => return Err(BrokenSegmentReference(e_next)),
        };
        loc.track = e_next;
        loc.dir = select_direction(loc.dir, current_track, next_track);
        loc.distance = if next_track.nodes.0 == e_switch {
            0.0
        } else {
            next_track.length
        };
        Ok(())
    }
}
