//! How often does plague come to a place, and what share of it dies? Each is
//! to be held against its own source, and not the total (Q-078). On the mainland
//! every 15 to 30 years, and 10 to 25% of a place [ref: benchmarks-2, 2.2]; for
//! England see section 8.3 of the benchmarks.
//!
//! Usage: plague PACK [OVERLAY...] [--maps N] [--years N]

use sim_core::{config::Config, World};

/// Place-years lived, visits, sum over visits of the share dead of sickness,
/// visits that met another still going, dead in visits, all dead of sickness
/// and calamity, and person-years.
type Sums = [f64; 7];

fn run(mut c: Config, map: u64, years: u64) -> [Sums; 4] {
    c.on_map(c.seed + map, 0);
    let mut w = World::new(c);
    let kind = w.config.events.iter().position(|e| e.name == "plague").expect("plague");
    let mut sums = [[0.0; 7]; 4];
    // For each place: whether it is sick, its people and its dead when that began.
    let mut sick: Vec<Option<(f64, f64, usize)>> = Vec::new();
    for _ in 0..years * 365 {
        w.step();
        sick.resize(w.settlements.len(), None);
        for (s, t) in w.settlements.iter().enumerate().filter(|(_, t)| t.outside.is_none()) {
            let people = f64::from(t.population);
            let within = t.townsfolk(&w.config.recipes) * w.head();
            let size = [1000.0, 2500.0, 10_000.0].iter().filter(|&&n| within >= n).count();
            if people > 0.0 {
                sums[size][0] += 1.0 / 365.0;
                sums[size][6] += people / 365.0;
            }
            let here = w.troubles.iter().filter(|x| x.kind == kind && w.reaches(x, s)).count();
            match (sick[s], here) {
                (None, 1..) if people > 0.0 => sick[s] = Some((people, t.deaths_by[1], size)),
                (Some((began, dead, size)), 0) => {
                    sums[size][1] += 1.0;
                    sums[size][2] += (t.deaths_by[1] - dead) / began;
                    sums[size][4] += t.deaths_by[1] - dead;
                    sick[s] = None;
                }
                (Some(_), 2..) => sums[size][3] += 1.0 / 90.0,
                _ => {}
            }
        }
    }
    for t in w.settlements.iter().filter(|t| t.outside.is_none()) {
        sums[0][5] += t.deaths_by[1];
    }
    sums
}

fn main() {
    let (mut files, mut maps, mut years) = (Vec::new(), 4u64, 60u64);
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut number = || args.next().and_then(|x| x.parse().ok()).expect("a number");
        match a.as_str() {
            "--maps" => maps = number(),
            "--years" => years = number(),
            _ => files.push(std::fs::read_to_string(&a).unwrap_or_else(|e| panic!("{a}: {e}"))),
        }
    }
    let layers: Vec<&str> = files[1..].iter().map(String::as_str).collect();
    let config = Config::parse_layers(&files[0], &layers).expect("the pack and its layers");
    let ends: Vec<[Sums; 4]> = std::thread::scope(|s| {
        let all: Vec<_> = (0..maps).map(|m| { let c = config.clone(); s.spawn(move || run(c, m, years)) }).collect();
        all.into_iter().map(|h| h.join().expect("a world")).collect()
    });
    let sum = |k: usize, i: usize| ends.iter().map(|e| e[k][i]).sum::<f64>();
    println!("{maps} maps, {years} years; real people in the place itself: a visit every so many years, share dead in one, weeks with two at once per visit");
    for (k, name) in ["under 1,000", "to 2,500", "to 10,000", "10,000 on"].iter().enumerate() {
        let visits = sum(k, 1).max(1e-9);
        println!("{name:<13} {:6.1} years {:6.1}% dead {:6.1} weeks   ({:.0} visits)", sum(k, 0) / visits, 100.0 * sum(k, 2) / visits, 90.0 / 7.0 * sum(k, 3) / visits, sum(k, 1));
    }
    let lived: f64 = (0..4).map(|k| sum(k, 6)).sum();
    let plague: f64 = (0..4).map(|k| sum(k, 4)).sum();
    println!("dead a year per 1,000: in plague {:.1}, of all sickness and calamity {:.1}", 1000.0 * plague / lived, 1000.0 * sum(0, 5) / lived);
}
