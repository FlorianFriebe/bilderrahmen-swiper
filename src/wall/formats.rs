//! Formate einer Collage mit Anteilen (Summe 100 %), wie die Seitenleiste sie als Zeilen zeigt:
//! lesen, setzen, Anteil ändern (die anderen passen sich an), Format dazu oder weg. Dazu die
//! Vorlagen für die echten Druckmaße und das Anpassen älterer gespeicherter Wände.

use super::*;

/// Aktueller Stand der gespeicherten Wand-Daten.
pub const REV: u8 = 1;

/// Kleinster Anteil eines Formats in der Mischung (%).
const MIN_SHARE: f32 = 5.0;

impl Wall {
    /// Ältere gespeicherte Wände an den aktuellen Stand anpassen. Seit 3.21 nutzen „Locker“
    /// und „Lückenlos“ dieselbe Liste der Formate mit Anteilen (`fill.shares`).
    pub fn upgrade(&mut self) {
        if self.rev < 1 && self.arrange == Arrange::Collage {
            let mut v = vec![(self.size.clone(), 100.0)];
            let extra: Vec<String> = self
                .mix
                .iter()
                .filter(|m| **m != self.size)
                .cloned()
                .collect();
            if !extra.is_empty() {
                // früher bekam etwa jedes dritte Foto eine der weiteren Größen
                v[0].1 = 67.0;
                for m in &extra {
                    v.push((m.clone(), 33.0 / extra.len() as f32));
                }
            }
            self.fill.shares = v;
        }
        self.mix.clear();
        self.rev = REV;
    }

    /// Formate mit Anteil (Summe 100), wie sie die Seitenleiste zeigt. Raster und Reihen
    /// haben immer genau eins.
    pub fn formats(&self) -> Vec<(String, f32)> {
        let v: Vec<(String, f32)> = match self.arrange {
            Arrange::Raster | Arrange::Reihen => vec![],
            _ => self
                .fill
                .shares
                .iter()
                .filter(|(_, w)| *w > 0.0)
                .cloned()
                .collect(),
        };
        if v.is_empty() {
            return vec![(self.size.clone(), 100.0)];
        }
        let total: f32 = v.iter().map(|(_, w)| w).sum();
        v.into_iter().map(|(s, w)| (s, w / total * 100.0)).collect()
    }

    /// Formate setzen; das erste ist zugleich die Standardgröße der Wand.
    pub fn set_formats(&mut self, v: Vec<(String, f32)>) {
        if let Some((first, _)) = v.first() {
            self.size = first.clone();
        }
        if !matches!(self.arrange, Arrange::Raster | Arrange::Reihen) {
            self.fill.shares = v;
        }
    }
}

/// Anteil von Zeile `i` auf `pct` setzen; die anderen Zeilen teilen sich den Rest im alten
/// Verhältnis. Jede Zeile behält mindestens 5 %.
pub fn share_set(v: &mut [(String, f32)], i: usize, pct: f32) {
    let n = v.len();
    if n < 2 || i >= n {
        return;
    }
    let pct = pct.clamp(MIN_SHARE, 100.0 - MIN_SHARE * (n - 1) as f32);
    let rest_old: f32 = v
        .iter()
        .enumerate()
        .filter(|(k, _)| *k != i)
        .map(|(_, e)| e.1)
        .sum();
    let rest_new = 100.0 - pct;
    for (k, e) in v.iter_mut().enumerate() {
        if k == i {
            e.1 = pct;
        } else if rest_old > 0.0 {
            e.1 = e.1 / rest_old * rest_new;
        } else {
            e.1 = rest_new / (n - 1) as f32;
        }
    }
    // kleinster Anteil: auffüllen, was fehlt, von der größten anderen Zeile nehmen
    for k in 0..n {
        if k != i && v[k].1 < MIN_SHARE {
            let need = MIN_SHARE - v[k].1;
            v[k].1 = MIN_SHARE;
            if let Some(j) = (0..n)
                .filter(|j| *j != i && *j != k)
                .max_by(|a, b| v[*a].1.total_cmp(&v[*b].1))
            {
                v[j].1 -= need;
            }
        }
    }
}

/// Ein Format dazunehmen (20 %, die anderen werden kleiner). Gibt `false`, wenn es schon drin ist.
pub fn share_add(v: &mut Vec<(String, f32)>, name: &str) -> bool {
    if v.iter().any(|(s, _)| s == name) {
        return false;
    }
    if v.is_empty() {
        v.push((name.into(), 100.0));
        return true;
    }
    for e in v.iter_mut() {
        e.1 *= 0.8;
    }
    v.push((name.into(), 20.0));
    true
}

