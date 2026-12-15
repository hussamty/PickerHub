//! Color vision deficiency previews: Machado et al. (2009), severity 1.0, applied in linear sRGB,
//! and achromatopsia as relative luminance alone (the sRGB/Rec. 709 weights), so a color keeps the
//! lightness that WCAG measures and loses its hue.
//! Reference: https://www.inf.ufrgs.br/~oliveira/pubs_files/CVD_Simulation/CVD_Simulation.html
use crate::color::Color;

/// Protanopia, deuteranopia, tritanopia, achromatopsia.
const MATRICES: [[f64; 9]; 4] = [
    [
        0.152286, 1.052583, -0.204868, 0.114503, 0.786281, 0.099216, -0.003882, -0.048116, 1.051998,
    ],
    [
        0.367322, 0.860646, -0.227968, 0.280085, 0.672501, 0.047413, -0.011820, 0.042940, 0.968881,
    ],
    [
        1.255528, -0.076749, -0.178779, -0.078411, 0.930809, 0.147602, 0.004733, 0.691367, 0.303900,
    ],
    [
        0.2126, 0.7152, 0.0722, 0.2126, 0.7152, 0.0722, 0.2126, 0.7152, 0.0722,
    ],
];

/// How the color looks with each of the three dichromacies and with no color vision at all, in the
/// order above.
pub fn simulate(c: Color) -> [Color; 4] {
    let lin = [c.0, c.1, c.2].map(|v| {
        let v = v as f64 / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    });
    MATRICES.map(|m| {
        let out: [u8; 3] = std::array::from_fn(|i| {
            let v =
                (m[i * 3] * lin[0] + m[i * 3 + 1] * lin[1] + m[i * 3 + 2] * lin[2]).clamp(0.0, 1.0);
            let e = if v <= 0.0031308 {
                12.92 * v
            } else {
                1.055 * v.powf(1.0 / 2.4) - 0.055
            };
            (255.0 * e).round() as u8
        });
        Color(out[0], out[1], out[2])
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grays_are_unchanged_and_red_shifts() {
        for g in [0u8, 128, 255] {
            for s in simulate(Color(g, g, g)) {
                assert!((s.0 as i32 - g as i32).abs() <= 1 && (s.2 as i32 - g as i32).abs() <= 1);
            }
        }
        let [p, d, _, _] = simulate(Color(255, 0, 0));
        assert!(p.0 < 200 && d.0 < 255);
    }
    #[test]
    fn achromatopsia_keeps_the_luminance_wcag_measures() {
        for c in [
            Color(183, 70, 47),
            Color(232, 176, 75),
            Color(79, 109, 154),
            Color(17, 17, 17),
        ] {
            let [.., gray] = simulate(c);
            assert!(gray.0 == gray.1 && gray.1 == gray.2, "{gray:?} is not gray");
            // Same luminance, so the same contrast against white, to rounding.
            let white = Color(255, 255, 255);
            assert!(
                (c.ratio(white) - gray.ratio(white)).abs() < 0.05,
                "{c:?} {gray:?}"
            );
        }
    }
}
