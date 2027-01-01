# Liquidity pool: nobody can drain your share

A Lean 4 proof about [Raydium CP-Swap](https://github.com/raydium-io/raydium-cp-swap), a pool
of two tokens that people trade against. No `sorry`.
[The short version, with a pool to play with](https://undilutable.com/liquidity-pool).

## The theorems

Both in [`LiquidityPool.lean`](LiquidityPool.lean), for any run of trades, deposits and
withdrawals by anyone:

- `liquidity_never_falls`: the liquidity behind each share, `√(x·y) / supply`, never falls.
- `share_is_safe`: if the price is back where you joined, your share pays out at least as much
  of both tokens.

Raydium cancels any trade that would lower `x·y`. The model leaves that check out, and the
proof still holds.

## What it does not say

- **You can still lose money.** If the price moves and stays there, you can end up with less
  than if you had just held the tokens ("impermanent loss"). The file has a worked example.
- **Raydium's two cuts must not exceed the trade fee.** `update_amm_config` enforces this.
  `create_amm_config`, which only Raydium's admin can call, does not, so it is an assumption.
- **Token-2022 fees are assumed to be exact**: the amount that arrives is what the program
  worked out.
- **The instruction handlers are a hand-written model.** The token programs, accounts and
  signers are not modelled.
- **Source, not bytecode.** Modelled on commit `4de1349`. Nothing here is linked to the
  deployed program.

## Verify it yourself

This needs only [Lean](https://lean-lang.org/install/) 4.36.0. No Mathlib.

```sh
git clone https://github.com/undilutable/liquidity-pool-lean
cd liquidity-pool-lean
lake build LiquidityPool
```

The build fails if a theorem above uses `sorry` or an axiom beyond Lean's standard ones. Lean
can't tell you whether the model matches the program. For that, read `Pool`, `Op` and
`Pool.step` against Raydium's `curve/` and `instructions/`.

To also compare the model with Raydium's real curve code, install [Rust](https://rustup.rs) and
run `./check.sh`. It should end with `720000 cases` and `0 mismatches`. That is testing, not proof.

## Prior work

Others proved single steps in Lean first:
[Lean Directory](https://github.com/kaylum54/lean-directory/tree/main/docs/case-studies/raydium-cp-swap)
and [Solizardking](https://github.com/Solizardking/raydium-cp-swap/tree/504267500d408794a6a35c19ac541305a3d27ea7/lean-amm).
Ours joins the steps into any run, with the fees. It is independent of Raydium, and not an audit.
