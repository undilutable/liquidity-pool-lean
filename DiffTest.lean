import LiquidityPool
open LiquidityPool

/-! Reads the lines printed by the real Rust code (`difftest/`) and checks that the Lean
model gives the same answers. -/

def model (fn : String) (a x y : Nat) (r : Rates) : String :=
  let s := fun (o : Option Nat) => match o with | none => "none" | some v => toString v
  let w := fun (o : Option Swap) => match o with
    | none => "none"
    | some v => s!"{v.inVault},{v.outVault},{v.input},{v.output},{v.trade},{v.protocol},{v.fund},{v.creator}"
  match fn with
  | "in" => w (swapBaseInput a x y r)
  | "out" => w (swapBaseOutput a x y r)
  | "floor" => s (lpFloor a x y)
  | "ceil" => s (lpCeil a x y)
  | _ => "?"

partial def loop (h : IO.FS.Stream) (n somes bad : Nat) : IO (Nat × Nat × Nat) := do
  let line ← h.getLine
  if line.isEmpty then return (n, somes, bad)
  match line.trimAscii.toString.splitOn " " with
  | [fn, a, x, y, t, c, p, f, b, res] =>
    let m := model fn a.toNat! x.toNat! y.toNat! ⟨t.toNat!, c.toNat!, p.toNat!, f.toNat!, b == "1"⟩
    let ok := m == res
    if !ok && bad < 8 then IO.println s!"MISMATCH lean={m} rust={line}"
    loop h (n + 1) (somes + if res == "none" then 0 else 1) (bad + if ok then 0 else 1)
  | _ => throw <| .userError s!"bad line: {line}"

def main : IO Unit := do
  let (n, somes, bad) ← loop (← IO.getStdin) 0 0 0
  IO.println s!"{n} cases, {somes} with a value, {bad} mismatches"
  if n == 0 || bad != 0 then throw <| .userError "the model and the Rust code differ"
