//! The curator's checker, run by scripts/palettes.py: reads a collection on standard input, prints every
//! fault as JSON, and arranges the palettes so that no lead color returns within two weeks.
use pickerhub::collection::{
    Collection, Entry, LEADS_APART, QUIET_DAYS, family, faults, of_day, order_faults, season_ends,
    set_faults,
};
use pickerhub::color::Color;
use pickerhub::palette_engine::LEAD;
use std::io::Read;

/// An order for the days, found by simulated annealing: two days change places, and the change is kept when
/// it brings no like leads closer than two weeks, or now and then early on when it does. The days are a ring,
/// because the set starts over. Neighbors of one edition or composition count a little too, so the days stay
/// varied. `before` holds the leads of the days just before, the latest first: the first days keep away from
/// them too. The generator starts from a fixed number, so the same set always gets the same order.
fn arrange(palettes: &[Entry], before: &[Color]) -> Vec<Entry> {
    let n = palettes.len();
    let reach = QUIET_DAYS.min(n.saturating_sub(1) / 2);
    if reach == 0 {
        return palettes.to_vec();
    }
    let mut sorted = palettes.to_vec();
    sorted.sort_by(|a, b| a.id.cmp(&b.id));
    let leads: Vec<_> = sorted.iter().map(|e| e.five().0[LEAD]).collect();
    // What it costs to show `a` and `b` within `back` days of each other.
    let mut crowd = vec![vec![0f32; n]; n];
    let mut alike = vec![vec![[0f32; 2]; n]; n];
    for a in 0..n {
        for b in 0..n {
            let d = leads[a].delta_e(leads[b]);
            if d < LEADS_APART {
                crowd[a][b] = (1. + (LEADS_APART - d) * 10.) as f32;
            }
            alike[a][b] = [
                if sorted[a].edition == sorted[b].edition {
                    0.03
                } else {
                    0.
                },
                if sorted[a].art == sorted[b].art {
                    0.03
                } else {
                    0.
                },
            ];
        }
    }
    // What a palette costs in one of the first places, beside the days before.
    let entry: Vec<Vec<f32>> = (0..n)
        .map(|a| {
            (0..reach)
                .map(|i| {
                    let near = before.iter().take(QUIET_DAYS - i);
                    near.filter(|c| leads[a].delta_e(**c) < LEADS_APART).count() as f32 * 1.5
                })
                .collect()
        })
        .collect();
    let cost = |order: &[usize], i: usize| -> f32 {
        let own = order[i];
        let first = entry[own].get(i).copied().unwrap_or(0.);
        (1..=reach)
            .flat_map(|k| [(k, order[(i + k) % n]), (k, order[(i + n - k) % n])])
            .map(|(k, other)| {
                let [edition, art] = alike[own][other];
                crowd[own][other]
                    + if k <= 2 { edition } else { 0. }
                    + if k <= 4 { art } else { 0. }
            })
            .sum::<f32>()
            + first
    };
    let mut best: Option<(f32, Vec<usize>)> = None;
    for attempt in 0..6u64 {
        let mut seed = 0x2027 + attempt;
        let mut dice = || {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (seed >> 33) as f32 / (1u64 << 31) as f32
        };
        let mut order: Vec<usize> = (0..n).collect();
        const ROUNDS: u32 = 1_500_000;
        for round in 0..ROUNDS {
            let heat = 0.6 * (1. - round as f32 / ROUNDS as f32).powi(2) + 1e-4;
            let (i, j) = (
                (dice() * n as f32) as usize % n,
                (dice() * n as f32) as usize % n,
            );
            if i == j {
                continue;
            }
            let before = cost(&order, i) + cost(&order, j);
            order.swap(i, j);
            let worse = cost(&order, i) + cost(&order, j) - before;
            if worse > 0. && dice() >= (-worse / heat).exp() {
                order.swap(i, j);
            }
        }
        let total: f32 = (0..n).map(|i| cost(&order, i)).sum::<f32>() / 2.;
        if best.as_ref().is_none_or(|(least, _)| total < *least) {
            best = Some((total, order));
        }
        // Under one, no two like leads are left: only editions and compositions still touch.
        if best.as_ref().is_some_and(|(least, _)| *least < 1.) {
            break;
        }
    }
    let order = best.map(|(_, order)| order).unwrap_or_default();
    order.into_iter().map(|i| sorted[i].clone()).collect()
}

fn main() {
    let mut text = String::new();
    std::io::stdin().read_to_string(&mut text).unwrap();
    let mut set: Collection = match serde_json::from_str(&text) {
        Ok(set) => set,
        Err(e) => {
            println!("{}", serde_json::json!({"faults": [e.to_string()]}));
            return;
        }
    };
    let mut out: Vec<String> = set.palettes.iter().flat_map(faults).collect();
    out.extend(set_faults(&set.palettes));
    let readable = set
        .palettes
        .iter()
        .all(|e| pickerhub::palette_engine::Five::parse(&e.colors).is_some());
    let mut views = Vec::new();
    let mut late = Vec::new();
    if readable && !set.palettes.is_empty() {
        set.palettes = arrange(&set.palettes, &[]);
        late = order_faults(&set.palettes.iter().collect::<Vec<_>>());
        if let Some(end) = season_ends(&set) {
            let trend = |e: &Entry| {
                set.editions
                    .iter()
                    .any(|x| x.id == e.edition && x.until.is_some())
            };
            let rest: Vec<Entry> = set.palettes.iter().filter(|e| !trend(e)).cloned().collect();
            let before: Vec<_> = (0..QUIET_DAYS as i64)
                .map(|k| of_day(&set, &[], end - k).five().0[LEAD])
                .collect();
            let after = arrange(&rest, &before);
            late.extend(order_faults(&after.iter().collect::<Vec<_>>()));
            for (k, e) in after.iter().take(QUIET_DAYS).enumerate() {
                let lead = e.five().0[LEAD];
                if before[..QUIET_DAYS - k]
                    .iter()
                    .any(|c| lead.delta_e(*c) < LEADS_APART)
                {
                    late.push(format!("{} comes too soon after the season", e.id));
                }
            }
            set.evergreen = after.into_iter().map(|e| e.id).collect();
        }
        views = set
            .palettes
            .iter()
            .map(|e| {
                let five = e.five();
                serde_json::json!({"id": e.id, "family": family(five.0[LEAD]), "light": five.scheme(false), "dark": five.scheme(true)})
            })
            .collect();
    }
    println!(
        "{}",
        serde_json::json!({"faults": out, "order": late, "set": set, "views": views})
    );
}
