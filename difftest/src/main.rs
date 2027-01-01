//! Runs Raydium's real curve code on edge cases and pseudo-random inputs, printing
//! `fn amount x y trade creator protocol fund onInput result` for the Lean model to check.
use raydium_cp_swap::curve::{CurveCalculator, RoundDirection};
use std::io::Write;
use std::panic::catch_unwind;

struct Rng(u64);
impl Rng {
    fn raw(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn next(&mut self) -> u64 {
        const EDGE: [u64; 6] = [0, 1, 2, 100, u64::MAX - 1, u64::MAX];
        match self.raw() % 12 {
            0 => EDGE[(self.raw() % 6) as usize],
            _ => {
                let s = self.raw() % 64;
                self.raw() >> s
            }
        }
    }
    fn rate(&mut self) -> u64 {
        const EDGE: [u64; 5] = [0, 1, 2500, 999_999, 1_000_000];
        match self.raw() % 3 {
            0 => EDGE[(self.raw() % 5) as usize],
            1 => self.raw() % 1_000_001,
            _ => self.raw() % 20_000,
        }
    }
}
fn s<T: ToString>(o: Option<T>) -> String {
    o.map_or("none".into(), |v| v.to_string())
}

fn main() {
    std::panic::set_hook(Box::new(|_| {})); // a Rust panic aborts the transaction: "none"
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for seed in [11400714819323198485, 88172645463325252, 7] {
        let mut r = Rng(seed);
        for _ in 0..60_000 {
            let (a, x, y) = (r.next(), r.next(), r.next());
            // swap sizes near the pool's size, so that many swaps succeed
            let a = if r.raw() % 2 == 0 { a } else { a % y.max(1) };
            let (t, c, p, f, b) = (r.rate(), r.rate(), r.rate(), r.rate(), r.raw() % 2 == 0);
            let (ua, ux, uy) = (a as u128, x as u128, y as u128);
            for name in ["in", "out"] {
                let res = catch_unwind(|| {
                    if name == "in" {
                        CurveCalculator::swap_base_input(ua, ux, uy, t, c, p, f, b)
                    } else {
                        CurveCalculator::swap_base_output(ua, ux, uy, t, c, p, f, b)
                    }
                })
                .ok()
                .flatten()
                .map(|v| {
                    format!(
                        "{},{},{},{},{},{},{},{}",
                        v.new_input_vault_amount,
                        v.new_output_vault_amount,
                        v.input_amount,
                        v.output_amount,
                        v.trade_fee,
                        v.protocol_fee,
                        v.fund_fee,
                        v.creator_fee
                    )
                });
                writeln!(
                    out,
                    "{name} {a} {x} {y} {t} {c} {p} {f} {} {}",
                    b as u8,
                    s(res)
                )
                .unwrap();
            }
            for (name, d) in [
                ("floor", RoundDirection::Floor),
                ("ceil", RoundDirection::Ceiling),
            ] {
                let res = catch_unwind(|| {
                    CurveCalculator::lp_tokens_to_trading_tokens(ua, ux, uy, uy, d)
                })
                .ok()
                .flatten();
                writeln!(
                    out,
                    "{name} {a} {x} {y} 0 0 0 0 0 {}",
                    s(res.map(|v| {
                        assert_eq!(v.token_0_amount, v.token_1_amount);
                        v.token_0_amount
                    }))
                )
                .unwrap();
            }
        }
    }
}
