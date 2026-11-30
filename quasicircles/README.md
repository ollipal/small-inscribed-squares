# The size of inscribed squares in quasicircles

A conjecture, the evidence for it, and the program that checks the evidence.
The note is [paper/quasicircles.pdf](paper/quasicircles.pdf).

> **Conjecture.** For every quasicircle, the largest inscribed square has side at least
> √2 · ρ / T, where ρ is the inradius and T the three-point (bounded-turning) constant
> (T = 1 for a circle). Equality holds for the circle.

It is **not proved**. Asano and Ike have shown that every quasicircle has an inscribed
square ([arXiv:2412.21057](https://arxiv.org/abs/2412.21057),
[arXiv:2609.11598](https://arxiv.org/abs/2609.11598)); the conjecture is about how large it
must be. Like everything in this repository it was produced by guiding coding agents and has
not been read by a mathematician.

## What is here

| Path | Contents |
|---|---|
| `paper/` | The note: source, figures and PDF |
| `src/exact.rs`, `src/bin/exact.rs` | The exact checker (Rust) |
| `src/bin/fractal.rs` | Generator of the Koch-type polygons |
| `data/polygons.txt`, `data/fractal.txt` | Every polygon used in the note, one per line |
| `results/proved/`, `results/fractal/` | One report per polygon; every interval in the note is copied from these |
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
