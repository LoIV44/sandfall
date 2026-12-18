use std::{
    collections::VecDeque,
    env,
    fmt::Write as _,
    fs::OpenOptions,
    io::Write as _,
    path::Path,
    process::ExitCode,
};

const USAGE: &str =
    "Usage: sandfall <odd side 9–101> <grains 1–100000> <new output.svg>";

struct Pile {
    side: usize,
    height: Vec<u32>,
    escaped: u32,
    topples: u64,
}

impl Pile {
    fn drop(side: usize, grains: u32) -> Self {
        let mut height = vec![0; side * side];
        let center = (side / 2) * side + side / 2;
        height[center] = grains;
        let mut queue = VecDeque::from([center]);
        let mut queued = vec![false; height.len()];
        queued[center] = true;
        let mut escaped = 0;
        let mut topples = 0;
        while let Some(i) = queue.pop_front() {
            queued[i] = false;
            let amount = height[i] / 4;
            height[i] %= 4;
            if amount == 0 {
                continue;
            }
            topples += u64::from(amount);
            let (x, y) = (i % side, i / side);
            let neighbors = [
                (x > 0).then(|| i - 1),
                (x + 1 < side).then(|| i + 1),
                (y > 0).then(|| i - side),
                (y + 1 < side).then(|| i + side),
            ];
            for neighbor in neighbors {
                if let Some(j) = neighbor {
                    height[j] += amount;
                    if height[j] >= 4 && !queued[j] {
                        queued[j] = true;
                        queue.push_back(j);
                    }
                } else {
                    escaped += amount;
                }
            }
        }
        Self { side, height, escaped, topples }
    }

    fn svg(&self) -> String {
        let mut out = String::new();
        let side = self.side;
        let extent = side + 4;
        writeln!(out, r#"<svg xmlns="http://www.w3.org/2000/svg" width="720" height="720" viewBox="0 0 {extent} {extent}" shape-rendering="crispEdges" role="img">"#).unwrap();
        out.push_str("<title>Sandfall: a stabilized sandpile</title>\n");
        writeln!(out, r##"<rect width="{extent}" height="{extent}" fill="#141d24"/>"##).unwrap();
        for (level, color) in ["#24343e", "#50a596", "#f1c684", "#f0785e"].iter().enumerate() {
            write!(out, r#"<path fill="{color}" d=""#).unwrap();
            for (y, row) in self.height.chunks(side).enumerate() {
                let mut x = 0;
                while x < side {
                    if row[x] != level as u32 {
                        x += 1;
                        continue;
                    }
                    let start = x;
                    while x < side && row[x] == level as u32 {
                        x += 1;
                    }
                    let len = x - start;
                    write!(out, "M{} {}h{len}v1h-{len}z", start + 2, y + 2).unwrap();
                }
            }
            out.push_str("\"/>\n");
        }
        out.push_str("</svg>\n");
        out
    }
}

fn run(args: &[String]) -> Result<(), String> {
    let [s, g, output] = args else { return Err(USAGE.into()) };
    let side = s.parse::<usize>().ok().filter(|n| (9..=101).contains(n) && n % 2 == 1)
        .ok_or_else(|| "side must be an odd integer from 9 to 101".to_string())?;
    let grains = g.parse::<u32>().ok().filter(|n| (1..=100_000).contains(n))
        .ok_or_else(|| "grains must be an integer from 1 to 100000".to_string())?;
    if Path::new(output).extension().and_then(|x| x.to_str()) != Some("svg") {
        return Err("output path must end in .svg".into());
    }
    let pile = Pile::drop(side, grains);
    let mut file = OpenOptions::new().write(true).create_new(true).open(output)
        .map_err(|e| format!("cannot create {output}: {e}"))?;
    file.write_all(pile.svg().as_bytes()).map_err(|e| format!("cannot write {output}: {e}"))?;
    println!("Retained {} of {grains} grains; {} escaped; {} topples.", grains - pile.escaped, pile.escaped, pile.topples);
    Ok(())
}

fn main() -> ExitCode {
    let args = env::args().skip(1).collect::<Vec<_>>();
    if args.len() == 1 && (args[0] == "--help" || args[0] == "-h") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => { eprintln!("{e}"); ExitCode::from(2) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_grains_topple_to_four_neighbors() {
        let p = Pile::drop(9, 4);
        assert_eq!((p.escaped, p.topples, p.height[40]), (0, 1, 0));
        for i in [31, 39, 41, 49] {
            assert_eq!(p.height[i], 1);
        }
        assert_eq!(p.height.iter().sum::<u32>(), 4);
    }

    #[test]
    fn open_edges_conserve_mass_and_final_state_is_stable() {
        for (side, grains) in [(9, 559), (21, 2600), (51, 8100)] {
            let p = Pile::drop(side, grains);
            assert!(p.height.iter().all(|&n| n < 4));
            assert_eq!(p.height.iter().sum::<u32>() + p.escaped, grains);
            assert!(p.escaped > 0);
        }
    }

    #[test]
    fn centered_pile_has_rotational_symmetry() {
        let p = Pile::drop(17, 600);
        for y in 0..p.side {
            for x in 0..p.side {
                assert_eq!(p.height[y * p.side + x], p.height[x * p.side + p.side - 1 - y]);
            }
        }
    }

    #[test]
    fn batched_algorithm_matches_single_topple_reference() {
        let n = 9;
        let mut expected = vec![0; n * n];
        expected[40] = 235;
        let mut topples = 0;
        while let Some(i) = expected.iter().position(|&h| h >= 4) {
            expected[i] -= 4;
            topples += 1;
            for (x, y) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let a = (i % n) as isize + x;
                let b = (i / n) as isize + y;
                if (0..n as isize).contains(&a) && (0..n as isize).contains(&b) {
                    expected[b as usize * n + a as usize] += 1;
                }
            }
        }
        let p = Pile::drop(n, 235);
        assert_eq!(p.height, expected);
        assert_eq!(p.topples, topples);
    }
}