/// Zeile `i` entfernen; die anderen wachsen im alten Verhältnis auf 100 %. Die letzte bleibt.
pub fn share_remove(v: &mut Vec<(String, f32)>, i: usize) {
    if v.len() < 2 || i >= v.len() {
        return;
    }
    v.remove(i);
    let total: f32 = v.iter().map(|(_, w)| w).sum();
    let n = v.len() as f32;
    for e in v.iter_mut() {
        e.1 = if total > 0.0 {
            e.1 / total * 100.0
        } else {
            100.0 / n
        };
    }
}

/// Vorlagen für die echten Druckmaße.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SizePreset {
    /// übliche Maße im Fotolabor (etwas größer als der Name)
    Labor,
    /// genau wie der Name (10 × 15 cm)
    Nenn,
    /// eigene, nachgemessene Werte
    Eigene,
}

impl SizePreset {
    pub const ALL: [SizePreset; 3] = [SizePreset::Labor, SizePreset::Nenn, SizePreset::Eigene];
    pub fn label(self) -> &'static str {
        match self {
            SizePreset::Labor => "Standard-Fotolabor",
            SizePreset::Nenn => "Exakte Nennmaße",
            SizePreset::Eigene => "Benutzerdefiniert",
        }
    }
    /// Welche Vorlage passt zu diesen Maßen?
    pub fn of(sizes: &[PrintSize]) -> SizePreset {
        if sizes == default_sizes().as_slice() {
            SizePreset::Labor
        } else if sizes == exact_sizes().as_slice() {
            SizePreset::Nenn
        } else {
            SizePreset::Eigene
        }
    }
}

/// Maße genau wie der Name („10x15“ = 10 × 15 cm).
pub fn exact_sizes() -> Vec<PrintSize> {
    default_sizes()
        .into_iter()
        .map(|mut s| {
            let mut it = s.name.split('x').filter_map(|n| n.parse::<f32>().ok());
            if let (Some(a), Some(b)) = (it.next(), it.next()) {
                s.short = a.min(b);
                s.long = a.max(b);
            }
            s
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(x: &[(&str, f32)]) -> Vec<(String, f32)> {
        x.iter().map(|(s, w)| (s.to_string(), *w)).collect()
    }
    fn sum(v: &[(String, f32)]) -> f32 {
        v.iter().map(|(_, w)| w).sum()
    }

    #[test]
    fn moving_one_share_scales_the_others() {
        let mut s = v(&[("10x15", 70.0), ("13x18", 25.0), ("20x30", 5.0)]);
        share_set(&mut s, 0, 40.0);
        assert!((s[0].1 - 40.0).abs() < 0.01);
        assert!((sum(&s) - 100.0).abs() < 0.01);
        // 25:5 bleibt im Verhältnis 5:1
        assert!((s[1].1 / s[2].1 - 5.0).abs() < 0.01);
        // kein Anteil unter 5 %
        share_set(&mut s, 1, 99.0);
        assert!(s.iter().all(|(_, w)| *w >= MIN_SHARE - 0.01), "{s:?}");
        assert!((sum(&s) - 100.0).abs() < 0.01);
    }

    #[test]
    fn add_and_remove_keep_100() {
        let mut s = v(&[("10x15", 100.0)]);
        assert!(share_add(&mut s, "13x18"));
        assert!(!share_add(&mut s, "13x18"));
        assert_eq!(s.len(), 2);
        assert!((sum(&s) - 100.0).abs() < 0.01);
        share_remove(&mut s, 0);
        assert_eq!(s, v(&[("13x18", 100.0)]));
        share_remove(&mut s, 0);
        assert_eq!(s.len(), 1);
    }

    #[test]
    fn presets_are_recognised() {
        assert_eq!(SizePreset::of(&default_sizes()), SizePreset::Labor);
        assert_eq!(SizePreset::of(&exact_sizes()), SizePreset::Nenn);
        let e = exact_sizes();
        assert_eq!((e[1].short, e[1].long), (10.0, 15.0));
        let mut c = default_sizes();
        c[0].short = 9.1;
        assert_eq!(SizePreset::of(&c), SizePreset::Eigene);
    }
}
