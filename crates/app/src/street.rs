//! The ways of a town as a network, so that porters and carts can be sent from
//! door to door without cutting across roofs or water.

use eframe::egui::Pos2;
use std::collections::{BinaryHeap, HashMap};
use std::rc::Rc;

/// Points along a way are this far apart, and ways this near each other meet,
/// in units of the models.
const SPACING: f32 = 0.8;
const WELD: f32 = 0.65;

#[derive(Clone, Default)]
pub struct Net {
    pub nodes: Vec<Pos2>,
    /// For each hub, the next node on the way to it from every node.
    towards: Rc<Vec<Vec<u32>>>,
    hubs: Vec<u32>,
}

struct Making {
    nodes: Vec<Pos2>,
    links: Vec<Vec<(u32, f32)>>,
    cells: HashMap<(i32, i32), Vec<u32>>,
    weld: f32,
}

impl Making {
    fn cell(&self, p: Pos2) -> (i32, i32) {
        ((p.x / self.weld).floor() as i32, (p.y / self.weld).floor() as i32)
    }

    fn near(&self, p: Pos2) -> Option<u32> {
        let (x, y) = self.cell(p);
        (x - 1..=x + 1)
            .flat_map(|i| (y - 1..=y + 1).map(move |j| (i, j)))
            .filter_map(|c| self.cells.get(&c))
            .flatten()
            .copied()
            .filter(|&n| self.nodes[n as usize].distance(p) <= self.weld)
            .min_by(|&a, &b| self.nodes[a as usize].distance(p).total_cmp(&self.nodes[b as usize].distance(p)))
    }

    fn node(&mut self, p: Pos2) -> u32 {
        if let Some(n) = self.near(p) {
            return n;
        }
        let n = self.nodes.len() as u32;
        self.nodes.push(p);
        self.links.push(Vec::new());
        let cell = self.cell(p);
        self.cells.entry(cell).or_default().push(n);
        n
    }

    fn link(&mut self, a: u32, b: u32) {
        if a != b && !self.links[a as usize].iter().any(|l| l.0 == b) {
            let d = self.nodes[a as usize].distance(self.nodes[b as usize]);
            self.links[a as usize].push((b, d));
            self.links[b as usize].push((a, d));
        }
    }

    /// Which piece of the network each node is in.
    fn pieces(&self) -> Vec<usize> {
        let mut piece = vec![usize::MAX; self.nodes.len()];
        let mut count = 0;
        for start in 0..self.nodes.len() {
            if piece[start] != usize::MAX {
                continue;
            }
            let mut stack = vec![start];
            piece[start] = count;
            while let Some(a) = stack.pop() {
                for &(b, _) in &self.links[a] {
                    if piece[b as usize] == usize::MAX {
                        piece[b as usize] = count;
                        stack.push(b as usize);
                    }
                }
            }
            count += 1;
        }
        piece
    }
}

