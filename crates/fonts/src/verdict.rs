//! How far a ranking can be believed. The limits come from the calibration pictures, separately
//! for each script; docs/font-finder.md tells how to fit them again.
use crate::ink::Ink;
use crate::matcher::Match;
use crate::text::Script;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Identity {
    /// The first family very probably drew this.
    Likely,
    /// Several families explain it about as well.
    Ambiguous,
    /// Nothing here drew it, as far as can be told; the list only shows what comes nearest.
    Unknown,
    /// Too little to go on.
    Insufficient,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Reason {
    ShortText,
    SmallText,
    LowContrast,
    CutOff,
    CloseMatches,
    SharedLetterforms,
    WeakFit,
    NoCoverage,
    NoInk,
}

/// How near a candidate comes, in words. Never a percentage: it is not one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Nearness {
    NearlyIdentical,
    VeryClose,
    Similar,
    Distant,
}
pub fn nearness(script: Script, score: f32) -> Nearness {
    let steps = match script {
        Script::Latin => [0.925, 0.87, 0.78],
        Script::Arabic => [0.89, 0.8, 0.68],
    };
    match steps.iter().position(|s| score >= *s) {
        Some(0) => Nearness::NearlyIdentical,
        Some(1) => Nearness::VeryClose,
        Some(2) => Nearness::Similar,
        _ => Nearness::Distant,
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Verdict {
    pub identity: Identity,
    pub reasons: Vec<Reason>,
}

/// Fitted to calibration and development answers: score, lead over the next family, ln of the
/// letters' height in pixels, ln of the number of letters.
const RULES: [([f32; 5], f32); 2] = [
    ([-15.13, 27.28, 85.82, -2.46, -0.97], 0.80),
    ([-6.86, 9.17, 48.82, -1.35, 0.56], 0.74),
];
const SURE: f32 = 0.85;

fn chance(script: Script, score: f32, lead: f32, height: f32, letters: usize) -> f32 {
    let (w, floor) = RULES[script as usize];
    if score < floor {
        return 0.0;
    }
    let x = w[0]
        + w[1] * score
        + w[2] * lead.clamp(0.0, 0.2)
        + w[3] * height.max(6.0).ln()
        + w[4] * (letters.max(1) as f32).ln();
    1.0 / (1.0 + (-x).exp())
}

/// `shared`: other families are drawn with the same letters in this script.
pub fn judge(
    script: Script,
    text: &str,
    best: &[Match],
    ink: Option<&Ink>,
    able: usize,
    shared: bool,
) -> Verdict {
    let letters = text.chars().filter(|c| c.is_alphanumeric()).count();
    let mut reasons = Vec::new();
    let Some(ink) = ink else {
        return Verdict {
            identity: Identity::Insufficient,
            reasons: vec![Reason::NoInk],
        };
    };
    if letters < 4 {
        reasons.push(Reason::ShortText);
    }
    if ink.rect[3] < 11.0 {
        reasons.push(Reason::SmallText);
    }
    if ink.contrast < 0.12 {
        reasons.push(Reason::LowContrast);
    }
    if ink.cut.iter().any(|c| *c) {
        reasons.push(Reason::CutOff);
    }
    let Some(first) = best.first() else {
        reasons.push(if able == 0 {
            Reason::NoCoverage
        } else {
            Reason::WeakFit
        });
        return Verdict {
            identity: Identity::Unknown,
            reasons,
        };
    };
    if letters < 2 || ink.rect[3] < 7.0 {
        return Verdict {
            identity: Identity::Insufficient,
            reasons,
        };
    }
    let lead = first.score - best.get(1).map_or(0.0, |b| b.score);
    let near = nearness(script, first.score);
    let sure = chance(script, first.score, lead, ink.rect[3], letters) >= SURE;
    let identity = if sure && !shared {
        Identity::Likely
    } else if sure || matches!(near, Nearness::NearlyIdentical | Nearness::VeryClose) {
        reasons.push(if shared {
            Reason::SharedLetterforms
        } else {
            Reason::CloseMatches
        });
        Identity::Ambiguous
    } else {
        reasons.push(Reason::WeakFit);
        Identity::Unknown
    };
    Verdict { identity, reasons }
}
