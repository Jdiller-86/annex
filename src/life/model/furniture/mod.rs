//! Small joinery recipes. Every dimension is in metres; the use direction
//! is local +Z. Swatches colour the upholstered or painted component, leaving
//! glass, frames, fittings, appliance controls and foliage independent.
use super::*;
mod accents;
mod garden;
mod kitchen;
mod lounge;
mod study;

#[derive(Clone, Copy)]
struct Kit {
    f: Form,
    s: Style,
    w: f32,
    d: f32,
    body: Paint,
    timber: Paint,
    trim: Paint,
    cloth: Paint,
    pale: Paint,
    classic: bool,
    loft: bool,
    on: bool,
}
impl Kit {
    fn for_spec(spec: Spec, tint: u8, on: bool) -> Self {
        let s = spec.style;
        let classic = matches!(s, Style::Classic | Style::Deluxe);
        let loft = matches!(s, Style::Loft | Style::Studio);
        let timber = match s {
            Style::Oak => OAK,
            Style::Classic => WALNUT,
            Style::Loft => Paint(0x633d2f, 1),
            Style::Reed => Paint(0xd3ab71, 1),
            Style::Deluxe => Paint(0x593321, 1),
            _ => Paint(0xbd8f5a, 1),
        };
        let trim = if classic {
            BRASS
        } else if loft {
            INK
        } else {
            timber
        };
        let a = finish(tint);
        let cloth = a.kind(if s == Style::Loft { 6 } else { 2 });
        Self {
            f: spec.form,
            s,
            w: (spec.size[0] as f32 * 0.5 - 0.09).max(0.38),
            d: (spec.size[1] as f32 * 0.5 - 0.09).max(0.38),
            body: a,
            timber,
            trim,
            cloth,
            pale: Paint(0xede6d6, 2),
            classic,
            loft,
            on,
        }
    }
}

impl Model {
    fn legs(&mut self, x: f32, z: f32, h: f32, r: f32, splay: f32, c: Paint) {
        for a in [-1., 1.] {
            for b in [-1., 1.] {
                let x = x * a;
                let z = z * b;
                self.beam([x + a * splay, 0., z + b * splay], [x, h, z], r, c);
                if h > 0.32 {
                    self.block(
                        [x + a * splay, 0.017, z + b * splay],
                        [r * 1.02, 0.034, r * 1.02],
                        c.shade(0.57),
                    );
                }
            }
        }
    }
    fn buttons(&mut self, a: [f32; 3], n: usize, width: f32, ink: Paint) {
        let [x, y, z] = a;
        for j in 0..n {
            let at = x + ((j as f32 + 0.5) / n as f32 - 0.5) * width;
            self.tube([at, y, z], [0.034, 0.018, 0.034], ink)
                .pitch(QUARTER);
        }
    }

    pub(super) fn make(&mut self, product: Product, swatch: u8, on: bool, growth: u8) {
        let k = Kit::for_spec(product.spec(), swatch, on);
        use Form::*;
        match k.f {
            Sofa | Armchair | Bench | Ottoman | Stool | Chair | Deckchair => self.seat(k),
            Bed | Bunk | Daybed => self.bed(k, product),
            Table | RoundTable | Console | Desk | CoffeeTable | SideTable | Drawing => {
                self.table(k)
            }
            Dresser | Wardrobe | Vanity | Bookshelf | Shelf | Cabinet | Chest | CoatStand
            | Basket | Screen => self.storage(k),
            Fridge | Cooker | Counter | Island | Sink | Washer | Dishwasher | Bar | Grill => {
                self.kitchen(k)
            }
            Toilet | Shower | Tub | Basin | Mirror | Rail => self.bath(k, product),
            Kettle | Microwave | Toaster | Coffee | Radio | Phone | Laptop | Speaker
            | Turntable | Record | ConsoleGame | Fan => self.appliance(k),
            Computer | Television | Projector | Fireplace | Camera | Telescope => {
                self.equipment(k, product)
            }
            Easel | Piano | Guitar | Drum | Violin | Machine | Workbench => self.maker(k),
            Blocks | Dollhouse | Teddy | Train | Horse | Slide | Swing => self.kids(k),
            Bike | Treadmill | Weights | Punchbag | Hoop => self.sport(k),
            Chess | Arcade | Foosball | Pool | Darts | Pinball | Cards => self.games(k),
            Planter | Flower | Tree | Pot | Greenhouse | Watering | Fountain | Birdhouse
            | Parasol => self.garden(k, product, growth),
            FloorLamp | Lamp | Sconce | Pendant | Lantern | Neon | Candle => {
                self.lighting(k, product)
            }
            Rug | Carpet | Playmat | Doormat | Yoga | Art | Print | Frame | Board | Blinds
            | Clock | Vase | Bowl | Books | Globe | Sculpture | Aquarium => self.decor(k, product),
        }
    }
}
