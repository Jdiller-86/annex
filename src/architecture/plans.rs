//! Site survey and the private pattern book. Coordinates always run
//! from left to right looking in from the front street.
use super::*;
use glam::vec2;

#[derive(Clone, Copy, Default)]
pub(super) struct Site {
    pub corner: f32,
    left: f32,
    right: f32,
}

impl Site {
    pub fn survey(land: &Land, parcel: Parcel, streets: [bool; 2]) -> Self {
        let half = parcel.size * 0.5;
        let grade = |side: f32| {
            let x = side * (half.x - 2.).max(0.);
            let back = land.height(parcel.locate(vec2(x, half.y * 0.48)));
            let front = crate::road::grade(land, parcel.front + parcel.along() * x);
            back - front
        };
        let corner = match streets {
            [true, false] => -1.,
            [false, true] => 1.,
            _ => 0.,
        };
        Self {
            corner,
            left: grade(-1.),
            right: grade(1.),
        }
    }

    /// Keep the entrance drive away from the intersection. On a hillside
    /// prefer the approach with the smaller change of grade.
    pub fn drive(self, choice: f32) -> f32 {
        if self.corner != 0. {
            return -self.corner;
        }
        let difference = self.left.abs() - self.right.abs();
        if difference.abs() > 0.61 {
            return difference.signum();
        }
        if choice < 0.5 { 1. } else { -1. }
    }
}
