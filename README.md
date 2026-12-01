# Inscribed squares: how large must they be?

[![DOI](https://zenodo.org/badge/DOI/10.5281/zenodo.24729879.svg)](https://doi.org/10.5281/zenodo.24729879)

> **Follow-up:** [*A gap conjecture for inscribed squares*](https://github.com/ollipal/a-gap-conjecture-for-inscribed-squares)
> replaces the inradius by the *gap* of the curve, proposes a conjecture that would imply the
> inscribed square problem, and contains the results of this repository.

Draw any closed loop that does not cross itself. Can you always find four points
on it that form a square? This is an open problem. The question was asked in 1911 and is
settled for smooth loops and for polygons, but not for arbitrary ones.

This repository contains two results and two conjectures about how *large* such
a square has to be. The results are proved by exact computations that you can
run yourself:

1. **A large disc inside does not force a large square.** A polygon can contain
   an arbitrarily large disc while its largest inscribed square stays exactly
   the same, of side about 40.7. This disproves an old folklore conjecture, the
   *big peg conjecture*. → [paper/paper.pdf](paper/paper.pdf)
2. **Matschke's ring theorem cannot be widened at all.** His theorem guarantees a
   square of a definite size for loops in a ring whose outer circle is at most
   1 + √2 times the inner one, and he left open what happens in wider rings. The
   guarantee fails for *every* wider ring.
   → [paper/annulus.pdf](paper/annulus.pdf)
3. **Two conjectures on what the size of the square does depend on.** Neither is
   proved; we found no counterexample to either.
   → [paper/conjecture.pdf](paper/conjecture.pdf)
   - **The narrowest doorway.** Every polygon has an inscribed square at least
     √2 times as wide as the largest disc that can still be moved everywhere
     inside it.
   - **How far the curve is from a circle.** For curves that are rough at every
     scale, where the first conjecture says nothing: the largest inscribed
     square is at least √2 times the inradius divided by a standard constant
     that equals 1 for a circle.

> **A note on where this comes from.** I am a software developer with an
> interest in mathematics, not a mathematician. These results were obtained by
> guiding coding agents, and I have verified them as far as I am able with the
> programs in this repository. The polygons were also checked with independent
> programs by B. J. Schulz, which agree on every one tested. The proof of the
> second result for *every* wider ring is a short lemma plus one exact
> computation by the program in `ringarc/`. No mathematician has reviewed any
> of this, and it may contain mistakes.
>
> I am making it public because it appears to rule out two approaches, so that
> others need not spend time or computing resources rediscovering that. If you
> find an error, please open an issue.

What follows is a summary of the three papers in plain language.

## Why the size of the square matters

Any loop can be approximated by polygons, and every polygon has an inscribed
square. So the general problem would be solved if those squares could not shrink
to a point as the polygons approach the loop. A natural hope is that a polygon
containing a large disc must also have a large inscribed square. This is an old
folklore conjecture. Richard Schwartz's 2022 survey records it as the *big peg
conjecture*:

> There is some ε₀ > 0 such that every polygon containing a disc of radius 1 has
> an inscribed square of side at least ε₀.

## Result 1: the big peg conjecture is false

Take three large rooms around a small hub. Let the rooms grow and leave the hub
alone.

![The hub polygon at three sizes, and a close-up of its hub at each](figures/hub16.svg)

Each corner of this 16-sided polygon is `m × (a fixed point) + (a fixed offset)`;
the numbers are in [data/hub16.txt](data/hub16.txt). For every whole number `m`
from 135 up:

- it contains a disc of radius `2m` (the blue one drawn is the largest in its room; the
  three drawings on top are at one scale, so it doubles from one to the next);
- its largest inscribed square (red, in the close-ups below) is **the same square for
  every `m`**.
  Its corners lie on three walls of the hub that do not depend on `m`, and its side is exactly
  √3988088116 / 1551 = 40.7165…
- there are six other inscribed squares, all smaller.

So the disc can be arbitrarily large while the largest square does not change at
all. No ε₀ works.

**Why it works.** Close the doorway of any one room with a straight wall. That
room then has only squares of the size of the room, and each of them has a
corner on the added wall (dashed, left). Without the wall that corner is no
longer on the polygon (right: each dot is the corner of a dashed square that lay
on the added wall).

![Squares that would exist with the doorways closed](figures/doorways.svg)

A single room is not enough. If such a square is moved with three corners on the
walls, its fourth corner leaves through the doorway; if the outside of the
polygon lies beyond, the corner must cross the outline, and that gives a new
inscribed square. With a second room behind the doorway the corner passes from
interior to interior. Three rooms around one hub arrange this for every room at
once.

This does not settle the original problem: every one of these polygons has an
inscribed square. It rules out one proposed route to a proof.

## Result 2: Matschke's ring theorem cannot be widened at all

Benjamin Matschke proved a case in which a large square *is* guaranteed. Take a ring
between two circles, the outer one at most 1 + √2 ≈ 2.414 times the inner. Every
loop that stays in the ring and goes once round the hole has an inscribed square
of side at least √2 times the inner radius. He remarked that for any wider ring
the question is open.

It fails for every wider ring. Whatever outer radius you choose above 1 + √2,
however close to it, there is a loop in that ring, going once round the hole,
whose inscribed squares are all smaller than √2. So 1 + √2 is not an artefact
of his proof; it is the exact boundary.

![The loop: 25 straight sides and four circular arcs](figures/arcs.svg)

**The loop.** 25 straight sides and four circular arcs. The two blue arcs lie on
the inner circle. The two red arcs lie on the outer circle of the chosen ring, as long as that ring is at most
2.4142136 times as wide as its hole; for every wider ring the loop built for 2.4142136 is used
unchanged, since it fits inside. The grey dashed circle is Matschke's limit, 1 + √2.

**Why it works.** The number 1 + √2 comes from an elementary fact:

> If two neighbouring corners of a square lie on a circle of radius 1, the other
> two corners are at most 1 + √2 from its centre.

The violet dashed square is the extreme case: two corners on the blue arcs, the
other two exactly at 1 + √2. In Matschke's ring such a square can be inscribed,
and his proof uses squares of this kind. Once the red arcs are moved out, by any
amount, a square with two neighbouring corners on the blue arcs can no longer
reach them.

That rules out the squares with two neighbouring corners on the blue arcs and
another on a red arc. For all other squares, a program covers every possible pair
of neighbouring corners by about 40,000 small cells and shows, in exact
fractions, that none of them belongs to a square of side √2 or more. One run
settles every ring width between 1 + √2 and 2.4142136 at once; the loop for
2.4142136 fits in every wider ring too.

The paper also has a version with straight sides only: polygons that work for
every ring from 1 + √2 + 0.00002 upwards, each checked by listing all of its
inscribed squares exactly.

## A conjecture: what does control the size

This part is a conjecture, not a result. It is the first of two conjectures in the
third paper, [paper/conjecture.pdf](paper/conjecture.pdf): "The size of inscribed
squares in polygons and quasicircles: two conjectures".

Result 1 shows that the largest disc inside a shape gives no information about
its inscribed squares. What does? Consider a disc placed inside the shape. A
small disc can be moved to any part of it. A larger one may be confined to one
room, because the doorway is too narrow for it to pass. Let r* be the radius of
the largest disc that can still be moved between any two places where it fits.
For a shape with no doorway, r* is the radius of the largest disc that fits.

<img src="figures/trapped_levels.svg" width="820" alt="Where the centre of a disc can be, for a large disc, for the disc of radius r*, and for a very small disc">

Green: the possible positions of the centre of the disc. For a large disc (left)
they form two separate regions, and the disc cannot be moved from one to the
other. As the disc shrinks the regions grow, and at radius r* (middle) they meet
in the corridor. For every smaller disc, down to radius zero (right), there is a
single region.

<img src="figures/trapped_paper.svg" width="760" alt="Two rooms and a corridor: the largest discs that fit, the largest disc that is not confined to a room, the largest inscribed square, and the smallest one">

The same polygon with the quantities the conjecture compares. Blue dashed: the
largest discs that fit in each room. Orange: the largest disc that is not
confined to a room, radius r* = 0.34. Large red square: the largest inscribed square, side 2.58.
Small red square: the smallest one, which sits at the narrow place.

```
Conjecture. Every simple polygon has an inscribed square
            of side at least √2 · r*.
```

√2 is the value for a circle. Stated the other way round: the only way to make all
the inscribed squares of a polygon small is to give it a narrow doorway.

- It holds for every polygon we examined. That includes the three-room polygons of
  Result 1, where the disc is confined by the narrow doorways, and every earlier
  example known to us whose squares are small compared with the largest disc
  inside.
- Computer searches for a counterexample examined more than seven million
  polygons. The smallest ratio they reached was 1.41422, against √2 = 1.41421…

It is not proved, and an unsuccessful search for a counterexample is not a proof. As far as we
know the statement is new.

```
python3 trapped_ball.py      # the table in that paper, in floating point, ~15 s
```

The table in the paper itself is exact: it was recomputed with the program in
[quasicircles/](quasicircles/), which found the floating-point inradius too small by up
to half a percent in five rows. The numbers the conjecture depends on did not change.

**Why "polygon" and not "every curve".** The quantity r* is defined for any closed
curve, so one can ask the same of every curve with r* above zero. That is a much
stronger question, and the paper only poses it: such a curve can still be very
irregular (thin slits, tapering spirals), and for such curves it is not known that an
inscribed square exists at all. We tested polygons, so the conjecture is stated for
polygons.

## A second conjecture: curves that are rough at every scale

Also a conjecture, not a result. It is in the same paper,
[paper/conjecture.pdf](paper/conjecture.pdf). The program that checks both conjectures
exactly is in its own directory, [quasicircles/](quasicircles/).

The first conjecture measures the narrowest doorway as a length. A shape with
doorways at every scale, such as a snowflake curve with ever smaller bumps, has no
narrowest one: r* is zero and the first conjecture says nothing. Such a shape can
still have bounded *proportion*: behind a gap of width w there is a part of the
curve of size at most T · w, at every scale. Curves with a finite T are called quasicircles. A circle has T = 1, and
every polygon has some finite T.

```
Conjecture. Every quasicircle has an inscribed square
            of side at least √2 · ρ / T,
            where ρ is the radius of the largest disc that fits inside.
```

<img src="figures/koch.svg" width="760" alt="A snowflake-type polygon with its largest disc, its largest inscribed square, and the pair of points that gives T">

A snowflake-type polygon with 192 sides. Green: the largest disc that fits, of
radius ρ = 3.15. Red: the largest inscribed square, side 7.07. On the right, the
small frame enlarged: the two points for which the distance between them is
smallest compared with how far the curve goes from the first of them on the way
to the other. That ratio, reach ÷ gap, is T; here it is about 1.44, so the
conjecture gives a square of side at least 3.07.

**Why "quasicircle" and not "every curve".** Here there is no stronger version to
pose. A closed curve has a finite T exactly when it is a quasicircle, and for every
other curve the bound √2 · ρ / T is zero. So the statement already covers every curve
for which it says anything.

How the two conjectures compare:

- **They are different statements and neither implies the other.**
- **For polygons with one scale of doorway the first is the stronger.** On the 38
  polygons collected here it gives the larger bound in 36 cases.
- **For fractal-like polygons the second is the stronger**, and the first becomes
  weak. On a snowflake-type polygon with 192 sides the largest square has side 7.07;
  the first conjecture gives 0.40, the second 3.07.
- **That a quasicircle has an inscribed square at all is not our result.** It follows
  from work of T. Asano and Y. Ike (preprints, 2024–2026). The conjecture concerns
  only its size.
- **Neither conjecture bears on the original problem.** The curves for which that is
  still open are those for which both quantities give no information.

It holds for every polygon we examined, and here every number is proved: the squares
are exact, and ρ and T are enclosed in intervals by exact arithmetic. In searches for
a counterexample the smallest value of the product (square × T ÷ ρ) was 1.4172; the
conjecture says it cannot be below √2 = 1.4142. It is not proved, and as far as we
know it is new.

```sh
cd quasicircles && cargo build --release      # needs Rust
target/release/exact --selftest
./proved.sh                                   # the main table of the paper, a few minutes
```

## How the squares are found

A square is fixed by one corner `p` and one side `v`: four numbers. Pick four
sides of the polygon and ask that each corner of the square lie on the line
through one of them. That is four linear equations in four unknowns, so there is
at most one candidate. Keep it if its corners land on the sides themselves.

Trying every choice of four sides finds every inscribed square. With fractions
instead of decimals nothing is rounded, so the list is complete and exact. For
the three-room family the same calculation is done with `m` kept as a symbol;
each test becomes the sign of a polynomial, which cannot change beyond its
largest root. Those roots are located exactly; the largest is below 12711. The
whole numbers from 135 up to that threshold are then checked one polygon at a time.

## Check it yourself

Python 3, nothing to install, for everything about polygons. Two things need
Rust: the proof of result 2 for every ring (`ringarc/`), and `check_range.py`,
which uses the program in `quasicircles/`.

```sh
python3 verify.py            # every claim above except those below, ~30 s
python3 verify.py --slow     # also the largest ring polygons of the annulus paper, ~2 min
python3 verify_all_m.py data/hub16.txt --centre 3,-4,0,0 --radius 2 --side 41 --constant
                             # result 1 for every m from 12711 up, ~15 min
python3 check_range.py       # the same for every whole m from 135 to 12711, about an hour (needs Rust)
python3 verify_all_m.py data/rooms13.txt --centre 3,-4,0,0 --radius 2 --side 37
                             # the 13-sided family P(m) for every m from 171 up, ~3 min
python3 verify.py "0,0;7,0;3,5"      # the squares of your own polygon

cd ringarc && cargo build --release
target/release/ringarc              # result 2 for every wider ring, ~2 min
target/release/ringarc --selftest   # shows the search is not vacuous, ~10 min
```

[verify.py](verify.py) is about 200 lines and written to be read.

**Checked with independent code.** [B. J. Schulz's repository](https://github.com/HiroSakuraba/Toeplitz.-Round-peg)
has two exact programs written independently of this one. Run on the pentagon,
the hub polygon at three sizes, and the ring polygons with 8, 12, 16 and 20 corners
from the annulus paper, they
give the same number of squares and exactly the same largest side.

```sh
git clone https://github.com/HiroSakuraba/Toeplitz.-Round-peg
python3 crosscheck.py Toeplitz.-Round-peg/code      # ~6 min
```

For the ring polygons with 26 and 31 corners his largest-square program gives the same
answer too (`--slow`, ~10 min). His programs handle polygons; the all-`m`
calculation for result 1 and the proof of result 2 for every ring are done by
the programs here.

| File | |
|---|---|
| `verify.py` | finds every inscribed square of a polygon, exactly; checks the claims |
| `verify_all_m.py` | the same with `m` symbolic |
| `check_range.py` | the 16-sided family for every whole `m` in a range, one polygon at a time |
| `crosscheck.py` | compares with B. J. Schulz's independent programs |
| `trapped_ball.py` | the first conjecture's table, in floating point |
| `make_figures.py` | draws the figures from the exact data |
| `data/` | the polygons |
| `ringarc/` | result 2 for every wider ring: the exact covering proof, in Rust, and its output |
| `paper/paper.pdf` | result 1 |
| `paper/annulus.pdf` | result 2 |
| `paper/conjecture.pdf` | the two conjectures, how they compare, what was tried, and where they are weak |
| `paper/src/` | LaTeX sources and figures; `build.sh` renders them |
| `quasicircles/` | the exact checker in Rust behind the tables of `conjecture.pdf`, the polygons and one proved report per polygon |

## How this came about

The work started as an interactive tool for exploring inscribed squares and
turned into a search for extreme shapes. Coding agents proposed and tested
constructions; those that passed were simplified by further search until they had
few corners and small integer coordinates, and were then verified with the exact
checker. Many ideas did not hold up. Only what passed the exact check is here.

## Credit

- The questions: the size conjecture is folklore and not due to any one person; it is
  stated in R. E. Schwartz, *Rectangles, curves, and Klein bottles*, Bull.
  AMS 59 (2022), Conjecture 3.5. Also B. Matschke, *On the square peg problem and its
  relatives*, [arXiv:1001.0186](https://arxiv.org/abs/1001.0186), Theorem 1.3 and
  Remark 2.6, and his survey in Notices AMS 61 (2014).
- The first polygons below √2: Z. Szabó and R. E. Schwartz, in correspondence
  with J. Greene and A. Lobb in May and June 2026 (unpublished; shared by
  Schwartz and cited with his permission). Their examples reach about 1.135
  times the inner radius, and they ask whether the ratio can go to zero.
- Independently: [G. Pochuev](https://github.com/Grisha-Pochuev/sharp-big-peg-counterexample)
  (2026), answering a challenge by D. Bernier, and verified by exhaustive
  enumeration as here.
- [B. J. Schulz's research log](https://github.com/HiroSakuraba/Toeplitz.-Round-peg)
  lowers that ratio to 1.4084, proves a size bound for several families of
  polygons, and names the existence of any universal positive constant as the
  remaining question. Result 1 answers it: there is none.
- For convex curves the √2 bound does hold (C. Boilley, 2026).
- [F. Devigili](https://github.com/fededevi/grid-square-peg-counterexample) (2026) noticed that the
  three-room polygons introduced in this repository also refute a lattice version of the big
  peg conjecture, Conjecture C of Pettersson, Tverberg and Östergård (2014), and gave an
  explicit grid curve built from them. Prompted by the same polygons, he has also proposed a
  size conjecture of his own, the
  [bottleneck conjecture](https://github.com/fededevi/bottleneck-square-peg).

We know of no earlier counterexample to the conjecture as stated, nor an answer
to Matschke's question, but the area is active and we may have missed one.

## Appendix: a known fact, with an example you can check by hand

A circle's inscribed square has side √2 times the radius, so one might expect a
polygon always to have a square of side at least √2 times its inradius. **That is false.** Zoltán Szabó and Richard Schwartz found the first examples
in May 2026 (unpublished), with pentagons near ratio 1.138. Grisha Pochuev
independently published a 10-sided polygon of ratio 1.4104 in August 2026,
checked by listing every inscribed square.

The pentagon (1,2), (3,5), (8,0), (7,7), (0,8) is a smaller example of the same
fact: one inscribed square of side 2.569, a circle of radius 1.886, ratio 1.362.
It is included because it is small enough to verify by hand.

<img src="figures/pentagon.svg" width="420" alt="The pentagon with its inscribed square">

## Citing

Result 1:

```bibtex
@misc{paloviita2026squares,
  author = {Olli Paloviita},
  title  = {Inscribed squares can be small: a counterexample to the big peg conjecture},
  year   = {2026},
  url    = {https://github.com/ollipal/small-inscribed-squares/blob/main/paper/paper.pdf}
}
```

Result 2:

```bibtex
@misc{paloviita2026annulus,
  author = {Olli Paloviita},
  title  = {The constant in Matschke's annulus theorem is optimal},
  year   = {2026},
  url    = {https://github.com/ollipal/small-inscribed-squares/blob/main/paper/annulus.pdf}
}
```

The two conjectures:

```bibtex
@misc{paloviita2026conjectures,
  author = {Olli Paloviita},
  title  = {The size of inscribed squares in polygons and quasicircles: two conjectures},
  year   = {2026},
  url    = {https://github.com/ollipal/small-inscribed-squares/blob/main/paper/conjecture.pdf}
}
```

Code: MIT. Text and figures: CC BY 4.0.
