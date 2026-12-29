//! Graf titik jalan untuk monster. Sengaja tanpa Bevy agar mudah diuji:
//! `rustc --test --edition 2024 src/nav.rs -o navtest && ./navtest`

/// Posisi (x, z) tiap titik.
pub const NODES: [(f32, f32); 11] = [
    (0.0, 0.0),   // 0 tengah lobby
    (0.0, 3.5),   // 1 depan
    (0.0, -4.5),  // 2 depan pintu utara
    (-4.5, 0.0),  // 3 depan pintu kantor
    (-8.0, 0.0),  // 4 kantor
    (4.5, 0.0),   // 5 depan pintu gudang
    (8.0, 0.0),   // 6 gudang
    (0.0, -7.5),  // 7 awal lorong
    (0.0, -14.0), // 8 ujung lorong
    (3.0, -3.5),  // 9 dekat panel
    (-3.0, 3.0),  // 10 sudut barat daya
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Gate {
    Open,
    Office,
    Storage,
    North,
}

pub const EDGES: [(usize, usize, Gate); 13] = [
    (0, 1, Gate::Open),
    (0, 2, Gate::Open),
    (0, 3, Gate::Open),
    (0, 5, Gate::Open),
    (0, 9, Gate::Open),
    (0, 10, Gate::Open),
    (1, 10, Gate::Open),
    (2, 9, Gate::Open),
    (5, 9, Gate::Open),
    (3, 4, Gate::Office),
    (5, 6, Gate::Storage),
    (2, 7, Gate::North),
    (7, 8, Gate::Open),
];

pub fn nearest(x: f32, z: f32) -> usize {
    let d = |i: usize| (NODES[i].0 - x).powi(2) + (NODES[i].1 - z).powi(2);
    (0..NODES.len())
        .min_by(|a, b| d(*a).total_cmp(&d(*b)))
        .unwrap_or(0)
}

/// Jalur terpendek (jumlah langkah), tanpa titik awal. `None` jika tertutup.
pub fn path(from: usize, to: usize, open: impl Fn(Gate) -> bool) -> Option<Vec<usize>> {
    let mut came = [usize::MAX; NODES.len()];
    came[from] = from;
    let mut queue = std::collections::VecDeque::from([from]);
    while let Some(node) = queue.pop_front() {
        for (a, b, gate) in EDGES {
            let next = if a == node {
                b
            } else if b == node {
                a
            } else {
                continue;
            };
            if came[next] == usize::MAX && open(gate) {
                came[next] = node;
                queue.push_back(next);
            }
        }
    }
    if came[to] == usize::MAX {
        return None;
    }
    let mut route = Vec::new();
    let mut node = to;
    while node != from {
        route.push(node);
        node = came[node];
    }
    route.reverse();
    Some(route)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semua_titik_terhubung_saat_pintu_terbuka() {
        for a in 0..NODES.len() {
            for b in 0..NODES.len() {
                assert!(path(a, b, |_| true).is_some(), "{a} -> {b}");
            }
        }
    }

    #[test]
    fn pintu_tertutup_menghalangi() {
        let shut = |g| g == Gate::Open;
        assert_eq!(path(0, 4, shut), None);
        assert_eq!(path(0, 8, shut), None);
        assert_eq!(path(0, 9, shut), Some(vec![9]));
    }

    #[test]
    fn titik_terdekat() {
        assert_eq!(nearest(-7.0, 0.5), 4);
        assert_eq!(nearest(0.2, -13.0), 8);
    }
}
