//! What a hundred hands of each trade make in a day at the usual prices, less
//! what goes into it: whether the prices a world opens with leave every trade
//! a living (Q-116).
//!
//!     cargo run --release -p sim-core --example worth -- PACK [OVERLAY...]

use sim_core::Config;

fn main() {
    let files: Vec<String> = std::env::args().skip(1).map(|f| std::fs::read_to_string(&f).unwrap()).collect();
    let over: Vec<&str> = files[1..].iter().map(String::as_str).collect();
    let c = Config::parse_layers(&files[0], &over).unwrap();
    let price = |g: &str| c.good_index(g).map_or(0.0, |g| c.goods[g].base_price);
    println!("trade                 makes                 a day      worth     inputs  left a hundred hands");
    for r in &c.recipes {
        let inputs: f64 = r.inputs.iter().map(|(g, n)| n * price(g)).sum();
        let more: f64 = r.byproducts.iter().map(|(g, n)| n * price(g)).sum();
        let each = price(&r.output) + more;
        println!("{:<21} {:<20} {:>6.2} {:>10.1} {:>10.1} {:>10.1}", r.name, r.output, r.per_worker, each * r.per_worker, inputs * r.per_worker, (each - inputs) * r.per_worker);
    }
}
