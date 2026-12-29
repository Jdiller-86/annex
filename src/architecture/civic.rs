//! Service lots use the same exterior materials and distance bands as zoned
//! buildings. The identifying volumes stay in view after the signs disappear.
mod arena;
mod landmarks;
mod parks;
mod public_space;
mod stations;
#[cfg(test)]
mod tests;
mod utilities;
mod works;

use super::*;
use crate::city::Service;

const NAVY: Vec3 = vec3(0.14, 0.29, 0.43);
const TEAL: Vec3 = vec3(0.12, 0.53, 0.52);
const GOLD: Vec3 = vec3(0.94, 0.65, 0.22);
const RED: Vec3 = vec3(0.79, 0.22, 0.15);
const SLATE: Vec3 = vec3(0.24, 0.31, 0.35);
const GRASS: Vec3 = vec3(0.50, 0.61, 0.32);
const WALK_HEIGHT: f32 = 0.075;
const SEATS: f32 = 5.8;
const MATCH_CLOCK: f32 = 12.2;
const FLOODLIGHTS: f32 = 12.3;
const PITCH: f32 = 11.47;
const PRACTICE: f32 = 11.48;

impl Kit<'_> {
    pub(super) fn civic(&mut self, k: Service) {
        match k {
            Service::Bus | Service::Metro => {}
            kind if kind.landscaped() => self.pad(GRASS, LAWN),
            Service::Water => self.pad(STONE * 0.86, PAVEMENT),
            Service::Power | Service::Waste => self.pad(STONE * 0.77, PAVEMENT),
            _ => self.pad(STONE, PAVEMENT),
        }
        match k {
            Service::Water => self.water(),
            Service::Power => self.power(),
            Service::Waste => self.recycling(),
            Service::Park => self.park(),
            Service::School => self.school(),
            Service::Health => self.clinic(),
            Service::Fire => self.fire(),
            Service::Police => self.police(),
            Service::Bus | Service::Metro => self.transit(k),
            Service::Wind
            | Service::Solar
            | Service::Pump
            | Service::Reactor
            | Service::Incinerator
            | Service::Landfill => self.works(k),
            Service::HighSchool
            | Service::College
            | Service::Library
            | Service::PoliceHq
            | Service::FireHq
            | Service::Hospital => self.campus(k),
            Service::Garden
            | Service::Tower
            | Service::TownHall
            | Service::Museum
            | Service::Plaza => self.landmark(k),
            Service::Sports | Service::Stadium => self.arena(k == Service::Stadium),
        }
    }

    // A narrow path on a grass parcel. Its kerb ramp follows the existing
    // lawn grade, but ends flush with the top of the path.
    pub(super) fn walk(&mut self, x: f32, width: f32, end: f32) {
        let front = -self.parcel.size.y * 0.5;
        self.block(
            vec3(x, 0., (front + end) * 0.5),
            vec3(width, WALK_HEIGHT, end - front),
            STONE,
            PAVEMENT,
            BLOCK,
        );
        self.apron(x, width, WALK_HEIGHT);
        self.parts.last_mut().unwrap().mount = Mount::Walk;
    }

    fn planter(&mut self, x: f32, z: f32, w: f32, d: f32) {
        let at = vec3(x, 0., z);
        self.block(at, vec3(w, 0.32, d), STONE * 0.81, PLASTER, STREET);
        self.block(
            at + Vec3::Y * 0.32,
            vec3(w - 0.23, 0.46, d - 0.23),
            color(0x56723e),
            HEDGE,
            STREET,
        );
    }

    pub(super) fn bench(&mut self, seat: Vec3, width: f32) {
        self.seating(seat, width, Vec3::Z);
    }

    // The backrest can run along either edge of a path.
    fn seating(&mut self, seat: Vec3, width: f32, back: Vec3) {
        let along = Vec3::Y.cross(back);
        let size = |w, h, d| along.abs() * w + Vec3::Y * h + back.abs() * d;
        let finish = color(0xab6941);
        for side in [-1., 1.] {
            self.block(
                seat + along * (side * width * 0.35),
                size(0.11, 0.43, 0.43),
                SLATE,
                METAL,
                CLOSE,
            );
        }
        self.block(
            seat + Vec3::Y * 0.43,
            size(width, 0.1, 0.51),
            finish,
            TIMBER,
            CLOSE,
        );
        self.block(
            seat + Vec3::Y * 0.52 + back * 0.21,
            size(width, 0.34, 0.085),
            finish,
            TIMBER,
            CLOSE,
        );
    }

    // Industrial and apparatus bay rollers sit proud of their dark reveals.
    fn shutter(&mut self, at: Vec3, width: f32, height: f32, paint: Vec3) {
        self.block(
            at,
            vec3(width + 0.28, height + 0.18, 0.23),
            CHARCOAL,
            METAL,
            BLOCK,
        );
        self.block(
            at - Vec3::Z * 0.13,
            vec3(width, height, 0.09),
            paint,
            ROLLER,
            BLOCK,
        );
    }
}
