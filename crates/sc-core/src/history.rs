//! Rückgängig und Wiederholen über Zustandskopien (REQ-19).

/// Verlauf für einen klonbaren Zustand.
#[derive(Debug, Clone)]
pub struct History<T: Clone> {
    undo: Vec<T>,
    redo: Vec<T>,
    limit: usize,
}

impl<T: Clone> History<T> {
    pub fn new(limit: usize) -> Self {
        Self {
            undo: Vec::new(),
            redo: Vec::new(),
            limit: limit.max(1),
        }
    }

    /// Vor einer Änderung aufrufen, mit dem Zustand vor der Änderung.
    pub fn record(&mut self, before: T) {
        self.undo.push(before);
        if self.undo.len() > self.limit {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    /// Liefert den vorherigen Zustand; `current` wandert auf den Wiederholen-Stapel.
    pub fn undo(&mut self, current: T) -> Option<T> {
        let prev = self.undo.pop()?;
        self.redo.push(current);
        Some(prev)
    }

    /// Liefert den zuletzt zurückgenommenen Zustand.
    pub fn redo(&mut self, current: T) -> Option<T> {
        let next = self.redo.pop()?;
        self.undo.push(current);
        Some(next)
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schrittweise_zurueck_und_vor() {
        let mut h = History::new(10);
        let mut s = 0;
        for next in 1..=3 {
            h.record(s);
            s = next;
        }
        s = h.undo(s).unwrap();
        assert_eq!(s, 2);
        s = h.undo(s).unwrap();
        assert_eq!(s, 1);
        s = h.redo(s).unwrap();
        assert_eq!(s, 2);
        assert!(h.can_redo());
    }

    #[test]
    fn neue_aenderung_loescht_wiederholen() {
        let mut h = History::new(10);
        h.record(0);
        let s = h.undo(1).unwrap();
        assert_eq!(s, 0);
        h.record(s);
        assert!(!h.can_redo());
    }

    #[test]
    fn grenze_verwirft_aelteste() {
        let mut h = History::new(2);
        h.record(1);
        h.record(2);
        h.record(3);
        assert_eq!(h.undo(4), Some(3));
        assert_eq!(h.undo(3), Some(2));
        assert_eq!(h.undo(2), None);
    }
}
