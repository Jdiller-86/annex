use super::Paint;
use super::*;
use Act::*;

/// Two links with a pole vector to keep the elbow or knee pointing out
/// of the body. Clamp reach so short arms never detach from sleeves.
fn solve(root: Vec3, target: Vec3, pole: Vec3, upper: f32, lower: f32) -> (Vec3, Vec3) {
    let v = target - root;
    let length = v
        .length()
        .clamp((upper - lower).abs() + 0.003, upper + lower - 0.0005);
    let dir = v.normalize_or(-Vec3::Y);
    let axial = (upper * upper - lower * lower + length * length) / (2. * length);
    let bend = (upper * upper - axial * axial).max(0.).sqrt();
    let out = (pole - dir * pole.dot(dir)).normalize_or(Vec3::Z);
    (root + dir * axial + out * bend, root + dir * length)
}
impl Pose {
    fn hand(self, side: f32, span: f32) -> Vec3 {
        let t = self.beat;
        let wave = t.sin();
        let x = side * span;
        if self.walk > 0. {
            return vec3(x * 1.193, -0.54, wave * side * self.walk * 0.27 + 0.085);
        }
        if self.sleeping() {
            return vec3(x * 0.786, -0.256 + side * 0.093, 0.207);
        }
        if self.talking() {
            if self.act == Some(Call) && side > 0. {
                return vec3(0.131, 0.153, 0.062);
            }
            return vec3(
                x * (1.18 + 0.349 * wave),
                -0.219 + side * 0.097 * wave,
                0.317,
            );
        }
        let reach = vec3(
            x * 0.654,
            -0.289 + 0.055 * wave,
            0.407 - 0.067 * wave * side,
        );
        match self.act {
            Some(Eat | Snack | Takeaway | Drink | Share) if side > 0. => {
                vec3(0.085, -0.123 + 0.227 * wave, 0.204 + 0.094 * wave.abs())
            }
            Some(Eat | Snack | Takeaway | Drink | Share) => vec3(-0.09, -0.27, 0.257),
            Some(Fix | Tend | Harvest | Plant | Clean | Toy | Upgrade) => {
                vec3(x, -0.492, 0.229 + 0.109 * side * wave)
            }
            Some(Practice)
                if self.item == Some(Form::Guitar) || self.item == Some(Form::Violin) =>
            {
                if side > 0. {
                    vec3(0.317, -0.086, 0.239)
                } else {
                    vec3(-0.096, -0.287 + 0.087 * wave, 0.194)
                }
            }
            Some(Act::Paint | Photo | Admire) if side > 0. => vec3(
                0.088 + 0.101 * wave,
                -0.072 + 0.162 * (1.5 * t).cos(),
                0.422,
            ),
            Some(Read | Learn | Homework | Think) => {
                vec3(0.163 * side, -0.186 + 0.018 * wave, 0.281)
            }
            Some(Workout) if self.item == Some(Form::Punchbag) => {
                vec3(x * 0.681, -0.05, 0.333 + 0.194 * wave * side)
            }
            Some(Workout | Stretch) => vec3(x * 1.52, 0.47 * wave, 0.177),
            Some(Dance) => vec3(x * 1.762, 0.317 * side * wave, 0.174 + t.cos() * 0.13),
            Some(Hug | Care | Gift | Duet) => vec3(x * 1.437, 0.031 + 0.039 * wave, 0.474),
            Some(
                Meal | Serve | Bake | Wash | Dishes | Craft | Practice | Code | Contract | Write
                | Game | Laundry | Makeup,
            ) => reach,
            _ if matches!(self.support, Support::Chair) => vec3(x * 0.762, -0.416, 0.278),
            _ => vec3(
                x * 1.221,
                -0.568 + 0.006 * wave,
                0.081 + 0.018 * (t * 0.7).cos(),
            ),
        }
    }
}