impl Net {
    /// Joins the ways into one network. `doors` are places that are reached
    /// straight from the nearest way, `hubs` those that journeys are made to
    /// and from, and `bu` the size of a unit of the models.
    pub fn new(ways: &[&[Pos2]], doors: &[Pos2], hubs: &[Pos2], wet: &dyn Fn(Pos2) -> bool, bu: f32) -> Net {
        let mut m = Making { nodes: Vec::new(), links: Vec::new(), cells: HashMap::new(), weld: WELD * bu };
        for way in ways {
            let mut last: Option<u32> = None;
            for pair in way.windows(2) {
                let n = (pair[0].distance(pair[1]) / (SPACING * bu)).ceil().max(1.0) as usize;
                for i in 0..=n {
                    let p = pair[0].lerp(pair[1], i as f32 / n as f32);
                    if wet(p) {
                        last = None;
                        continue;
                    }
                    let node = m.node(p);
                    if let Some(a) = last {
                        m.link(a, node);
                    }
                    last = Some(node);
                }
            }
        }
        if m.nodes.is_empty() {
            return Net::default();
        }
        // Pieces that do not meet are joined where they come nearest without
        // crossing water, the main one first.
        let dry = |a: Pos2, b: Pos2| {
            let n = (a.distance(b) / (0.5 * bu)).ceil().max(1.0) as usize;
            (1..n).all(|i| !wet(a.lerp(b, i as f32 / n as f32)))
        };
        let piece = m.pieces();
        let count = piece.iter().max().map_or(0, |p| p + 1);
        let mut members = vec![Vec::new(); count];
        for (node, &p) in piece.iter().enumerate() {
            members[p].push(node as u32);
        }
        members.sort_by_key(|p| std::cmp::Reverse(p.len()));
        let mut joined: Vec<u32> = members.first().cloned().unwrap_or_default();
        for part in members.iter().skip(1) {
            // A few nodes of each are enough to find a short link.
            let step = (part.len() / 12).max(1);
            let among = (joined.len() / 400).max(1);
            let best = part
                .iter()
                .step_by(step)
                .flat_map(|&a| joined.iter().step_by(among).map(move |&b| (a, b)))
                .map(|(a, b)| (a, b, m.nodes[a as usize].distance(m.nodes[b as usize])))
                .filter(|&(a, b, d)| d < 40.0 * bu && dry(m.nodes[a as usize], m.nodes[b as usize]))
                .min_by(|x, y| x.2.total_cmp(&y.2));
            if let Some((a, b, _)) = best {
                m.link(a, b);
                joined.extend(part);
            }
        }
        let nearest = |m: &Making, among: &[u32], p: Pos2| {
            let by = |&n: &u32| m.nodes[n as usize].distance_sq(p);
            among
                .iter()
                .copied()
                .filter(|&n| dry(m.nodes[n as usize], p))
                .min_by(|a, b| by(a).total_cmp(&by(b)))
                .or_else(|| among.iter().copied().min_by(|a, b| by(a).total_cmp(&by(b))))
        };
        let door = |m: &mut Making, p: Pos2| {
            let near = nearest(m, &joined, p);
            let node = m.node(p);
            if let Some(n) = near {
                m.link(n, node);
            }
            node
        };
        for &p in doors {
            door(&mut m, p);
        }
        let hubs: Vec<u32> = hubs.iter().map(|&p| door(&mut m, p)).collect();
        // The shortest way to each hub from everywhere.
        let towards = hubs
            .iter()
            .map(|&hub| {
                let mut next = vec![u32::MAX; m.nodes.len()];
                let mut best = vec![f32::MAX; m.nodes.len()];
                let mut heap = BinaryHeap::new();
                (best[hub as usize], next[hub as usize]) = (0.0, hub);
                heap.push((std::cmp::Reverse(0_u64), hub));
                while let Some((std::cmp::Reverse(at), a)) = heap.pop() {
                    if at as f32 / 1000.0 > best[a as usize] + 0.01 {
                        continue;
                    }
                    for &(b, d) in &m.links[a as usize] {
                        let far = best[a as usize] + d;
                        if far < best[b as usize] {
                            (best[b as usize], next[b as usize]) = (far, a);
                            heap.push((std::cmp::Reverse((far * 1000.0) as u64), b));
                        }
                    }
                }
                next
            })
            .collect();
        Net { nodes: m.nodes, towards: Rc::new(towards), hubs }
    }

    /// The way from a hub to the place on the network nearest `to`, or nothing
    /// if the two do not join.
    pub fn path(&self, hub: usize, to: Pos2) -> Option<Vec<Pos2>> {
        let towards = self.towards.get(hub)?;
        let end = (0..self.nodes.len()).filter(|&n| towards[n] != u32::MAX).min_by(|&a, &b| self.nodes[a].distance_sq(to).total_cmp(&self.nodes[b].distance_sq(to)))?;
        let mut way = vec![self.nodes[end]];
        let mut at = end;
        while at != self.hubs[hub] as usize && way.len() <= self.nodes.len() {
            at = towards[at] as usize;
            way.push(self.nodes[at]);
        }
        way.reverse();
        Some(way)
    }

    /// The same network moved.
    pub fn moved(&self, to: impl Fn(Pos2) -> Pos2) -> Net {
        Net { nodes: self.nodes.iter().map(|&p| to(p)).collect(), towards: self.towards.clone(), hubs: self.hubs.clone() }
    }
}

/// How long a way is.
pub fn length(way: &[Pos2]) -> f32 {
    way.windows(2).map(|p| p[0].distance(p[1])).sum()
}

/// The spot `far` along a way, and the way it runs there.
pub fn at(way: &[Pos2], far: f32) -> (Pos2, eframe::egui::Vec2) {
    let mut left = far.max(0.0);
    for p in way.windows(2) {
        let step = p[0].distance(p[1]);
        if left <= step && step > 0.0 {
            return (p[0].lerp(p[1], left / step), (p[1] - p[0]) / step);
        }
        left -= step;
    }
    let n = way.len();
    let run = if n > 1 { (way[n - 1] - way[n - 2]).normalized() } else { eframe::egui::Vec2::new(1.0, 0.0) };
    (way.last().copied().unwrap_or(Pos2::ZERO), run)
}
