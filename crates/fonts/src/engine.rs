//! One line from crop to answer: read it, split it where the script changes, and rank the fonts of
//! each run on its own evidence.
use crate::ink::Ink;
use crate::matcher::{Options, Question, Ranking, Shortlist, Target};
use crate::reader::{self, Place, Transcript};
use crate::shape::Font;
use crate::text::{self, Script};
use std::sync::atomic::{AtomicBool, Ordering};

/// The faces to search and how to get at them.
pub struct Shelf<'a> {
    pub targets: &'a [Target],
    pub scripts: &'a dyn Fn(usize) -> &'a [Script],
    pub load: &'a (dyn Fn(usize) -> Option<Font> + Sync),
}

/// One run's answer.
pub struct Run {
    pub script: Script,
    pub text: String,
    /// Where it stands, as fractions of the line's ink.
    pub from: f32,
    pub to: f32,
    pub inks: Vec<Ink>,
    /// Indexes in the shelf's targets.
    pub ranking: Ranking,
}

/// The line's runs in the order they are drawn, left to right, neighbours of one script joined.
fn drawn(line: &str) -> Vec<(Script, String)> {
    let mut out: Vec<(Script, Vec<(usize, usize)>)> = Vec::new();
    for v in text::visual(line) {
        // Digits and marks between two runs belong to the one before them in the text.
        let script = text::runs(line)
            .iter()
            .find(|r| {
                v.start < r.end
                    && v.end > r.start
                    && Script::of_any(&line[v.start..v.end]).is_none_or(|s| s == r.script)
            })
            .map_or(v.script, |r| r.script);
        match out.last_mut() {
            Some(last) if last.0 == script => last.1.push((v.start, v.end)),
            _ => out.push((script, vec![(v.start, v.end)])),
        }
    }
    out.into_iter()
        .map(|(script, mut parts)| {
            parts.sort_unstable();
            let joined: Vec<&str> = parts.iter().map(|(a, b)| &line[*a..*b]).collect();
            (script, text::clean(&joined.concat()))
        })
        .filter(|(_, t)| !t.is_empty())
        .collect()
}

/// Rough widths of a text, enough to know which gap a run ends at.
fn span(script: Script, text: &str) -> f32 {
    text.chars()
        .map(|c| match c {
            ' ' => 0.28,
            c if script == Script::Arabic && ('\u{64B}'..='\u{65F}').contains(&c) => 0.0,
            c if c.is_uppercase() => 0.68,
            'i' | 'l' | 'j' | 't' | 'f' | '.' | ',' | '!' | 'ا' | 'أ' | 'إ' => 0.28,
            _ => 0.5,
        })
        .sum()
}

/// Splits the line's width between its runs, cutting only through gaps.
fn split(ink: &Ink, runs: &[(Script, String)], hints: &[Place]) -> Vec<(f32, f32)> {
    let same = hints.len() == runs.len() && hints.iter().zip(runs).all(|(h, r)| h.script == r.0);
    if same {
        return hints.iter().map(|h| (h.from, h.to)).collect();
    }
    let cells = reader::cells(&ink.mask);
    let total: f32 = runs.iter().map(|r| span(r.0, &r.1) + 0.28).sum();
    let wide = ink.mask.width as f32 / ink.mask.height as f32;
    let mut out = Vec::new();
    let (mut from, mut sum, mut next) = (0.0, 0.0, 0);
    for (i, run) in runs.iter().enumerate() {
        sum += (span(run.0, &run.1) + 0.28) / total;
        if i + 1 == runs.len() {
            out.push((from, 1.0));
            break;
        }
        // The gap that is widest for how far it lies from where the text says it should be.
        let left = runs.len() - 1 - i;
        let best = (next..cells.len().saturating_sub(left)).max_by(|a, b| {
            let value = |g: usize| {
                let (a, b) = (cells[g].1, cells[g + 1].0);
                (b - a) * wide - ((a + b) / 2.0 - sum).abs() * wide * 0.3
            };
            value(*a).total_cmp(&value(*b))
        });
        let Some(gap) = best else {
            // No gap left: the runs touch, so cut where the widths say.
            out.push((from, sum));
            from = sum;
            continue;
        };
        let cut = (cells[gap].1 + cells[gap + 1].0) / 2.0;
        out.push((from, cut));
        from = cut;
        next = gap + 1;
    }
    out
}