impl Model {
    fn joint(&mut self, a: Vec3, b: Vec3, width: f32, depth: f32, p: Paint) {
        let ext = (b - a).normalize_or(Vec3::Y) * width * 0.292;
        self.span(Solid::Limb, a - ext, b + ext, width, depth, p);
    }
    pub(super) fn arms(&mut self, b: Build) {
        let Build {
            pose,
            shoulder,
            skin,
            breadth,
            look,
            top,
            trim,
            weight,
            ..
        } = b;
        let radius = 0.112 * weight.sqrt();
        let long = matches!(
            look.top,
            Shirt::Knit
                | Shirt::Hoodie
                | Shirt::Blazer
                | Shirt::Coat
                | Shirt::Sweater
                | Shirt::Button
        );
        for side in [-1., 1.] {
            let start = shoulder + vec3(side * breadth * 0.438, -0.019, -0.005);
            let target = shoulder + pose.hand(side, breadth * 0.51);
            let (elbow, wrist) = solve(
                start,
                target,
                vec3(side * 0.337, -0.617, -0.723),
                0.299,
                0.256,
            );
            self.orb(
                start.to_array(),
                [radius * 1.114, radius * 1.073, radius * 1.108],
                top,
            );
            if long {
                self.joint(elbow, start, radius * 1.115, radius * 1.129, top);
                self.joint(wrist, elbow, radius, radius, top);
                self.span(
                    Solid::Drum,
                    wrist,
                    wrist.lerp(elbow, 0.127),
                    radius * 0.828,
                    radius * 0.849,
                    trim,
                );
            } else {
                self.joint(elbow, start, radius * 0.887, radius * 0.94, skin);
                self.joint(
                    elbow.lerp(start, 0.412),
                    start,
                    radius * 1.176,
                    radius * 1.206,
                    top,
                );
                self.span(
                    Solid::Drum,
                    elbow.lerp(start, 0.379),
                    elbow.lerp(start, 0.496),
                    radius * 1.068,
                    radius * 1.142,
                    trim,
                );
                self.joint(wrist, elbow, radius * 0.739, radius * 0.872, skin);
            }
            self.orb(
                elbow.to_array(),
                [radius * 0.862, radius * 0.869, radius * 0.844],
                if long { top } else { skin },
            );
            let axis = (wrist - elbow).normalize_or(-Vec3::Y);
            let hand = wrist + axis * 0.059;
            self.span(
                Solid::Limb,
                wrist + axis * 0.126,
                wrist - axis * 0.035,
                0.074,
                0.084,
                skin,
            );
            if pose.detail {
                self.orb(
                    (hand + vec3(-side * 0.028, 0.009, 0.02)).to_array(),
                    [0.033, 0.063, 0.039],
                    skin,
                )
                .tilt(-side * 0.431);
                if side < 0. && look.watch {
                    self.span(Solid::Drum, wrist, wrist - axis * 0.036, 0.092, 0.089, INK);
                    self.orb(
                        (wrist - axis * 0.016 - Vec3::X * 0.04).to_array(),
                        [0.017, 0.043, 0.048],
                        BRASS,
                    );
                }
            }
            match pose.act {
                Some(Read | Learn | Homework) if pose.walk == 0. => {
                    let p = shoulder + vec3(side * 0.086, -0.168 + 0.018 * pose.beat.sin(), 0.286);
                    self.round(p.to_array(), [0.192, 0.24, 0.038], Paint(0x385852, 1))
                        .pitch(0.441)
                        .turn(-side * 0.437);
                    self.round((p - Vec3::Z * 0.018).to_array(), [0.17, 0.21, 0.031], WHITE)
                        .pitch(0.441)
                        .turn(-side * 0.437);
                }
                Some(Meal | Serve | Bake | Craft | Fix | Act::Paint)
                    if side > 0. && pose.walk == 0. =>
                {
                    self.rod(
                        (hand - Vec3::Z * 0.052).to_array(),
                        (hand + Vec3::Z * 0.172).to_array(),
                        0.014,
                        OAK,
                    );
                    self.orb(
                        (hand + Vec3::Z * 0.157).to_array(),
                        [0.038, 0.047, 0.052],
                        if pose.act == Some(Act::Paint) {
                            trim
                        } else {
                            CHROME
                        },
                    );
                }
                Some(Drink | Snack | Eat | Takeaway | Share) if side < 0. && pose.walk == 0. => {
                    if pose.act == Some(Drink) {
                        self.tube(hand.to_array(), [0.112, 0.147, 0.113], CHINA);
                    } else {
                        self.tube(hand.to_array(), [0.231, 0.02, 0.232], CHINA);
                        self.orb(
                            (hand + Vec3::Y * 0.03).to_array(),
                            [0.143, 0.065, 0.144],
                            Paint(0xc8792c, 0),
                        );
                    }
                }
                Some(Call) if side > 0. && pose.walk == 0. => {
                    self.round(hand.to_array(), [0.018, 0.143, 0.072], BLACK);
                }
                _ => {}
            }
        }
    }
    pub(super) fn human_legs(&mut self, b: Build) {
        let Build {
            hips,
            hip,
            bottom,
            pose,
            weight,
            look,
            skin,
            shoes,
            ..
        } = b;
        let sitting = matches!(pose.support, Support::Chair);
        let dress = matches!(look.top, Shirt::Dress | Shirt::Coat);
        let skirt = dress || matches!(look.bottom, Bottom::Skirt | Bottom::Long);
        let long = skirt && look.bottom == Bottom::Long && !dress && !sitting;
        let short = look.bottom == Bottom::Shorts || skirt;
        let width = 0.168 * (weight * 0.42 + hips * 1.8);
        let cloth = if dress { b.top } else { bottom };
        let wide = hips.max(b.breadth * 0.813);
        let seat = if skirt { cloth } else { bottom };
        self.orb(hip.to_array(), [wide * 1.025, 0.21, 0.199 * weight], seat);
        if skirt {
            let h = if long {
                0.798
            } else if sitting {
                0.511
            } else if dress {
                0.492
            } else {
                0.405
            };
            let start = hip + Vec3::Y * 0.064;
            let end = hip
                + if sitting {
                    vec3(0., -0.038, 0.464)
                } else {
                    vec3(0., 0.064 - h, 0.039 + pose.walk * 0.071)
                };
            self.span(
                Solid::Taper,
                start,
                end,
                wide * 1.411,
                0.348 * weight + 0.14 * pose.walk,
                cloth,
            );
            if !sitting {
                self.tube(
                    (end + Vec3::Y * 0.017).to_array(),
                    [wide * 1.422, 0.032, 0.352 * weight + 0.14 * pose.walk],
                    cloth.shade(0.874),
                );
            }
        }
        for side in [-1., 1.] {
            let t = pose.beat + if side > 0. { PI } else { 0. };
            let leg = hip + Vec3::X * hips * 0.237 * side;
            let ankle = if sitting {
                hip + vec3(hips * 0.306 * side, -0.41, 0.469)
            } else {
                vec3(
                    (hips * 0.341 + 0.013 * t.cos()) * side,
                    0.096 + pose.walk * 0.097 * t.cos().max(0.),
                    0.273 * t.sin() * pose.walk - 0.019,
                )
            };
            let (knee, ankle) = solve(leg, ankle, vec3(0.063 * side, 0., 1.), 0.42, 0.404);
            if short {
                if !long && !sitting {
                    self.joint(
                        knee,
                        knee.lerp(leg, if skirt { 0.427 } else { 0.721 }),
                        width * 0.877,
                        width * 0.912,
                        skin,
                    );
                }
                if !skirt {
                    self.joint(
                        knee.lerp(leg, 0.231),
                        leg,
                        width * 1.127,
                        width * 1.15,
                        bottom,
                    );
                }
            } else {
                self.joint(knee, leg, width * 1.039, width * 1.12, bottom);
            }
            let lower = if short { skin } else { bottom };
            if !long {
                self.orb(
                    knee.to_array(),
                    [width * 0.756, width * 0.807, width * 0.779],
                    lower,
                );
            }
            let upper = if long { ankle.lerp(knee, 0.428) } else { knee };
            self.joint(ankle, upper, width * 0.824, width * 0.948, lower);
            let boots = matches!(look.shoes, Shoe::Boot | Shoe::Trainer);
            if boots || (!short && matches!(look.bottom, Bottom::Cuff | Bottom::Jog)) {
                self.span(
                    Solid::Drum,
                    ankle,
                    ankle.lerp(knee, if boots { 0.292 } else { 0.128 }),
                    width * 0.81,
                    width * 0.891,
                    if boots { shoes } else { bottom.shade(0.774) },
                );
            }
            let foot = ankle + vec3(0.006 * side, -0.023, 0.058);
            let angle = -side * 0.126;
            self.part(Solid::Boot, foot, [0.126, 0.149, 0.289], shoes)
                .turn(angle);
            self.round(
                (foot - Vec3::Y * 0.056).to_array(),
                [0.126, 0.033, 0.289],
                if matches!(look.shoes, Shoe::Sneaker | Shoe::Trainer) {
                    WHITE
                } else {
                    shoes.shade(0.724)
                },
            )
            .turn(angle);
            if pose.detail && !matches!(look.shoes, Shoe::Slip | Shoe::Boot) {
                for i in 0..3 {
                    let shift = i as f32 * 0.023;
                    self.round(
                        (foot + vec3(0.002 * side, 0.04 - shift * 0.338, shift)).to_array(),
                        [0.082, 0.009, 0.014],
                        b.trim,
                    )
                    .turn(angle);
                }
            }
        }
    }
}
