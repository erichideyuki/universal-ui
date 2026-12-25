// SPDX-License-Identifier: MPL-2.0

//! The same screens drawn by the controls of the system and by our themes, one against the other:
//!
//!   cargo build --release -p uui-bench --examples
//!   target/release/examples/native [rounds=N] [quick | starts] [way=WAY] [pictures=FOLDER] [SIDE...]
//!
//! The sides are `classic` (user32 and comctl32 without visual styles), `themed` (comctl32 version
//! 6) and any theme of ours (`native_ours`), with these words after it:
//!
//! - `rows`: rows of the heights of the w9x theme and of the classic controls. Without it a list of
//!   another theme shows and scrolls other rows, and is not told against the native one;
//! - `child`: the popups in windows of their own, as in a form of another toolkit;
//! - `dll`: the program of `target/dll/examples` (`cargo build --profile dll ...`), beside this one.
//!
//! Each side is a program of its own, so that memory, objects and start are only of it; they run by
//! turns, `rounds` times, and what is told is the median of the rounds and the lowest and highest of
//! them. A ratio is made inside each round. When the rounds of a side fall in two groups, the machine had two
//! speeds: there is no ratio then, and it has to be measured again. "Of the best" is the ratio of the lowest 10th
//! percentiles of all the rounds, for a machine that others load.
//!
//! The windows are off every screen and never active, on a desktop of their own that is never shown, and
//! the processes are not slowed down for not being in front (`native_common::settle` says why; `UUI_DESKTOP=user` and
//! `UUI_ECO=1` measure the opposite). The three ways to look at each scene:
//!
//! - `window`: from the input to the end of `GdiFlush`, in the DC of a real window;
//! - `fence`: the same, and one pixel read back from the window before the clock is read;
//! - `memory`: only the paint, `WM_PRINT` or ours, into an image of 32 bits in memory.
//!
//! A round waits up to 20 seconds (`wait=N`) for the other programs to leave half of the processors free.
//! `quick` runs only the first way, `way=` only one of them, both without the starts, and `starts` only the starts of the processes. `pictures` runs each
//! side once and keeps what the windows had, to be looked at: never inside the repository.
//! `native_ours THEME split` tells where the time of ours goes.
//!
//! `UUI_CPUS=FFF` (hexadecimal) keeps all of them on some processors, for a machine with two kinds.

#[cfg(windows)]
mod driver {
    use std::collections::BTreeMap;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    const SIDES: [&str; 9] = ["classic", "w9x", "themed", "w10", "macos", "ios", "winui", "material", "material-dense"];
    const MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0"><assemblyIdentity version="1.0.0.0" processorArchitecture="*" name="native" type="win32"/><dependency><dependentAssembly><assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/></dependentAssembly></dependency></assembly>"#;

    /// The numbers of one side in one scene, a round after the other.
    type Table = BTreeMap<(String, String, String), Vec<Vec<f64>>>;

    /// Heights of the rows of the classic side: a list, a table and a tree.
    const ROWS: &str = "17,17,16";

    /// Whether the rounds are of two speeds: at least two of them on each side of a wide gap.
    fn two_groups(all: &[f64]) -> bool {
        let mut all = all.to_vec();
        all.sort_by(f64::total_cmp);
        (2..all.len().saturating_sub(1)).any(|i| all[i] > 1.4 * all[i - 1])
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetSystemTimes(idle: *mut u64, kernel: *mut u64, user: *mut u64) -> i32;
    }

