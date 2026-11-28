use bevy::{ecs::system::SystemParam, prelude::*};

use crate::{
    error::SimError::{self, BrokenLandmarkReference},
    landmark::{Landmark, store::LandmarkStore},
    loc::{Dir, Loc, traverser::Traverser},
};

#[derive(SystemParam)]
pub struct Scanner<'w, 's> {
    traverser: Traverser<'w, 's>,
    landmarks: Query<'w, 's, (Entity, &'static Loc), With<Landmark>>,
    store: Res<'w, LandmarkStore>,
}

type Passed = (Entity, bool);

impl<'w, 's> Scanner<'w, 's> {
    pub fn scan(&self, a: Loc, b: Loc) -> Result<Vec<Passed>, SimError> {
        let mut cursor = a;
        let mut passed: Vec<Passed> = Vec::new();

        print!("{:?} -> {:?}", a, b);
        for _ in 0..5 {
            // check all landmarks on the current track
            let same_track = cursor.track == b.track;
            let bound_a = cursor.distance;
            print!("{:?}", cursor);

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

                            print!("{} <= {} <= {}", bound_b, ld, bound_a);
                            if bound_b <= ld && ld <= bound_a {
                                let aligned = landmark.1.dir == Dir::A;
                                passed.push((*e_landmark, aligned));

                                println!("PASSED{}?!?!", aligned);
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
                println!("BREAK");
                break;
            }
            self.traverser.next_track(&mut cursor)?;
        }
        println!("");
        Ok(passed)
    }
}
