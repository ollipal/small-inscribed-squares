# The size of inscribed squares in quasicircles

A conjecture, the evidence for it, and the program that checks the evidence.
The note is [paper/quasicircles.pdf](paper/quasicircles.pdf).

> **Conjecture.** For every quasicircle, the largest inscribed square has side at least
> √2 · ρ / T, where ρ is the inradius and T the three-point (bounded-turning) constant
> (T = 1 for a circle). Equality holds for the circle.

It is **not proved**. It follows from work of Asano and Ike that every quasicircle has an
inscribed square ([arXiv:2412.21057](https://arxiv.org/abs/2412.21057),
[arXiv:2609.11598](https://arxiv.org/abs/2609.11598)); the conjecture is about how large it
must be. Like everything in this repository it was produced by guiding coding agents and has
not been read by a mathematician.

In terms of one number: the product S · T / ρ should never be below √2 = 1.4142. The
smallest value reached by any search for a counterexample is 1.4172.

## How it relates to the trapped-ball conjecture

This repository already contains one conjecture about the size of inscribed squares, the
trapped ball ([../paper/conjecture.pdf](../paper/conjecture.pdf)). The two are different
statements, and neither implies the other.

| | Trapped ball | This one |
|---|---|---|
| Statement | S ≥ √2 · r* | S ≥ √2 · ρ / T |
| Yardstick | r*, the radius of the largest ball that can still roll everywhere: an absolute length, set by the narrowest doorway | ρ / T: the inradius divided by a ratio that measures the worst narrow place relative to what lies behind it |
| Sees | doorways of the inside | doorways, thin walls and sharp corners alike |
| Applies to | every simple polygon | every quasicircle (which includes every simple polygon) |
| Strong where | the shape has one scale of doorway | the shape has detail at many scales |
| Says nothing when | there are doorways at every scale, because then r* = 0 | the ratio T is infinite (cusps, slow spirals) |
| Numbers behind it | in its table, squares and r* exact and the inradius enclosed (recomputed with the checker here; see `results/trapped/`); searches in floating point | every number attached to a polygon proved: exact, or enclosed in an interval; searches in floating point |

**Which bound is larger depends on the shape.**

- On the 38 polygons collected here, which have one or two scales of detail, the
  trapped-ball bound is the larger of the two in 36 cases. On a shape with no doorway at all
  it is √2 · ρ, and the bound here can only be smaller because T ≥ 1.
- On polygons approximating a fractal it is the other way round, and the gap widens with
  every level. For the first Koch-type family:

  | Level | Sides | Largest square | Trapped-ball bound √2 · r* | Bound here √2 · ρ / T |
  |---:|---:|---:|---:|---:|
  | 1 | 12 | 5.886 | 4.433 | 3.288 |
  | 2 | 48 | 6.924 | 1.434 | 3.135 |
  | 3 | 192 | 7.073 | 0.402 | 3.077 |

  The neck of the smallest bump counts as a doorway, so r* shrinks by about 3.5 at each
  level while ρ / T stays put. For the limit curve the trapped-ball bound is zero.

That is why there are two. The trapped ball is the sharper statement for ordinary polygons.
This one is weaker there, but it is the one that still says something about a curve that is
rough at every scale.

**What neither does.** Neither bears on the inscribed square problem itself. For quasicircles
the existence of a square is already known (Asano and Ike), and the curves for which the
problem is open are exactly those where both yardsticks give nothing.

## What is here

| Path | Contents |
|---|---|
| `paper/` | The note: source, figures and PDF |
| `src/exact.rs`, `src/bin/exact.rs` | The exact checker (Rust) |
| `src/bin/fractal.rs` | Generator of the Koch-type polygons |
| `data/polygons.txt`, `data/fractal.txt` | Every polygon used in the note, one per line |
| `results/proved/`, `results/fractal/` | One report per polygon; every interval in the note is copied from these. The three `*.doorways.txt` files give r* for the comparison table above |
| `proved.sh`, `fractal.sh` | Regenerate the reports |

## Run it

Needs Rust (`cargo`).

```sh
cargo build --release
target/release/exact --selftest
./proved.sh          # a few minutes
./fractal.sh         # about 15 minutes on 16 cores
target/release/exact "0,0;4,0;4,3;0,3" --turning      # your own polygon
```

## What the checker proves, and how

For a polygon with rational vertices:

- **Inscribed squares.** A square is p, p + v, p + v + Rv, p + Rv (R a quarter turn). For a
  choice of four edges, "corner j is on the line of edge j" is one linear equation in (p, v).
  Each of the n⁴ systems is solved in integer arithmetic; a solution is kept if every corner
  lies on its edge. Systems that leave a sliding family of squares (this needs parallel
  edges) are counted and reported, never dropped; when that count is not zero the list is
  not certified complete and the largest side is a lower bound.
- **Inradius ρ.** Enclosed in an interval: a lower bound from an explicit point, an upper
  bound from a covering by squares on each of which the distance to the boundary is bounded
  (it is 1-Lipschitz). Rational arithmetic, with rational bounds for square roots.
- **Three-point constant T** (printed as `K` in the reports; it is not the dilatation K of a
  K-quasicircle). Two boundary points a, b cut the curve into two arcs; take the largest
  distance from a over each arc, the smaller of the two, divided by |a − b|; T is the
  supremum. This is the best constant in Ahlfors' three-point condition, in a normalisation
  that gives 1 for a circle. Enclosed the same way: a lower bound from an explicit pair, an upper bound by
  branch and bound over pairs of edges (neighbouring edges are handled in closed form).

Floating-point numbers are used only to guess where to look and in which order; no
floating-point comparison decides anything.

## Not here

The search programs that proposed the polygons. They are floating point, exploratory, and
not needed to check any number in the note.
