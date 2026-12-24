//! Undo and redo over whole-library snapshots, bounded like 1.x: 40 steps and 8 MiB. Every step
//! keeps the name of the edit that made it, so the interface can say what it took back.
#[derive(Default)]
pub struct EditHistory {
    undo: Vec<Step>,
    redo: Vec<Step>,
}

struct Step {
    /// The operation's name (`addPalette`), as the interface knows it.
    name: &'static str,
    library: String,
}

const MAX_ENTRIES: usize = 40;
const MAX_BYTES: usize = 8 * 1024 * 1024;

fn push(list: &mut Vec<Step>, step: Step) {
    if step.library.len() > MAX_BYTES {
        list.clear();
        return;
    }
    list.push(step);
    while list.len() > MAX_ENTRIES
        || (list.len() > 1 && list.iter().map(|s| s.library.len()).sum::<usize>() > MAX_BYTES)
    {
        list.remove(0);
    }
}

impl EditHistory {
    fn next(&self, forward: bool) -> Option<&Step> {
        (if forward { &self.redo } else { &self.undo }).last()
    }
    pub fn peek(&self, forward: bool) -> Option<&str> {
        self.next(forward).map(|s| s.library.as_str())
    }
    /// What undo (or redo) would take back (or do again).
    pub fn name(&self, forward: bool) -> Option<&'static str> {
        self.next(forward).map(|s| s.name)
    }
    /// Every library undo or redo could go back to, as it was written.
    pub fn libraries(&self) -> impl Iterator<Item = &str> {
        self.undo
            .iter()
            .chain(&self.redo)
            .map(|s| s.library.as_str())
    }
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
    /// Records that `name` took the library from `before` to `after`. A change clears the redo list.
    pub fn commit(&mut self, name: &'static str, before: String, after: &str) {
        if before == after {
            return;
        }
        push(
            &mut self.undo,
            Step {
                name,
                library: before,
            },
        );
        self.redo.clear();
    }
    /// Steps back (or forward). Returns the snapshot to apply, if there is one.
    pub fn travel(&mut self, current: String, forward: bool) -> Option<String> {
        let (source, target) = if forward {
            (&mut self.redo, &mut self.undo)
        } else {
            (&mut self.undo, &mut self.redo)
        };
        let Step { name, library } = source.pop()?;
        push(
            target,
            Step {
                name,
                library: current,
            },
        );
        Some(library)
    }
    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn undo_redo_and_bounds() {
        let mut h = EditHistory::default();
        h.commit("first", "a".into(), "b");
        h.commit("second", "b".into(), "c");
        assert_eq!(h.travel("c".into(), false).as_deref(), Some("b"));
        assert_eq!(h.travel("b".into(), false).as_deref(), Some("a"));
        assert_eq!(h.travel("a".into(), false), None);
        assert_eq!(h.travel("a".into(), true).as_deref(), Some("b"));
        h.commit("third", "b".into(), "z");
        assert!(!h.can_redo());
        for i in 0..100 {
            h.commit("many", i.to_string(), "x");
        }
        assert_eq!(h.undo.len(), MAX_ENTRIES);
    }
    #[test]
    fn a_step_keeps_its_name_both_ways() {
        let mut h = EditHistory::default();
        assert_eq!(h.name(false), None);
        h.commit("addPalette", "a".into(), "b");
        h.commit("setColor", "b".into(), "c");
        assert_eq!(h.name(false), Some("setColor"));
        h.travel("c".into(), false);
        assert_eq!(
            (h.name(false), h.name(true)),
            (Some("addPalette"), Some("setColor"))
        );
        h.travel("b".into(), true);
        assert_eq!((h.name(false), h.name(true)), (Some("setColor"), None));
    }
}
