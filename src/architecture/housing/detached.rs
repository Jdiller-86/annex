use super::*;

mod borders;
mod roofs;

const TREAD_WIDTH: f32 = 1.87;
const GATE_SETBACK: f32 = 0.79;
const GATE_PIER_WIDTH: f32 = 0.46;

use plans::{Attic, Canopy, Cottage, Design, HouseForm, Roof};

#[derive(Clone, Copy)]
struct House {
    p: Plan,
    form: HouseForm,
    design: &'static Design<Cottage>,
    roof: Roof,
    wealth: u8,
    // Positive distances along 'side' run towards the drive, even when mirrored.
    side: f32,
    front: Vec3,
    drive: f32,
    lane_width: f32,
    slim: bool,
    projection: f32,
    brick: bool,
    trim: Vec3,
    wood: Vec3,
    // A glazed room or an enclosed return takes the bays opposite the drive.
    return_bay: bool,
}

#[derive(Default)]
struct Backyard {
    /// Clearance for the trunk on the side opposite the drive.
    reserved: f32,
    /// The near end of a pool deck or the threshold of a shed.
    path: Option<Vec3>,
}

struct Porch {
    landing: Vec3,
    // The edge facing the shade tree, measured from the house centre.
    inside: f32,
    eave_z: f32,
}

struct Walk {
    porch: Porch,
    width: f32,
    // Street-facing edge of the cross path when the entrance shares the drive.
    turn: Option<f32>,
}

impl Walk {
    fn gate_post(&self, side: f32) -> f32 {
        self.porch.landing.x + side * (0.5 * (self.width + GATE_PIER_WIDTH) + 0.23)
    }
}

impl House {
    fn drive_edge(&self) -> f32 {
        self.drive - self.side * self.lane_width * 0.5
    }

    fn entry(&self, seed: f32) -> (Vec3, f32) {
        let bays = plans::house_bays(self.p.width, self.brick, seed);
        let bay = self.p.width / bays as f32;
        let index = self.design.entrance(bays, self.return_bay, false);
        (self.front + Vec3::X * (self.side * index * bay), bay)
    }

    fn rear_door(&self, seed: f32) -> Vec3 {
        let (_, bay) = self.entry(seed);
        let count = (self.p.width / bay).round() as u32;
        let offset = self.design.entrance(count, false, true) * bay * self.side;
        self.front + vec3(offset, 0., self.p.depth)
    }

    fn wall_top(&self) -> f32 {
        self.p.floor_height * self.p.floors as f32 + 0.40
    }
}

