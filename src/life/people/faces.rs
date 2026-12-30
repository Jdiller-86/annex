//! Face studies shared by the household editor and the town generator.
//! A choice changes only the sculpted parts of a face. Age, body frame,
//! skin, freckles, makeup, hairstyle and every outfit stay with the sitter.
use super::{Dice, Features, Look};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FaceStyle {
    // Length, width, jaw, chin, cheeks and ears.
    contour: [u8; 6],
    // Size, spacing, tilt, lid opening, depth, ridge, thickness and arch.
    eyes: [u8; 8],
    // Nose size, bridge, wings and tip. Lip fullness, width and lower lip share.
    profile: [u8; 7],
}

const fn face(contour: [u8; 6], eyes: [u8; 8], profile: [u8; 7]) -> FaceStyle {
    FaceStyle {
        contour,
        eyes,
        profile,
    }
}

#[rustfmt::skip]
pub const PORTRAITS: [(&str, FaceStyle);12] = [
    ("Oval",     face([63,44,46,48,42,52], [46,55,44,70,59,42,55,63], [46,69,29,39,36,59,45])),
    ("Round",    face([15,77,55,24,83,41], [68,69,36,73,23,37,34,51], [31,21,73,62,68,30,69])),
    ("Square",   face([46,72,89,70,32,67], [43,55,28,32,71,69,87,31], [67,61,70,32,31,74,59])),
    ("Heart",    face([41,66,13,58,67,41], [71,66,82,51,33,21,57,76], [22,34,40,68,76,59,36])),
    ("Long",     face([88,25,45,74,46,36], [53,39,36,37,55,62,27,39], [77,79,23,23,41,38,71])),
    ("Diamond",  face([75,52,19,51,92,67], [48,48,78,42,56,51,64,63], [54,37,61,43,86,71,43])),
    ("Broad",    face([32,91,76,34,68,32], [48,69,67,34,24,47,57,35], [44,13,89,57,79,75,52])),
    ("Tapered",  face([40,38,22,35,29,43], [83,52,51,76,43,33,21,72], [35,54,27,75,40,25,64])),
    ("Oblong",   face([82,67,81,45,58,66], [32,67,42,53,73,82,82,47], [66,42,76,31,63,59,31])),
    ("High arch",face([61,37,38,55,57,51], [63,32,72,63,39,71,61,93], [52,68,38,46,62,76,26])),
    ("Angular",  face([58,45,69,82,17,62], [37,42,48,33,86,79,73,54], [85,82,50,31,23,53,45])),
    ("Soft",     face([29,48,32,32,69,45], [58,61,29,66,41,29,44,68], [35,24,57,69,60,48,53])),
];

impl FaceStyle {
    pub fn read(a: &Look, f: &Features) -> Self {
        face(
            [f.length, f.width, a.jaw, f.chin, a.cheeks, f.ears],
            [
                a.eye_size, a.eye_gap, f.tilt, f.opening, f.depth, f.brow, a.eyebrows, f.arch,
            ],
            [
                a.nose,
                f.bridge,
                f.wings,
                f.tip,
                a.lips,
                f.mouth,
                f.lip_balance,
            ],
        )
    }
    pub fn apply(self, a: &mut Look, f: &mut Features) {
        [f.length, f.width, a.jaw, f.chin, a.cheeks, f.ears] = self.contour;
        [
            a.eye_size, a.eye_gap, f.tilt, f.opening, f.depth, f.brow, a.eyebrows, f.arch,
        ] = self.eyes;
        [
            a.nose,
            f.bridge,
            f.wings,
            f.tip,
            a.lips,
            f.mouth,
            f.lip_balance,
        ] = self.profile;
    }

    pub(super) fn generate(a: &mut Look, mut dice: Dice) {
        let mut f = a.features();
        // Mix the groups independently, then use each resident's own
        // variation. The studies guide proportions without creating clones.
        let select = |roll: &mut Dice| roll.pick(&PORTRAITS).1;
        let contour = select(&mut dice);
        let eyes = select(&mut dice);
        let profile = select(&mut dice);
        f.width = dice.shape();
        f.opening = dice.shape();
        f.lip_balance = dice.shape();
        fn blend<const N: usize>(items: &mut [u8; N], base: [u8; N]) {
            for (v, b) in items.iter_mut().zip(base) {
                *v = (*v as i16 + (b as i16 - 50) * 2 / 3).clamp(4, 96) as u8;
            }
        }
        let mut style = Self::read(a, &f);
        blend(&mut style.contour, contour.contour);
        blend(&mut style.eyes, eyes.eyes);
        blend(&mut style.profile, profile.profile);
        style.apply(a, &mut f);
        a.face = Some(f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn choosing_a_face_is_reversible_and_preserves_the_rest_of_the_person() {
        for age in [3, 7, 14, 21, 43, 80] {
            let original = Look::new(&mut Dice(3237), age);
            let mut a = original.clone();
            let mut f = a.features();
            let first = FaceStyle::read(&a, &f);
            for (_, style) in PORTRAITS {
                style.apply(&mut a, &mut f);
                a.face = Some(f);
                assert!(a.valid());
                assert_eq!(FaceStyle::read(&a, &f), style);
            }
            first.apply(&mut a, &mut f);
            a.face = Some(f);
            assert!(a == original);
        }
    }
    #[test]
    fn old_studio_choices_use_the_middle_of_the_new_scales() {
        let mut v = serde_json::to_value(Features::default()).unwrap();
        for name in ["width", "opening", "lip_balance"] {
            v.as_object_mut().unwrap().remove(name);
        }
        assert_eq!(
            serde_json::from_value::<Features>(v).unwrap(),
            Features::default()
        );
    }
}
