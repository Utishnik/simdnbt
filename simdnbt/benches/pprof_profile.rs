// Profiling harness: runs a simdnbt workload under pprof sampling and dumps
// raw stacks (count \t leaf;...;root), for LLVM vs Forge comparison.
//
// Env:
//   PPROF_CASE   which workload to run (required)
//   PPROF_SECS   duration in seconds (default 4.0)
//   PPROF_OUT    output file path (default /tmp/pprof-stacks.txt)
//   PPROF_HZ     sampling frequency (default 1000)

use std::collections::HashMap;
use std::env;
use std::fs::File;
use std::hint::black_box;
use std::io::{Cursor, Read, Write};
use std::time::{Duration, Instant};

use flate2::read::GzDecoder;
use pprof::ProfilerGuardBuilder;

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn load(name: &str) -> Vec<u8> {
    let mut contents = Vec::new();
    File::open(format!("tests/{name}"))
        .unwrap()
        .read_to_end(&mut contents)
        .unwrap();
    let mut src = &contents[..];
    let mut decoder = GzDecoder::new(&mut src);
    let mut decoded = Vec::new();
    if decoder.read_to_end(&mut decoded).is_ok() {
        decoded
    } else {
        contents
    }
}

const LONG: &[u8] = b"asgwjiebrtiowuubrtiowerthb8qwertyuwerpotihnqwiortuhbweinoqwner9opiquwehuiowrtjbwerioltubnwrioutunqweol;rkinqweuiorbqweruiqvbwefP;WOEJ  Q0OEPWRIYGYUIEDRYASZTFHGC Ijkbuiljfn qwilrtb qsokjladfnqiowugrtbquiowerbq   we;roiqwerghqwioerhd5rtea456etrsdyutrioutyopuipjklhkjfgghjdffghasdgxvncm,bn,.bnioug78yufvukyhfyutdyf";

fn run_case(case: &str, deadline: Instant) {
    match case {
        "borrow_decode_hypixel" => {
            let data = load("hypixel.nbt");
            let mut stream = Cursor::new(&data[..]);
            while Instant::now() < deadline {
                for _ in 0..16 {
                    black_box(simdnbt::borrow::read(&mut stream).unwrap());
                    stream.set_position(0);
                }
            }
        }
        "borrow_decode_level" => {
            let data = load("level.dat");
            let mut stream = Cursor::new(&data[..]);
            while Instant::now() < deadline {
                for _ in 0..16 {
                    black_box(simdnbt::borrow::read(&mut stream).unwrap());
                    stream.set_position(0);
                }
            }
        }
        "borrow_decode_complex" => {
            let data = load("complex_player.dat");
            let mut stream = Cursor::new(&data[..]);
            while Instant::now() < deadline {
                for _ in 0..16 {
                    black_box(simdnbt::borrow::read(&mut stream).unwrap());
                    stream.set_position(0);
                }
            }
        }
        "owned_decode_complex" => {
            let data = load("complex_player.dat");
            let mut stream = Cursor::new(&data[..]);
            while Instant::now() < deadline {
                for _ in 0..16 {
                    black_box(simdnbt::owned::read(&mut stream).unwrap());
                    stream.set_position(0);
                }
            }
        }
        "owned_decode_level" => {
            let data = load("level.dat");
            let mut stream = Cursor::new(&data[..]);
            while Instant::now() < deadline {
                for _ in 0..16 {
                    black_box(simdnbt::owned::read(&mut stream).unwrap());
                    stream.set_position(0);
                }
            }
        }
        "owned_decode_bigtest" => {
            let data = load("bigtest.nbt");
            let mut stream = Cursor::new(&data[..]);
            while Instant::now() < deadline {
                for _ in 0..64 {
                    black_box(simdnbt::owned::read(&mut stream).unwrap());
                    stream.set_position(0);
                }
            }
        }
        "owned_encode_bigtest" => {
            let data = load("bigtest.nbt");
            let mut stream = Cursor::new(&data[..]);
            let nbt = simdnbt::owned::read(&mut stream).unwrap().unwrap();
            while Instant::now() < deadline {
                for _ in 0..64 {
                    let mut out = Vec::new();
                    nbt.write(&mut out);
                    black_box(out);
                }
            }
        }
        "owned_encode_complex" => {
            let data = load("complex_player.dat");
            let mut stream = Cursor::new(&data[..]);
            let nbt = simdnbt::owned::read(&mut stream).unwrap().unwrap();
            while Instant::now() < deadline {
                for _ in 0..32 {
                    let mut out = Vec::new();
                    nbt.write(&mut out);
                    black_box(out);
                }
            }
        }
        "owned_encode_level" => {
            let data = load("level.dat");
            let mut stream = Cursor::new(&data[..]);
            let nbt = simdnbt::owned::read(&mut stream).unwrap().unwrap();
            while Instant::now() < deadline {
                for _ in 0..32 {
                    let mut out = Vec::new();
                    nbt.write(&mut out);
                    black_box(out);
                }
            }
        }
        "mutf8_to_str" => {
            let input = simdnbt::Mutf8Str::from_slice(LONG);
            while Instant::now() < deadline {
                for _ in 0..65536 {
                    let inp = black_box(input);
                    black_box(inp.to_str());
                }
            }
        }
        "mutf8_to_string_long" => {
            let input = simdnbt::Mutf8Str::from_slice(LONG);
            while Instant::now() < deadline {
                for _ in 0..65536 {
                    let inp = black_box(input);
                    black_box(inp.to_string());
                }
            }
        }
        "mutf8_to_owned" => {
            let input = simdnbt::Mutf8Str::from_slice(LONG);
            while Instant::now() < deadline {
                for _ in 0..65536 {
                    let inp = black_box(input);
                    black_box(inp.to_owned());
                }
            }
        }
        other => panic!("unknown case: {other}"),
    }
}