impl Kit<'_> {
    /// Grass of one street. A tended lawn is only a little greener.
    pub(in crate::architecture) fn lawn(&self, wealth: u8) -> Vec3 {
        let shade = 0.55 * random(self.parcel.street() ^ 15) + 0.10 * self.r(15);
        let lawn = color(0x6b8245).lerp(color(0x96a05e), shade - 0.05 * wealth as f32);
        if self.family == Family::Garden {
            lawn.lerp(color(0x5b864b), 0.52)
        } else {
            lawn
        }
    }

    pub(in crate::architecture) fn house(
        &mut self,
        mut p: Plan,
        lot: &Lot,
        site: plans::Site,
        cladding: crate::architecture::Cladding,
    ) {
        use HouseForm::*;
        let mut form = [
            Cape, Ranch, FrontGable, CrossGable, Pavilion, Gambrel, Bungalow,
        ][self.street_form()];
        let edge = self.parcel.size * 0.5;
        let wealth = lot.wealth.clamp(1, 3);
        // On a wide enough frontage a corner window can occupy a whole
        // bay. The entrance and drive still use the usual street grid.
        let bay_rate = match self.family {
            Family::Contemporary => 0.,
            Family::Garden => 0.051,
            Family::Heritage => 0.108,
        } * wealth as f32;
        if p.width > 7.3
            && (self.r(713) < bay_rate || (site.corner != 0. && self.family == Family::Heritage))
        {
            form = CornerBay;
        }
        let side = site.drive(self.r(12));
        let design = site.house(form, p, self.seed);
        let form = design.build.form;
        let slim = self.parcel.size.x < SLIM;
        let lane_width = if slim {
            2.5
        } else {
            2.88 + 0.32 * wealth as f32 + self.r(619) * 0.34
        };
        let drive = if slim {
            side * (edge.x - 0.25 - lane_width * 0.5)
        } else {
            side * (edge.x - 3.04 - 0.66 * self.r(11))
        };
        // Clear the largest garage eave, the house soffit and the side fence.
        let offset = if slim {
            edge.x - p.width * 0.5 - 0.78
        } else {
            (0.38 + self.r(13) * 3.38)
                .max(p.width * 0.5 + 3.45 - drive.abs())
                .min(edge.x - p.width * 0.5 - 1.28)
        };
        let projection = design.build.projection * (0.981 + 0.047 * self.r(94));
        // The whole street keeps to one building line.
        let street = self.parcel.street();
        let line = 5.7 + 2.3 * random(street ^ 14);
        let setback = (line + 0.9 * self.r(14))
            .max(projection + 5.35)
            .min(2. * edge.y - p.depth - 3.35);

        let wood = color(0x795036).lerp(color(0xb67d4f), self.r(614));
        let (brick, trim) = match self.family {
            Family::Heritage => (
                self.r(86)
                    < if matches!(form, Cape | Gambrel) {
                        0.44
                    } else {
                        0.87
                    },
                WHITE.lerp(color(0xebd3a6), self.r(616) * 0.62),
            ),
            Family::Contemporary => {
                // Cedar, brick and metal cladding on the same glazing grid.
                // Pair the roof with the wall, preserving the seeded undertone.
                let (wall, roof, brick) = [
                    (0xb96f53, 0x404853, true),
                    (0xe4dac0, 0x586475, false),
                    (0x71838a, 0x434f55, false),
                    (0xc2976a, 0x4b5359, false),
                    (0x87523e, 0x365563, true),
                    (0x98a389, 0x7b5644, false),
                    (0xdedcce, 0x426259, false),
                    (0x56626a, 0x9da5a1, false),
                ][hash(self.seed ^ 1029) as usize % 8];
                p.wall = p.wall.lerp(color(wall), 0.74);
                p.tile = p.tile.lerp(color(roof), 0.72);
                (
                    brick,
                    if p.wall.y > 0.64 {
                        color(0x273744)
                    } else {
                        WHITE
                    },
                )
            }
            Family::Garden => (self.r(86) < 0.23, wood.lerp(color(0xffdfac), 0.26)),
        };
        if self.family != Family::Contemporary {
            // Keep neighbouring houses related by their local stone and
            // paint while allowing a different roof age and covering.
            let finishes = if brick {
                [
                    (0x8a4233, 0x353643),
                    (0xb0553c, 0x354e59),
                    (0x964d40, 0x50424a),
                    (0xe2caab, 0x9a462b),
                    (0xac7052, 0x39404b),
                    (0x86423a, 0x496961),
                    (0x995039, 0x3a3331),
                    (0xeecc8e, 0x516075),
                ]
            } else {
                [
                    (0xece4cc, 0x515c68),
                    (0x9fb4b0, 0x3f5061),
                    (0xd7a585, 0x51474a),
                    (0xf4eadb, 0x904022),
                    (0xb46a59, 0x514844),
                    (0xa2afa3, 0x394849),
                    (0xe2c18e, 0x715547),
                    (0xb5c3d4, 0x3d3940),
                ]
            };
            let (wall, tile) = finishes[hash(self.seed ^ 0x41c6) as usize % finishes.len()];
            p.wall = p.wall.lerp(color(wall), 0.77);
            p.tile = p.tile.lerp(color(tile), 0.84);
        }
        if let Some(wall) = cladding.walls {
            p.wall = wall;
        }
        if let Some(tile) = cladding.tiles {
            p.tile = tile;
        }
        let roof = cladding
            .roof
            .unwrap_or(if self.family == Family::Contemporary {
                design.build.modern
            } else {
                design.build.roof
            });
        let house = House {
            p,
            roof,
            form,
            design,
            wealth,
            side,
            drive,
            brick,
            wood,
            trim,
            projection,
            return_bay: projection > 0. || self.family == Family::Contemporary,
            lane_width,
            slim,
            front: vec3(-side * offset, 0., setback - edge.y),
        };
        let base = house.front + Vec3::Z * (p.depth * 0.5);
        let h = house.wall_top();
        self.block(
            base,
            vec3(p.width + 0.26, 0.129, p.depth + 0.26),
            STONE,
            PLASTER,
            STREET,
        );
        self.piece(
            Shape::Shell,
            base,
            vec3(p.width, h, p.depth),
            p.wall,
            if brick { BRICK } else { SIDING },
            FAR,
        );
        self.parts.last_mut().unwrap().mount = design.mount(side < 0., house.return_bay);
        let eave = base + Vec3::Y * h;
        if self.family != Family::Contemporary {
            self.block(
                eave - Vec3::Y * 0.21,
                vec3(
                    p.width + 1.65 * design.build.eave,
                    0.215,
                    p.depth + 1.73 * design.build.eave,
                ),
                trim,
                PLASTER,
                HOUSE_ROOF,
            );
        }
        let (entry, bay) = house.entry(self.r(301));
        self.house_roof(house, eave, bay);
        let porch = self.porch(house, entry, bay);
        let (garage_end, walk) = self.driveway(house, porch);
        self.garden(house, garage_end, walk, site.back_steps());
    }

    fn house_roof(&mut self, home: House, eave: Vec3, bay: f32) {
        use HouseForm::*;
        let House {
            p,
            side,
            form,
            trim,
            wood,
            ..
        } = home;
        let (w, d) = (p.width, p.depth);
        // Reserve whole bays for the return. Leave the central window clear
        // on odd grids and room for the porch verge on even grids.
        let bays = (w / bay).round() as u32;
        let covered = (bays / 2) as f32 * bay;
        if self.family == Family::Contemporary {
            self.glass_room(home, eave, covered);
            return;
        }
        let garden = self.family == Family::Garden;
        let design = &home.design.build;
        let roof = match home.roof {
            Roof::Gable | Roof::Front => Shape::Gable,
            Roof::Gambrel => Shape::Gambrel,
            Roof::Hip => Shape::Hip,
            Roof::Dutch => Shape::Dutch,
            Roof::Jerkinhead => Shape::Jerkinhead,
            Roof::Saltbox => Shape::Saltbox,
            Roof::Mansard => Shape::Mansard,
            Roof::Shed => Shape::ShedRoof,
            Roof::Flat => Shape::Box,
        };
        let verge = 2. * design.eave * if garden { 1.114 } else { 1. };
        let across = matches!(home.roof, Roof::Front | Roof::Jerkinhead);
        let span = if across { w + verge } else { d + verge };
        let slope = design.pitch * (0.941 + 0.153 * self.r(16));
        let rise = if home.roof == Roof::Flat {
            0.22
        } else if home.roof == Roof::Shed {
            (span * 0.228).clamp(1.25, 3.27)
        } else if garden {
            (span * 0.421 * slope).clamp(1.46, 4.46)
        } else {
            (span * 0.542 * slope).clamp(1.93, 5.48)
        };
        let size = vec3(w + verge, rise, d + verge);
        let standing_seam = self.r(24) < if garden { 0.32 } else { 0.136 };
        let finish = if home.roof == Roof::Flat {
            MEMBRANE
        } else if standing_seam || home.roof == Roof::Shed {
            SEAM
        } else {
            SHINGLE
        };
        let idx = self.parts.len();
        let extent = if across {
            vec3(size.z, size.y, size.x)
        } else {
            size
        };
        self.piece(roof, eave, extent, p.tile, finish, FAR);
        if across {
            self.parts[idx].data.origin[3] += std::f32::consts::FRAC_PI_2;
        }
        if design.attic == Attic::Lights {
            let seed = &mut self.parts[idx].data.color[3];
            *seed = seed.floor() + 0.683 + 0.29 * seed.fract();
        }
        if form == CornerBay {
            self.corner_bay(home, bay, rise);
        } else if home.projection > 0. {
            // Extend the cross ridge until the primary slope swallows it.
            // A hip's side slopes also limit how high the return may rise.
            let reveal = if bays.is_multiple_of(2) { 0.43 } else { 0.16 };
            let span = covered - 0.08 - reveal;
            let offset = (w - span) * 0.5 - 0.08;
            let at = home.front + vec3(-side * offset, 0., -home.projection);
            let bay = at + Vec3::Z * (home.projection * 0.5 + 0.07);
            self.block(
                bay,
                vec3(span + 0.24, 0.35, home.projection + 0.38),
                STONE,
                PLASTER,
                STREET,
            );
            self.block(
                bay,
                vec3(span, eave.y - 0.05, home.projection + 0.14),
                p.wall.lerp(trim, 0.12),
                SIDING,
                DISTRICT,
            );
            for part in self.parts.iter_mut().rev().take(2) {
                part.mount = Mount::Projection;
            }
            let limit = if roof == Shape::Hip {
                ((0.5 - offset / size.x) / 0.31 - 0.03).min(0.78)
            } else {
                0.86
            };
            let peak = (0.34 * span).min(rise * limit);
            let run = home.projection + 0.18 + (peak / rise) * size.z * 0.5;
            let lip = at + vec3(0., eave.y - 0.05, -0.39);
            self.block(
                lip + vec3(0., -0.2, 0.5 * home.projection + 0.39),
                vec3(span + 0.53, 0.21, home.projection + 0.72),
                trim,
                PLASTER,
                HOUSE_ROOF,
            );
            if matches!(home.roof, Roof::Flat | Roof::Shed) {
                self.block(
                    lip + Vec3::Z * (home.projection * 0.5 + 0.39),
                    vec3(span + 0.64, 0.193, home.projection + 0.82),
                    p.tile,
                    MEMBRANE,
                    DISTRICT,
                );
            } else {
                self.front_gable(
                    lip + Vec3::Z * (0.5 * run),
                    vec3(span + 0.65, peak, run),
                    p.tile,
                    finish,
                    DISTRICT,
                );
            }
        } else if design.attic == Attic::Dormers
            && rise > 2.46
            && !matches!(home.roof, Roof::Shed | Roof::Front)
        {
            self.dormers(home, eave, size, roof, finish);
        }
        if design.attic == Attic::Lantern
            && (garden || home.wealth >= 2)
            && !matches!(home.roof, Roof::Flat | Roof::Shed)
        {
            // A timber clerestory along the ridge has an independent light
            // roof. The exposed band stays clear of the return and the porch.
            let span = w * if form == Pavilion { 0.42 } else { 0.59 };
            let at = eave + Vec3::Y * (rise - 0.57);
            let h = 1.17 + 0.43 * self.r(17);
            self.block(at, vec3(span, h, d * 0.25), DARK_GLASS, GLASS, HOUSE_ROOF);
            self.piece(
                roof,
                at + Vec3::Y * h,
                vec3(span + 0.78, 0.63, d * 0.25 + 0.86),
                p.tile,
                SEAM,
                HOUSE_ROOF,
            );
            for x in [-0.39, 0., 0.39] {
                self.block(
                    at + Vec3::X * (x * span),
                    vec3(0.16, h, d * 0.25 + 0.1),
                    wood,
                    TIMBER,
                    CLOSE,
                );
            }
        } else if self.r(22) > if garden { 0.27 } else { 0.09 } {
            self.chimney(home, eave, size, roof);
        }
    }

    /// Sunroom and asymmetric parapet. The glazing replaces whole window
    /// bays. A deep return gets the same front edge as a traditional wing.
    fn glass_room(&mut self, home: House, eave: Vec3, covered: f32) {
        let House {
            p,
            form,
            side,
            trim,
            ..
        } = home;
        let (w, d) = (p.width, p.depth);
        let span = covered - 0.22;
        let reach = home.projection.max(0.52);
        let center = home.front - Vec3::X * (side * (w - covered) * 0.5);
        let ledge = center - Vec3::Z * (reach * 0.5);
        let bay = vec3(span, eave.y, reach + 0.11);
        self.block(ledge, bay, color(0x527986), CURTAIN, DISTRICT);
        self.block(
            ledge,
            vec3(span + 0.32, 0.35, reach + 0.27),
            WHITE,
            PLASTER,
            STREET,
        );
        for part in self.parts.iter_mut().rev().take(2) {
            part.mount = Mount::Projection;
        }
        // Keep the return and entrance under one roof. The single-pitch
        // version puts high windows along the street-facing edge.
        let modern = home.roof;
        let rise = if modern == Roof::Flat {
            0.29
        } else {
            (d * (0.15 + 0.12 * self.r(16)) * home.design.build.pitch.sqrt()).clamp(1.42, 3.28)
        };
        let overhang = home.design.build.eave * 1.71;
        let size = vec3(w + overhang, rise, d + overhang);
        match modern {
            Roof::Shed => {
                self.piece(Shape::ShedRoof, eave, size, p.tile, SEAM, FAR);
                let lintel = eave - Vec3::Z * (size.z * 0.5);
                self.block(
                    lintel + Vec3::Y * (rise * 0.45),
                    vec3(w - 0.16, rise * 0.41, 0.14),
                    DARK_GLASS,
                    GLASS,
                    HOUSE_ROOF,
                );
                self.block(
                    lintel + Vec3::Y * (rise - 0.18),
                    vec3(w + 1., 0.20, 0.51),
                    trim,
                    PLASTER,
                    STREET,
                );
            }
            Roof::Front => self.front_gable(eave, size, p.tile, SEAM, FAR),
            Roof::Hip => self.piece(Shape::Hip, eave, size, p.tile, SEAM, FAR),
            Roof::Gable => self.piece(Shape::Gable, eave, size, p.tile, SEAM, FAR),
            Roof::Gambrel => self.piece(Shape::Gambrel, eave, size, p.tile, SHINGLE, FAR),
            _ => self.block(eave, size, p.tile, METAL, FAR),
        }
        let cap = ledge + Vec3::Y * (eave.y - 0.24);
        self.block(
            cap,
            vec3(span + 0.61, 0.49, reach + 0.94),
            trim,
            PLASTER,
            HOUSE_ROOF,
        );
        if p.floors > 1 {
            self.block(
                ledge + Vec3::Y * p.floor_height,
                vec3(span + 0.32, 0.23, reach + 0.72),
                trim,
                PLASTER,
                HOUSE_ROOF,
            );
        }
        let extension = match form {
            HouseForm::Ranch | HouseForm::Pavilion => 0.48,
            HouseForm::FrontGable | HouseForm::Bungalow => 1.14,
            _ => 0.77,
        };
        let blade = ledge - Vec3::X * side * (span * 0.5 - 0.18);
        self.block(
            blade,
            vec3(0.61, eave.y + extension, reach + 0.85),
            home.wood,
            TIMBER,
            HOUSE_ROOF,
        );
        for x in [0.56, 0.84] {
            self.block(
                blade + vec3(side * x, 0.32, -reach * 0.5 - 0.14),
                vec3(0.09, eave.y - 0.52, 0.29),
                home.wood,
                TIMBER,
                CLOSE,
            );
        }
        if modern != Roof::Flat {
            if self.r(1047) < 0.56 {
                // A chimney on the garden slope. Start inside the roof
                // and carry through the highest possible local roofline.
                let slope = match modern {
                    Roof::Shed => 0.37,
                    Roof::Front => 0.55,
                    _ => 0.64,
                };
                let at = eave + vec3(side * w * 0.29, -0.06, d * 0.21);
                let top = rise * slope + 0.87;
                self.block(
                    at,
                    vec3(0.76, top, 0.87),
                    home.wood.lerp(STONE, 0.56),
                    PLASTER,
                    HOUSE_ROOF,
                );
                self.block(
                    at + Vec3::Y * top,
                    vec3(0.95, 0.17, 1.05),
                    CHARCOAL,
                    METAL,
                    CLOSE,
                );
            }
            return;
        }
        let roof = eave + vec3(side * w * 0.09, 0.28, d * 0.04);
        if form == HouseForm::Gambrel {
            let width = w * (0.38 + 0.21 * self.r(625));
            let h = 1.07 + extension;
            self.block(
                roof,
                vec3(width, h, d * 0.37),
                p.accent,
                CURTAIN,
                HOUSE_ROOF,
            );
            self.block(
                roof + Vec3::Y * h,
                vec3(width + 0.83, 0.28, d * 0.37 + 0.95),
                trim,
                PLASTER,
                HOUSE_ROOF,
            );
        } else {
            self.block(
                roof,
                vec3(w * 0.66, 0.17, d * 0.52),
                DARK_GLASS,
                SOLAR,
                HOUSE_ROOF,
            );
        }
    }

    fn porch(&mut self, home: House, entry: Vec3, bay: f32) -> Porch {
        use HouseForm::*;
        let House {
            p,
            form,
            side,
            trim,
            wood,
            wealth,
            front,
            ..
        } = home;
        let garden = self.family == Family::Garden;
        let modern = self.family == Family::Contemporary;
        let verandah =
            wealth == 3 || (wealth == 2 && (garden || matches!(form, Bungalow | Ranch | Gambrel)));
        let timber = garden || (!modern && matches!(form, Ranch | Bungalow | Gambrel));
        let post = if timber { wood } else { trim };
        let door = (entry.x - front.x) * side;
        let inner = if home.return_bay {
            0.26
        } else {
            -p.width * 0.5 + 0.04
        };
        let outer = p.width * 0.5 - 0.04;
        let fraction = home.design.build.porch;
        let requested = if verandah {
            (p.width * (fraction + 0.085 * self.r(57))).max(3.37)
        } else {
            (bay + 0.17 + fraction * 0.88).clamp(3.15, 4.43)
        };
        let width = requested.min(outer - inner);
        let x = door.max(inner + 0.5 * width).min(outer - 0.5 * width);
        let depth = if verandah {
            2.13 + 0.42 * self.r(58)
        } else {
            1.34 + 0.48 * self.r(58)
        };
        let deck = front + vec3(side * x, 0., -depth * 0.5);
        // The door follows the window grid. On a narrow return the steps
        // need to move inboard to clear the posts and their masonry caps.
        let posts = !modern || verandah;
        let piers = verandah && !garden && !modern;
        let inset = 0.22;
        let post_width = 0.21;
        let pier_cap = 0.45;
        let margin = if posts {
            inset + 0.5 * if piers { pier_cap } else { post_width }
        } else {
            0.
        };
        let room = (0.5 * (width - TREAD_WIDTH) - margin - 0.04).max(0.);
        let stair = vec3(
            entry.x.clamp(deck.x - room, deck.x + room),
            0.,
            front.z - depth,
        );
        let rail = if verandah { 0.33 } else { 0.26 };
        self.block(
            deck,
            vec3(width, rail, depth + 0.03),
            if verandah { wood } else { STONE },
            if verandah { TIMBER } else { PLASTER },
            STREET,
        );
        self.parts.last_mut().unwrap().mount = Mount::Porch;
        #[cfg(feature = "households")]
        let fittings = self.parts.len();
        // The leaf, jambs and head are part of the wall mesh. Only the
        // threshold extends out to the landing, above its top surface.
        self.block(
            entry + vec3(0., rail, -0.029),
            vec3(1.324, 0.036, 0.36),
            trim,
            DOOR,
            STREET,
        );

        let cap = deck + Vec3::Y * 2.95;
        let lintel = self.parts.len();
        self.block(
            cap,
            vec3(width + 0.21, 0.23, depth + 0.31),
            post,
            if garden { TIMBER } else { PLASTER },
            STREET,
        );
        let top = cap + Vec3::Y * 0.21;
        if garden {
            // Project the rafters past the eave and tuck a climbing vine
            // over the front beam, leaving the door and walk unobstructed.
            self.piece(
                Shape::Hedge,
                top - vec3(0., 0.245, depth * 0.5 - 0.07),
                vec3(width + 0.28, 0.68, 0.82),
                color(0x668341),
                HEDGE,
                STREET,
            );
            let blooms = 0.62 * self.r(811);
            let vine = self.parts.last_mut().unwrap();
            vine.mount = Mount::Wall;
            vine.data.color[3] = blooms;
            for x in [-0.43, -0.14, 0.14, 0.43] {
                self.block(
                    top + vec3(x * width, -0.12, -0.27),
                    vec3(0.17, 0.21, depth + 0.66),
                    trim,
                    TIMBER,
                    CLOSE,
                );
            }
        } else if !modern && home.design.build.canopy != Canopy::Flat {
            let size = vec3(
                width + 0.36,
                (0.21 * width).min(if p.floors == 2 { 0.71 } else { 1.13 }),
                depth + 0.49,
            );
            if home.design.build.canopy == Canopy::Hip
                || (verandah && home.design.build.canopy != Canopy::Point)
            {
                self.piece(Shape::Hip, top, size, p.tile, SHINGLE, STREET);
            } else {
                self.front_gable(top, size, p.tile, SHINGLE, STREET);
            }
        } else {
            self.block(
                top,
                vec3(width + 0.32, 0.14, depth + 0.46),
                p.tile,
                METAL,
                STREET,
            );
        }
        for sign in [-1., 1.] {
            let q = deck
                + vec3(
                    sign * (0.5 * width - inset),
                    rail - 0.01,
                    -depth * 0.5 + inset,
                );
            if posts {
                self.block(
                    q,
                    vec3(post_width, 2.98 - rail, post_width),
                    post,
                    if timber { TIMBER } else { PLASTER },
                    STREET,
                );
                self.carries(lintel);
            }
            if piers {
                self.block(q, vec3(0.39, 0.82, 0.39), p.wall * 0.72, PLASTER, CLOSE);
                self.block(
                    q + Vec3::Y * 0.79,
                    vec3(pier_cap, 0.11, pier_cap),
                    trim,
                    PLASTER,
                    CLOSE,
                );
            }
            if wealth > 1 {
                // Raised trim is let into the jamb. Never leave a strip
                // of old glazing suspended in front of the doorway.
                self.block(
                    entry + vec3(sign * 0.684, rail + 0.026, -0.032),
                    vec3(0.127, 2.828 - rail, 0.108),
                    trim,
                    PLASTER,
                    CLOSE,
                );
            }
            // Stop both the rail and the newel short of the stair opening.
            let span = (q.x - stair.x) * sign - 1.23;
            if verandah && span > 0.47 {
                let at = q - Vec3::X * sign * (0.5 * span + 0.10);
                if modern {
                    self.block(at, vec3(span, 0.71, 0.141), DARK_GLASS, GLASS, CLOSE);
                    self.block(
                        at + Vec3::Y * 0.69,
                        vec3(span + 0.06, 0.10, 0.21),
                        trim,
                        PLASTER,
                        CLOSE,
                    );
                } else {
                    let tint = if garden { post.lerp(trim, 0.35) } else { trim };
                    self.piece(
                        Shape::Balustrade,
                        at,
                        vec3(span, 0.79, 0.21),
                        tint,
                        PLASTER,
                        CLOSE,
                    );
                    if sign > 0. {
                        self.parts.last_mut().unwrap().data.origin[3] += std::f32::consts::PI;
                    }
                    let length = span * 0.932;
                    let panels = (length / 1.68).ceil() as usize;
                    let run = length / panels as f32;
                    for panel in 0..panels {
                        let offset =
                            (panel as f32 + 0.5) * run - 0.5 * length + sign * 0.034 * span;
                        self.piece(
                            Shape::Spindles,
                            at + vec3(offset, 0.173, 0.),
                            vec3(run, 0.52, 0.059),
                            tint,
                            PLASTER,
                            JOINERY,
                        );
                    }
                }
            }
        }
        // Light the opening from the underside of the leading beam.
        let lamp = match self.family {
            Family::Heritage => vec3(0.21, 0.33, 0.21),
            Family::Garden => vec3(0.26, 0.25, 0.26),
            Family::Contemporary => vec3(1.07, 0.09, 0.14),
        };
        self.block(
            stair + vec3(0., cap.y - lamp.y + 0.01, 0.19),
            lamp,
            color(0xeee3ba),
            PORCH_LIGHT,
            CLOSE,
        );
        self.parts.last_mut().unwrap().mount = Mount::Wall;
        #[cfg(feature = "households")]
        for p in &mut self.parts[fittings..] {
            p.porch = true;
        }
        let steps = if verandah { 2 } else { 1 };
        for j in 0..steps {
            let height = rail - (j + 1) as f32 * (rail - 0.055) / (steps + 1) as f32;
            self.block(
                stair - Vec3::Z * (0.17 + 0.32 * j as f32),
                vec3(TREAD_WIDTH, height, 0.35),
                STONE,
                PAVEMENT,
                STREET,
            );
            self.parts.last_mut().unwrap().mount = Mount::Tread;
        }
        // Corner boards, or contrasting shutters on the opposite end bay.
        let shutter = !home.return_bay
            && !matches!(form, Ranch | Pavilion)
            && !verandah
            && p.width - bay > width;
        if shutter {
            let center = front - Vec3::X * side * (p.width - bay) * 0.5;
            let half = if home.brick && self.r(301) < 0.48 {
                0.221
            } else {
                0.24 + 0.09 * self.r(301)
            };
            for sign in [-1., 1.] {
                self.block(
                    center + vec3(sign * (bay * half + 0.19), 0.79, -0.046),
                    vec3(0.265, 2.21, 0.11),
                    p.accent * 0.76,
                    TIMBER,
                    CLOSE,
                );
            }
        } else if !home.return_bay {
            for sign in [-1., 1.] {
                self.block(
                    front + vec3(sign * (p.width * 0.5 - 0.06), 0.29, -0.052),
                    vec3(0.18, home.wall_top() - 0.44, 0.13),
                    trim,
                    PLASTER,
                    CLOSE,
                );
            }
        }
        Porch {
            landing: stair - Vec3::Z * (steps as f32 * 0.32),
            inside: x - width * 0.5,
            eave_z: stair.z - if garden { 0.60 } else { 0.25 },
        }
    }

    fn driveway(&mut self, home: House, porch: Porch) -> (f32, Walk) {
        let House {
            drive,
            lane_width,
            front,
            side,
            wealth,
            form,
            p,
            wood,
            trim,
            ..
        } = home;
        let edge = self.parcel.size * 0.5;
        let garage = self.r(23)
            > match wealth {
                1 => 0.53,
                2 => 0.16,
                _ => 0.03,
            };
        let carport = form == HouseForm::Ranch
            || (wealth == 1 && self.r(20) < 0.45)
            || (self.family == Family::Contemporary && self.r(20) < 0.44);
        // Beside a small house there is only room for the drive itself. Its
        // garage stands at the end, in a corner of the back garden.
        let behind = front.z + p.depth + 0.95;
        let garage = garage && (!home.slim || behind + 7.4 < edge.y);
        let garage_front = if home.slim && garage {
            (behind + self.r(37) * 2.).min(edge.y - 7.4)
        } else if home.slim {
            front.z + p.depth * (0.35 + 0.6 * self.r(37))
        } else if garage {
            (front.z - 0.84 + self.r(37) * 8.32).clamp(-edge.y + 6.3, edge.y - 8.54)
        } else {
            -edge.y + 6.23 + self.r(37) * 1.9
        };
        let lane = garage_front + edge.y;
        self.apron(drive, lane_width, 0.055);
        self.parts.last_mut().unwrap().mount = Mount::Drive;
        self.block(
            vec3(drive, 0., garage_front - lane * 0.5),
            vec3(lane_width, 0.055, lane),
            STEEL,
            PAVEMENT,
            BLOCK,
        );

        // The driveway is one route from stall to kerb. Keep the
        // draped strip with its apron when a home is cut open.
        self.parts.last_mut().unwrap().mount = Mount::Drive;
        let landing = porch.landing;
        let width = 0.95 + 0.23 * wealth as f32;
        let shared_walk = wealth < 3 && self.r(39) < if wealth == 1 { 0.72 } else { 0.29 };
        let kerb = if shared_walk {
            // Turn into the drive beside the stall. The two pieces meet on
            // their edges, so there is no coincident paving in the corner.
            let inside = home.drive_edge();
            let to = landing.x + side * width * 0.5;
            let z = (landing.z - 0.41).min(garage_front - 0.26) - width * 0.5;
            self.block(
                vec3((inside + to) * 0.5, 0., z),
                vec3((inside - to).abs(), 0.055, width),
                STONE,
                PAVEMENT,
                BLOCK,
            );
            self.parts.last_mut().unwrap().mount = Mount::Walk;
            z - width * 0.5
        } else {
            self.apron(landing.x, width, 0.055);
            self.parts.last_mut().unwrap().mount = Mount::Walk;
            -edge.y
        };
        self.block(
            vec3(landing.x, 0., (kerb + landing.z) * 0.5 + 0.08),
            vec3(width, 0.055, landing.z - kerb + 0.16),
            STONE,
            PAVEMENT,
            BLOCK,
        );
        self.parts.last_mut().unwrap().mount = Mount::Walk;
        let walk = Walk {
            porch,
            width,
            turn: shared_walk.then_some(kerb),
        };
        if self.r(52) > 0.21 || wealth == 3 {
            let mailbox = if shared_walk {
                home.drive_edge() - side * 0.44
            } else {
                walk.gate_post(side)
            };
            let q = vec3(mailbox, 0., -edge.y + GATE_SETBACK);
            if wealth == 3 {
                self.block(
                    q,
                    vec3(GATE_PIER_WIDTH, 0.96, GATE_PIER_WIDTH),
                    STONE,
                    PLASTER,
                    CLOSE,
                );
            } else {
                self.block(q, vec3(0.14, 0.96, 0.14), wood, TIMBER, CLOSE);
            }
            self.block(
                q + Vec3::Y * 0.94,
                vec3(0.38, 0.27, 0.57),
                p.accent,
                METAL,
                CLOSE,
            );
            if wealth < 3 {
                self.block(
                    q + vec3(0., 1.10, -0.293),
                    vec3(0.28, 0.051, 0.032),
                    CHARCOAL,
                    PLASTER,
                    CLOSE,
                );
            }
        }
        if garage {
            let span = lane_width + 0.91;
            let x = if home.slim {
                side * (edge.x - 0.3 - span * 0.5)
            } else {
                drive
            };
            let base = vec3(x, 0., garage_front + 3.28);
            let height = 2.72 + 0.14 * (wealth - 1) as f32;
            let roof = base + Vec3::Y * height;
            if carport {
                self.block(base, vec3(span, 0.055, 6.56), STEEL, PAVEMENT, BLOCK);
                let cover = self.parts.len();
                self.block(roof, vec3(span + 0.46, 0.28, 7.), p.tile, SEAM, BLOCK);
                self.parts[cover].mount = Mount::Level;
                self.block(
                    base + Vec3::Z * 3.,
                    vec3(span, height, 0.39),
                    wood,
                    TIMBER,
                    BLOCK,
                );
                self.carries(cover);
                for dx in [-1., 1.] {
                    self.block(
                        base + vec3(dx * (span * 0.5 - 0.24), 0., -2.97),
                        vec3(0.21, height, 0.21),
                        trim,
                        PLASTER,
                        BLOCK,
                    );
                    self.carries(cover);
                }
            } else {
                self.block(
                    base,
                    vec3(span, height, 6.56),
                    p.wall * 0.91,
                    if wealth == 1 { TIMBER } else { SIDING },
                    DISTRICT,
                );
                self.block(
                    base + vec3(0., 0.052, -3.33),
                    vec3(span - 0.74, height - 0.46, 0.14),
                    trim.lerp(STONE, 0.41),
                    ROLLER,
                    STREET,
                );
                self.block(
                    base + vec3(0., height - 0.18, -3.38),
                    vec3(span + 0.22, 0.17, 0.35),
                    trim,
                    PLASTER,
                    CLOSE,
                );
                let size = vec3(span + 0.46, 1.07 + 0.27 * self.r(30), 7.);
                match self.family {
                    Family::Contemporary => {
                        self.block(roof, vec3(size.x, 0.25, size.z), p.tile, METAL, BLOCK)
                    }
                    Family::Garden => self.piece(
                        Shape::Hip,
                        roof,
                        size * vec3(1., 0.69, 1.),
                        p.tile,
                        SEAM,
                        DISTRICT,
                    ),
                    Family::Heritage
                        if matches!(
                            form,
                            HouseForm::Cape | HouseForm::Gambrel | HouseForm::Bungalow
                        ) =>
                    {
                        self.piece(Shape::Hip, roof, size, p.tile, SHINGLE, DISTRICT)
                    }
                    _ => self.front_gable(roof, size, p.tile, SHINGLE, DISTRICT),
                }
            }
        }
        if self.r(28) > 0.31 {
            self.car(
                vec3(drive, 0.055, -edge.y + 3.05 + (lane - 6.1) * self.r(29)),
                163,
            );
        }
        (garage_front + if garage { 6.56 } else { 0. }, walk)
    }

    fn garden(&mut self, home: House, garage_end: f32, walk: Walk, clearance: f32) {
        let House {
            p,
            front,
            side,
            wealth,
            projection,
            wood,
            ..
        } = home;
        let edge = self.parcel.size * 0.5;
        let foliage = color(0x405d30).lerp(color(0x849444), self.r(47) * 0.64);
        // Front gardens stay open, so that the lawns of a street join up.
        // Each neighbour fences the back garden on one side only.
        let beside_drive = home.slim && side < 0.;
        let hedge = self.boundaries(front.z + 0.55 * p.depth, wood, foliage, beside_drive);
        let limit = front.z
            - if self.family == Family::Contemporary {
                projection.max(0.52) + 0.4
            } else {
                projection
            };
        let bed_depth = if wealth == 3 { 1.32 } else { 1.08 };
        let bed_z = limit - bed_depth * 0.5 - 0.19;
        let porch = &walk.porch;
        let limit_x = (p.width * 0.5 + porch.inside - 0.37).max(0.);
        let span = (p.width * 0.32).min(4.7).min(limit_x);
        let bed = vec3(
            front.x - side * (p.width * 0.5 - 0.21 - span * 0.5),
            0.,
            bed_z,
        );
        let clipped =
            wealth == 3 || self.family == Family::Garden || (wealth == 2 && self.r(82) > 0.58);
        if span > 1.3 && self.family == Family::Garden && self.r(871) < 0.38 {
            self.piece(
                Shape::Scrub,
                bed,
                vec3(span, 1.07 + self.r(872) * 0.35, bed_depth),
                foliage,
                1.8,
                STREET,
            );
        } else if span > 1.3 && clipped {
            self.garden_edge(
                bed,
                vec3(span, 0.54 + 0.25 * self.r(872), bed_depth),
                foliage,
                HEDGE,
            );
        } else if span > 1.3 {
            self.block(
                bed,
                vec3(span, 0.055, bed_depth),
                color(0x6e513c),
                LAWN,
                STREET,
            );
            let count = if span < 3.1 || self.r(871) < 0.34 {
                2
            } else {
                3
            };
            let spacing = span / count as f32;
            for i in 0..count {
                let q = bed
                    + vec3(
                        (i as f32 + 0.5) * spacing - span * 0.5,
                        0.05,
                        0.12 * (self.r(83 + i) - 0.5),
                    );
                self.piece(
                    Shape::Scrub,
                    q,
                    vec3(spacing, 0.66 + 0.51 * self.r(80 + i), bed_depth * 0.91),
                    color(0x496726).lerp(color(0x969946), self.r(55 + i)),
                    1.8,
                    CLOSE,
                );
            }
        }
        let formal = wealth == 3 && !home.slim && edge.x > 11. && self.r(45) > 0.15;
        if formal {
            // Terminate the hedge against the pier opposite the mailbox.
            let pier = vec3(walk.gate_post(-side), 0., -edge.y + GATE_SETBACK);
            let width = edge.x + side * pier.x - 0.67 - GATE_PIER_WIDTH * 0.5 + 0.02;
            self.block(
                vec3(-side * (edge.x - 0.67 - width * 0.5), 0., pier.z),
                vec3(width, 0.72, 0.61),
                foliage,
                HEDGE,
                STREET,
            );
            self.block(
                pier,
                vec3(GATE_PIER_WIDTH, 1.08, GATE_PIER_WIDTH),
                STONE,
                PLASTER,
                CLOSE,
            );
        }
        self.walk_border(home, &walk, formal, foliage);
        // Centre the crown between the street hedge and foundation planting.
        // A wide verandah can reach over the bed. Move its tree forward
        // just far enough to keep the eaves and rafters clear.
        let street = -edge.y + if formal { 1.14 } else { 0. };
        let mut clear = bed_z - bed_depth * 0.5 - street;
        let door = home.entry(self.r(301)).0.x;
        let x = (edge.x - 2.36 - self.r(54) * 2.16)
            .max(-side * front.x + 2.61)
            .max((-side * door + 3.46).min(edge.x - 1.88));
        let side_room = (edge.x - x - if hedge { 0.72 } else { 0.52 })
            .min(x + side * porch.landing.x - TREAD_WIDTH * 0.5 - 0.18);
        if (clear * 0.45).min(side_room) > x + side * front.x + porch.inside - 0.21 {
            clear = clear.min(porch.eave_z - street);
        }
        let radius = (clear * 0.45).min(side_room).min(x + side * door - 0.64);
        let h = (5.1 + self.r(32) * 3.4).min(radius / 0.37);
        if h > 2.4 {
            self.tree(-side * x, street + 0.5 * clear, h, 33);
        }
        let back = front.z + p.depth;
        let terrace = self.r(40) < 0.18 + 0.24 * wealth as f32;
        let depth = if wealth == 3 { 2.52 } else { 1.95 };
        let door = home.rear_door(self.r(301));
        let span = (p.width * 0.52).max(2.62 + 2. * (door.x - front.x).abs());
        if terrace {
            self.block(
                vec3(front.x, 0., back + depth * 0.5),
                vec3(span, DECK_HEIGHT, depth),
                if wealth == 3 { wood } else { STONE },
                if wealth == 3 { TIMBER } else { PAVEMENT },
                STREET,
            );
            self.parts.last_mut().unwrap().mount = Mount::Terrace;
        }
        let behind = back + clearance.max(if terrace { depth + 0.13 } else { 0.5 });
        let yard = self.backyard(home, behind, edge.y - 1.08);
        if terrace && self.r(1077) < 0.64 {
            self.patio_shade(home, back, span);
        }
        // Fit a short paved walk between the rear doors and the shallow
        // end of the pool, or the door of the shed. Narrow terraces may
        // be only a step from the coping.
        if let Some(end) = yard.path {
            let begin = door + Vec3::Z * if terrace { depth } else { 0.11 };
            let run = end - begin;
            if run.z > 0.25 {
                let offset = (-run.x).atan2(run.z);
                self.block(
                    0.5 * (begin + end),
                    vec3(0.93, 0.047, run.length() + 0.078),
                    STONE,
                    FLAGSTONES,
                    CLOSE,
                );
                self.parts.last_mut().unwrap().data.origin[3] += offset;
            }
        }
        if self.r(31) > 0.33 {
            let (x, start) = if edge.y - behind > 4.1 {
                (
                    front.x
                        - side
                            * (p.width * 0.17).max(yard.reserved + 1.29).max(
                                ((front.x - door.x) * side + 3.19)
                                    .min(edge.x + side * front.x - 1.83),
                            ),
                    behind,
                )
            } else {
                (home.drive, garage_end + 0.36)
            };
            let room = edge.y - start - 0.61;
            if room > 3.6 {
                let h = (6.5 + self.r(35) * 4.4)
                    .min(room * 1.15)
                    .min((edge.x - x.abs() - 0.52) / 0.37)
                    .min(((x - door.x).abs() - 0.86) / 0.37);
                if h > 2.4 {
                    self.tree(x, start + room * 0.5, h, 36);
                }
            }
        }
    }

    /// A projecting canopy over the sliding doors. Its high edge meets
    /// the house below the second floor and its posts land on the deck.
    fn patio_shade(&mut self, home: House, back: f32, span: f32) {
        let depth = if home.wealth == 3 { 2.26 } else { 1.68 };
        let at = vec3(home.front.x, 2.72, back + depth * 0.5 - 0.04);
        let cover = self.parts.len();
        if self.family == Family::Contemporary && self.r(1078) < 0.55 {
            self.block(at, vec3(span + 0.25, 0.25, depth), home.trim, METAL, STREET);
        } else {
            self.piece(
                Shape::ShedRoof,
                at,
                vec3(span + 0.24, 0.43, depth),
                home.p.accent,
                CANVAS,
                STREET,
            );
            // The wedge already has a pitch. A flat canvas mesh uses
            // this same channel for its additional vertex shear.
            self.parts[cover].data.color[3] = 0.;
        }
        for side in [-1., 1.] {
            self.block(
                vec3(
                    home.front.x + side * (span * 0.5 - 0.19),
                    0.15,
                    back + depth - 0.24,
                ),
                vec3(0.146, 2.59, 0.146),
                home.wood,
                TIMBER,
                CLOSE,
            );
            self.carries(cover);
        }
    }

    fn garden_edge(&mut self, at: Vec3, size: Vec3, tint: Vec3, material: f32) {
        if material == HEDGE {
            // Sweep the section along X, turning it across side fences.
            let turn = size.z > size.x;
            let span = if turn {
                vec3(size.z, size.y, size.x)
            } else {
                size
            };
            self.piece(Shape::Hedge, at, span, tint, material, STREET);
            if turn {
                self.parts.last_mut().unwrap().data.origin[3] += std::f32::consts::FRAC_PI_2;
            }
        } else {
            self.piece(Shape::Box, at, size, tint, material, STREET);
        }
    }

    /// Fences between back gardens, alike along the whole street. Returns
    /// whether they are hedges, which need more room beside them.
    fn boundaries(&mut self, from: f32, wood: Vec3, foliage: Vec3, narrow: bool) -> bool {
        let style = random(self.parcel.street() ^ 44);
        let hedge = style > 0.62;
        if style < 0.24 {
            return false;
        }
        let edge = self.parcel.size * 0.5;
        let (tint, material, thickness, height) = if hedge {
            (foliage, HEDGE, if narrow { 0.22 } else { 0.55 }, 1.25)
        } else {
            (wood.lerp(STONE, 0.38), TIMBER, 0.12, 1.42)
        };
        if self.r(1175) < 0.78 {
            // Leave the far side to the neighbour. Enough clearance for a
            // hedge even where the back of the lot touches another fence.
            let deep = f32::min(thickness, 0.36);
            self.garden_edge(
                vec3(thickness * 0.5, 0., edge.y - deep * 0.5 - 0.025),
                vec3(2. * edge.x - thickness - 0.07, height * 0.94, deep),
                tint,
                material,
            );
        }
        let line = -edge.x + thickness * 0.5;
        let length = edge.y - from;
        self.garden_edge(
            vec3(line, 0., from + 0.5 * length),
            vec3(thickness, height, length),
            tint,
            material,
        );
        hedge
    }

    /// The width reserved beside the garage also determines how much
    /// space is left for the rear garden tree. All dimensions are in metres.
    fn backyard(&mut self, home: House, start: f32, end: f32) -> Backyard {
        let room = end - start;
        let choice = self.r(853);
        if room < 2.6 || choice > 0.71 {
            return Backyard::default();
        }
        let w = home.p.width;
        let inner = (home.drive_edge() - home.front.x) * home.side - 0.89;
        let edge = (w * 0.5 - 0.23).min(inner);
        let available = edge + w * 0.5 - 0.52;
        let at = |width: f32, depth: f32| {
            vec3(
                home.front.x + home.side * (edge - width * 0.5),
                0.,
                end - depth * 0.5,
            )
        };
        let pool = match home.wealth {
            3 => choice < 0.51,
            2 => choice < 0.115,
            _ => false,
        };
        if pool && room > 3.86 && available > 5.61 {
            let width = available.min(7.78 + 2.05 * self.r(615));
            let depth = (room - 0.18).min(4.68 + 1.16 * self.r(617));
            let centre = at(width, depth);
            self.pool(centre, width, depth, home.side);
            let toward = (width * 0.5 - 1.25).min((room - depth).max(0.) + 0.22 * width);
            Backyard {
                reserved: width - edge,
                path: Some(centre + vec3(home.side * toward, 0., -depth * 0.5)),
            }
        } else if room > 3.58 && available > 3.18 && choice < 0.378 {
            let q = at(2.83, 2.39);
            self.block(q, vec3(2.83, 2.14, 2.39), home.wood, TIMBER, BLOCK);
            self.front_gable(
                q + Vec3::Y * 2.14,
                vec3(3.15, 0.63, 2.73),
                home.p.tile,
                SEAM,
                BLOCK,
            );
            self.block(
                q + vec3(0., 0., -1.21),
                vec3(1.37, 1.98, 0.09),
                home.p.accent,
                TIMBER,
                STREET,
            );
            Backyard {
                reserved: 3.02 - edge,
                path: Some(q - Vec3::Z * 1.22),
            }
        } else if available > 2.48 {
            let length = room.min(3.63);
            for (i, dx) in [-0.73, 0.73].into_iter().enumerate() {
                let q = at(2.48, length) + Vec3::X * dx;
                self.block(q, vec3(1.02, 0.25, length), home.wood, PLANTER, STREET);
                let leaf = match (i, self.r(629) < 0.46) {
                    (0, true) => color(0x4b8154),
                    (1, true) => color(0x728433),
                    (0, false) => color(0x798f48),
                    _ => color(0x455d29),
                };
                self.piece(
                    Shape::Vegetables,
                    q + Vec3::Y * 0.244,
                    vec3(0.87, 0.26, length - 0.21),
                    leaf,
                    VEGETABLES,
                    CLOSE,
                );
            }
            Backyard {
                reserved: 2.48 - edge,
                path: None,
            }
        } else {
            Backyard::default()
        }
    }

    /// One level, inset basin. A wider deck at the shallow end takes a
    /// sunshade and café set. The lip faces the nearest garage on either
    /// side of the street, with no pergola or large tree in the water.
    fn pool(&mut self, at: Vec3, width: f32, depth: f32, side: f32) {
        let stone = color(0xe6d8b7).lerp(color(0xc3bdb4), self.r(619));
        self.block(
            at - Vec3::Y * 0.22,
            vec3(width, 0.35, depth),
            stone,
            SWIMMING_POOL,
            STREET,
        );
        if side < 0. {
            self.parts.last_mut().unwrap().data.origin[3] += std::f32::consts::PI;
        }
        if width >= 7.11 && self.r(618) < 0.83 {
            let canvas = match (self.r(620) * 5.) as i32 {
                0 => color(0xda563a),
                1 => color(0x227879),
                2 => color(0xd28d36),
                3 => color(0x346693),
                _ => color(0xb93830),
            };
            let at = at
                + vec3(
                    side * (width * 0.5 - 1.16),
                    0.127,
                    (self.r(622) - 0.5) * (depth - 2.5),
                );
            self.piece(
                Shape::Parasol,
                at,
                vec3(2.07, 2.48, 2.07),
                canvas,
                PARASOL,
                CLOSE,
            );
            self.parts.last_mut().unwrap().data.origin[3] += self.r(621) * 1.27;
        }
    }
}