pub struct Asked<'a> {
    pub shelf: &'a Shelf<'a>,
    pub options: Options,
    pub stop: &'a AtomicBool,
    pub progress: &'a (dyn Fn(usize, usize) + Sync),
}

struct Pending {
    script: Script,
    text: String,
    from: f32,
    to: f32,
    inks: Vec<Ink>,
    pool: Vec<usize>,
    targets: Vec<Target>,
    first: Shortlist,
}

impl Asked<'_> {
    fn first(&self, inks: &[Ink], line: &str, hints: &[Place]) -> Vec<Pending> {
        let runs = drawn(line);
        let mut out = Vec::new();
        for (i, (script, text)) in runs.iter().enumerate() {
            let mut from_to = (0.0, 1.0);
            let own: Vec<Ink> = if runs.len() == 1 {
                inks.to_vec()
            } else {
                inks.iter()
                    .filter_map(|ink| {
                        from_to = *split(ink, &runs, hints).get(i)?;
                        ink.part(from_to.0, from_to.1)
                    })
                    .collect()
            };
            let pool: Vec<usize> = (0..self.shelf.targets.len())
                .filter(|t| (self.shelf.scripts)(*t).contains(script))
                .collect();
            let targets: Vec<Target> = pool
                .iter()
                .map(|t| self.shelf.targets[*t].clone())
                .collect();
            let load = |t: usize| (self.shelf.load)(pool[t]);
            let first = Question {
                inks: &own,
                text,
                script: *script,
                targets: &targets,
                load: &load,
                options: self.options,
                stop: self.stop,
                progress: self.progress,
            }
            .shortlist();
            out.push(Pending {
                script: *script,
                text: text.clone(),
                from: from_to.0,
                to: from_to.1,
                inks: own,
                pool,
                targets,
                first,
            });
        }
        out
    }

    fn finish(&self, pending: Vec<Pending>) -> Vec<Run> {
        pending
            .into_iter()
            .map(|p| {
                let load = |t: usize| (self.shelf.load)(p.pool[t]);
                let mut ranking = Question {
                    inks: &p.inks,
                    text: &p.text,
                    script: p.script,
                    targets: &p.targets,
                    load: &load,
                    options: self.options,
                    stop: self.stop,
                    progress: &|_, _| {},
                }
                .compare(&p.first);
                for m in ranking.best.iter_mut().chain(&mut ranking.close) {
                    m.target = p.pool[m.target];
                }
                Run {
                    script: p.script,
                    text: p.text,
                    from: p.from,
                    to: p.to,
                    inks: p.inks,
                    ranking,
                }
            })
            .collect()
    }

    /// Ranks fonts for a text the caller vouches for.
    pub fn known(&self, inks: &[Ink], line: &str, hints: &[Place]) -> Vec<Run> {
        self.finish(self.first(inks, &text::clean(line), hints))
    }

    /// Chooses between readings by drawing each: the text that fits the pixels better wins, and
    /// the recognizer's confidence only settles near ties. Returns the reading used.
    pub fn read(&self, inks: &[Ink], readings: &[Transcript]) -> Option<(usize, Vec<Run>)> {
        let mut best: Option<(f32, usize, Vec<Pending>)> = None;
        for (i, reading) in readings.iter().enumerate() {
            if self.stop.load(Ordering::Relaxed) {
                break;
            }
            let found = self.first(inks, &reading.text, &reading.places);
            let wide: f32 = found.iter().map(|p| p.to - p.from).sum();
            let fit = found
                .iter()
                .map(|p| p.first.score() * (p.to - p.from))
                .sum::<f32>()
                / wide.max(1e-3);
            let value = fit + reading.confidence * 0.0006;
            if best.as_ref().is_none_or(|b| value > b.0) {
                best = Some((value, i, found));
            }
        }
        best.map(|(_, i, found)| (i, self.finish(found)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mixed_line_is_split_as_drawn() {
        let runs = drawn("PickerHub ٢ — Design 2026");
        assert_eq!(runs.len(), 3);
        assert_eq!(runs[0], (Script::Latin, "PickerHub".into()));
        assert_eq!(
            drawn("تحليل الصور"),
            [(Script::Arabic, "تحليل الصور".into())]
        );
        let order: Vec<_> = drawn("صانع السمات Theme Forge")
            .into_iter()
            .map(|r| r.0)
            .collect();
        assert_eq!(order, [Script::Latin, Script::Arabic]);
        assert_eq!(drawn("خصم 30٪ اليوم").len(), 1);
    }
}