fn main() {
    let case = env::var("PPROF_CASE").expect("PPROF_CASE required");
    let secs: f64 = env::var("PPROF_SECS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(4.0);
    let out_path = env::var("PPROF_OUT").unwrap_or_else(|_| "/tmp/pprof-stacks.txt".to_string());
    let hz: i32 = env::var("PPROF_HZ")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1000);

    // warm up
    run_case(&case, Instant::now() + Duration::from_millis(300));

    let guard = ProfilerGuardBuilder::default()
        .frequency(hz)
        .blocklist(&["libc", "libgcc", "pthread", "vdso"])
        .build()
        .unwrap();

    let start = Instant::now();
    run_case(&case, start + Duration::from_secs_f64(secs));
    let elapsed = start.elapsed().as_secs_f64();
    let report = guard.report().build().unwrap();

    let mut stacks: Vec<(i64, Vec<String>)> = report
        .data
        .iter()
        .map(|(frames, count)| {
            let mut first_symbol = true;
            let names: Vec<String> = frames
                .frames
                .iter()
                .map(|syms| {
                    syms.iter()
                        .map(|s| {
                            let n = s.name();
                            if first_symbol {
                                first_symbol = false;
                                let f = s.filename();
                                let base = f.rsplit(['/', '\\']).next().unwrap_or(&f);
                                format!("{n}@{base}:{}", s.lineno())
                            } else {
                                n
                            }
                        })
                        .collect::<Vec<_>>()
                        .join(" | ")
                })
                .collect();
            (*count as i64, names)
        })
        .collect();
    stacks.sort_by(|a, b| b.0.cmp(&a.0));

    let mut out = File::create(&out_path).unwrap();
    let total: i64 = stacks.iter().map(|(c, _)| *c).sum();
    writeln!(out, "# case={case} secs={elapsed:.3} total_samples={total} hz={hz}").unwrap();
    for (count, names) in &stacks {
        writeln!(out, "{count}\t{}", names.join(";")).unwrap();
    }

    let mut self_counts: HashMap<String, i64> = HashMap::new();
    for (count, names) in &stacks {
        let leaf = names.first().cloned().unwrap_or_else(|| "<empty>".into());
        *self_counts.entry(leaf).or_default() += *count;
    }
    let mut v: Vec<_> = self_counts.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1));
    println!("# {case}: {total} samples in {elapsed:.2}s");
    for (name, c) in v.iter().take(10) {
        println!("  {:6.2}%  {}", 100.0 * *c as f64 / total.max(1) as f64, name);
    }
}