    /// How much of the processors was busy in the last half of a second, from 0 to 100.
    fn load() -> f64 {
        let now = || {
            let (mut idle, mut kernel, mut user) = (0, 0, 0);
            // SAFETY: writes three numbers; the time of the kernel has the idle one in it.
            unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) };
            (idle, kernel + user)
        };
        let before = now();
        std::thread::sleep(std::time::Duration::from_millis(500));
        let after = now();
        100.0 * (1.0 - (after.0 - before.0) as f64 / (after.1 - before.1).max(1) as f64)
    }

    fn is_native(side: &str) -> bool {
        side == "classic" || side == "themed"
    }

    struct Files {
        programs: PathBuf,
        folder: PathBuf,
    }

    impl Files {
        fn command(&self, side: &str) -> Command {
            let mut c;
            if is_native(side) {
                c = Command::new(self.programs.join("native_controls.exe"));
                let layout = if side == "classic" { "w9x" } else { "w10" };
                c.arg(side).arg(format!("layout={}", self.folder.join(layout).display())).arg(format!("manifest={}", self.folder.join("v6.manifest").display()));
            } else if side == "w9x alone" {
                c = Command::new(self.programs.join("native_w9x.exe"));
                c.arg("w9x");
            } else {
                let mut words: Vec<&str> = side.split(' ').collect();
                let dll = words.iter().position(|w| *w == "dll").map(|at| words.remove(at)).is_some();
                c = Command::new(if dll { self.programs.join("../../dll/examples/native_ours.exe") } else { self.programs.join("native_ours.exe") });
                let rows = format!("rows={ROWS}");
                c.args(words.iter().map(|w| if *w == "rows" { rows.as_str() } else { w }));
            }
            c
        }
    }

    fn run(command: &mut Command) -> String {
        let out = command.output().expect("the program; build all the examples first");
        assert!(out.status.success(), "{command:?}\n{}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8(out.stdout).expect("text")
    }

    fn median(all: &[f64]) -> f64 {
        let mut all = all.to_vec();
        all.sort_by(f64::total_cmp);
        let half = all.len() / 2;
        if all.len() % 2 == 1 { all[half] } else { (all[half - 1] + all[half]) / 2.0 }
    }

    fn spread(all: &[f64]) -> (f64, f64) {
        all.iter().fold((f64::MAX, 0.0), |(a, b), v| (v.min(a), v.max(b)))
    }

    fn short(v: f64) -> String {
        if v >= 1000.0 { format!("{:.2} ms", v / 1000.0) } else { format!("{v:.0} us") }
    }

    fn against(side: &str) -> &'static str {
        if side.starts_with("w9x") || side.contains(" rows") { "classic" } else { "themed" }
    }

    /// Whether a scene of two sides is the same work: the rows of the lists have the same height.
    fn same_work(side: &str, other: &str, scene: &str) -> bool {
        let rows = |side: &str| if side == "classic" || side.starts_with("w9x") || side.contains(" rows") { "w9x" } else if side == "themed" || side.starts_with("w10") { "w10" } else { "own" };
        !["list", "table", "tree"].iter().any(|s| scene.ends_with(s) && scene != "combo list") || rows(side) == rows(other)
    }

    pub fn main() {
        let args: Vec<String> = std::env::args().skip(1).collect();
        let after = |name: &str| args.iter().find_map(|a| a.strip_prefix(name));
        let rounds: usize = after("rounds=").map_or(5, |n| n.parse().expect("a number"));
        let ways: Vec<&str> = if args.iter().any(|a| a == "quick") { vec!["window"] } else { vec!["window", "fence", "memory"] };
        let ways = after("way=").map_or(ways, |w| vec![w]);
        let mut sides: Vec<&str> = args.iter().map(String::as_str).filter(|a| !a.contains('=') && *a != "quick" && *a != "starts").collect();
        if sides.is_empty() {
            sides = SIDES.to_vec();
        }
        let programs = std::env::current_exe().expect("this program").parent().unwrap_or(Path::new(".")).to_owned();
        let files = Files { programs, folder: std::env::temp_dir().join("uui-native") };
        std::fs::create_dir_all(&files.folder).expect("a folder");
        std::fs::write(files.folder.join("v6.manifest"), MANIFEST).expect("the manifest");
        for theme in ["w9x", "w10"] {
            let places = run(Command::new(files.programs.join("native_ours.exe")).args(["layout", theme]));
            std::fs::write(files.folder.join(theme), places).expect("the places");
        }
        if let Some(folder) = after("pictures=") {
            for side in &sides {
                let folder = Path::new(folder).join(side.replace(' ', "-"));
                std::fs::create_dir_all(&folder).expect("a folder");
                println!("== {side}\n{}", run(files.command(side).arg(format!("pictures={}", folder.display())).args(["window", "memory"])));
            }
            return;
        }

        let ways = if args.iter().any(|a| a == "starts") { Vec::new() } else { ways };
        let mut table = Table::new();
        let mut names: Vec<(String, String)> = Vec::new();
        let mut loads = Vec::new();
        for round in 0..if ways.is_empty() { 0 } else { rounds } {
            // the builds of others come and go: a round waits for them a little
            let mut busy = load();
            for _ in 0..after("wait=").map_or(20, |n| n.parse().expect("seconds")) * 2 {
                if busy < 50.0 {
                    break;
                }
                busy = load();
            }
            loads.push(busy);
            // forth and back, so that nobody is always the first
            let mut order = sides.clone();
            if round % 2 == 1 {
                order.reverse();
            }
            for side in order {
                for line in run(files.command(side).args(&ways)).lines() {
                    let cells: Vec<&str> = line.split('\t').collect();
                    let (way, name) = (cells[0].to_owned(), cells[1].to_owned());
                    if !names.contains(&(way.clone(), name.clone())) {
                        names.push((way.clone(), name.clone()));
                    }
                    let numbers = cells[2..].iter().map(|c| c.split('+').map(|n| n.parse::<f64>().unwrap_or(f64::NAN)).sum()).collect();
                    table.entry((side.to_owned(), way, name)).or_default().push(numbers);
                }
            }
        }
        if !ways.is_empty() {
            println!("processors busy with other programs before each round, in 100: {:.0} ({:.0} to {:.0})", median(&loads), spread(&loads).0, spread(&loads).1);
        }
        for way in &ways {
            println!("\n## {way}: microseconds, median of {rounds} rounds (lowest to highest), median of the 10th percentiles, processor time; pixels that changed, those that came later, those asked to be painted");
            for (_, name) in names.iter().filter(|n| n.0 == *way) {
                println!("\n{name}");
                for side in &sides {
                    let Some(all) = table.get(&((*side).to_owned(), (*way).to_owned(), name.clone())) else { continue };
                    let column = |i: usize| all.iter().map(|r| r[i]).collect::<Vec<f64>>();
                    let wall = column(0);
                    let mut ratio = String::new();
                    for other in [against(side), "w9x"] {
                        let base = table.get(&(other.to_owned(), (*way).to_owned(), name.clone()));
                        let Some(base) = base.filter(|_| !is_native(side) && *side != other && same_work(side, other, name)) else { continue };
                        // the best of all, that other programs disturbed the least
                        let best = spread(&column(1)).0 / base.iter().map(|r| r[1]).fold(f64::MAX, f64::min);
                        let base: Vec<f64> = base.iter().map(|r| r[0]).collect();
                        if two_groups(&wall) || two_groups(&base) {
                            ratio += &format!("  two speeds, no ratio to {other} (of the best {best:.2})");
                            continue;
                        }
                        let r: Vec<f64> = wall.iter().zip(&base).map(|(a, b)| a / b).collect();
                        ratio += &format!("  {:.2} x {other} ({:.2} to {:.2}, of the best {best:.2})", median(&r), spread(&r).0, spread(&r).1);
                    }
                    let (low, high) = spread(&wall);
                    println!("  {side:20} {:>9.1} ({low:.1} to {high:.1}) p10 {:.1} cpu {:.1}  px {}{ratio}", median(&wall), median(&column(1)), median(&column(2)), [3, 4, 5].map(|i| median(&column(i)).to_string().replace("NaN", "-")).join(" "));
                }
            }
        }

        if !ways.is_empty() && ways.len() < 3 {
            return;
        }
        println!("\n## start: from the start of the process to the first picture of the form");
        let mut order = sides.clone();
        order.push("w9x alone");
        let mut starts: BTreeMap<&str, Vec<Vec<f64>>> = BTreeMap::new();
        for round in 0..rounds * 4 + 1 {
            for side in &order {
                let line = run(files.command(side).arg("start"));
                // the first of all reads the files
                if round > 0 {
                    starts.entry(side).or_default().push(line.trim().split('\t').skip(1).map(|n| n.parse().expect("a number")).collect());
                }
            }
        }
        for side in &order {
            let all = &starts[side];
            let column = |i: usize| all.iter().map(|r| r[i]).collect::<Vec<f64>>();
            let (low, high) = spread(&column(0));
            let file = files.command(side).get_program().to_owned();
            let size = std::fs::metadata(file).map_or(0, |m| m.len()) / 1024;
            println!("  {side:20} {:>9} ({} to {})  private {} KB, working set {} KB, GDI {}, USER {}, file {size} KB", short(median(&column(0)) * 1000.0), short(low * 1000.0), short(high * 1000.0), median(&column(1)), median(&column(2)), median(&column(3)), median(&column(4)));
        }
    }
}

#[cfg(windows)]
fn main() {
    driver::main();
}

#[cfg(not(windows))]
fn main() {}
