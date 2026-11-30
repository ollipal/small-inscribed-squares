# Inscribed squares: how large must they be?

Draw any closed loop that does not cross itself. Can you always find four points
on it that form a square? Nobody knows. The question was asked in 1911 and is
settled for smooth loops and for polygons, but not for arbitrary ones.

This repository contains two results and two conjectures about how *large* such
a square has to be. The results are proved by exact computations that you can
run yourself:

1. **A big circle inside does not force a big square.** A polygon can hold a
   circle as large as you like while its largest inscribed square stays exactly
   the same, about 40.7 across. This disproves an old folklore conjecture, the
   *big peg conjecture*. → [paper/paper.pdf](paper/paper.pdf)
2. **Matschke's ring theorem cannot be widened at all.** His theorem guarantees a
   square of a definite size for loops in a ring whose outer circle is at most
   1 + √2 times the inner one, and he left open what happens in wider rings. The
   guarantee fails for *every* wider ring, however slightly wider.
   → [paper/annulus.pdf](paper/annulus.pdf)
3. **Two conjectures: what the size of the square does depend on.** If not the
   biggest circle inside, then what? Two guesses that survived every attempt to
   break them: the narrowest doorway of the shape, and, for curves that are
   rough at every scale, how far the curve is from a circle. Not proved.
   → [paper/conjecture.pdf](paper/conjecture.pdf)

> **A note on where this comes from.** I am a software developer with an
> interest in mathematics, not a mathematician. These results were obtained by
> guiding coding agents, and I have verified them as far as I am able with the
> programs in this repository. The polygons were also checked with independent
> programs by B. J. Schulz, which agree on every one tested. The proof of the
> second result for *every* wider ring is a short lemma plus one exact
> computation by the program in `ringarc/`. No mathematician has reviewed any
> of this, and it may contain mistakes.
>
> I am making it public because it appears to close two directions that lead
> nowhere, so that others need not spend time or compute rediscovering that. If
> you find an error, please open an issue.

What follows is the same story in plain words.

## Why the size of the square matters

Any loop can be approximated by polygons, and every polygon has an inscribed
square. So the general problem would be solved if those squares could not shrink
to nothing as the polygons close in on the loop. A natural hope: a polygon with
room for a big circle inside must also have a big inscribed square. This is an old
folklore conjecture. Richard Schwartz's 2022 survey records it as the *big peg
conjecture*:

> There is some ε₀ > 0 such that every polygon containing a disc of radius 1 has
> an inscribed square of side at least ε₀.

## Result 1: the big peg conjecture is false

Take three large rooms around a small hub. Let the rooms grow and leave the hub
alone.

![The hub polygon at three sizes, and a close-up of its hub at each](figures/hub16.svg)

Each corner of this 16-sided polygon is `m × (a fixed point) + (a small nudge)`;
the numbers are in [data/hub16.txt](data/hub16.txt). For every whole number `m`
from 135 up:

- it contains a circle of radius `2m` (the blue one drawn is the largest in its room; the
  three drawings on top are at one scale, so you see it double);
- its largest inscribed square (red, in the close-ups below) is **the very same square,
  whatever `m` is**.
  It rests on three walls of the hub that do not move, and its side is exactly
  √3988088116 / 1551 = 40.7165…
- there are six other inscribed squares, all smaller.

So the circle can be as large as you like while the largest square does not
change at all. No ε₀ works.

**Why it works.** Wall up the doorway of any one room and that room has only
room-sized squares, each with a corner on the new wall (dashed, left). Remove
the wall and that corner has nothing to rest on (right: each dot is the corner of a dashed
square that needed the wall).

![Squares that would exist with the doorways closed](figures/doorways.svg)

One room alone fails: slide such a square and its loose corner escapes through
the doorway to the outside, crossing the outline on the way, which makes a new
square. A second room behind the doorway lets the corner pass from inside to
inside. Three rooms round one hub make that possible for every room at once.

This does not settle the original problem. Every one of these polygons has a
square. It closes one proposed road to a proof.

## Result 2: Matschke's ring theorem cannot be widened at all

Benjamin Matschke proved a case where a big square *is* guaranteed. Take a ring
between two circles, the outer one at most 1 + √2 ≈ 2.414 times the inner. Every
loop that stays in the ring and goes once round the hole has an inscribed square
of side at least √2 times the inner radius. He remarked that for any wider ring
the question is open.

It fails for every wider ring. Whatever outer radius you choose above 1 + √2,
however close to it, there is a loop in that ring, going once round the hole,
whose inscribed squares are all smaller than √2. So 1 + √2 is not just the number
his proof happens to reach; it is the exact boundary.

![The loop: 25 straight sides and four circular arcs](figures/arcs.svg)

**The loop.** 25 straight sides and four circular arcs. The two blue arcs lie on
the inner circle. The two red arcs lie on the outer circle of whatever ring you
chose. The grey dashed circle is Matschke's limit, 1 + √2.

**Why it works.** There is a short fact behind the number 1 + √2:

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

This part is a guess, not a result. It is the first of two guesses in a second
paper, [paper/conjecture.pdf](paper/conjecture.pdf): "The size of inscribed squares
in polygons and quasicircles: two conjectures".

Result 1 says the biggest ball inside a shape tells you nothing about its
squares. So what does? Roll a ball around inside the shape. A small ball can go
everywhere. A bigger one gets trapped in a room, because the doorway is too
narrow. Call the radius of the biggest ball that is not yet trapped r*. For a
shape with no doorway, r* is just the biggest ball that fits.

<img src="figures/trapped_levels.svg" width="820" alt="Where the centre of a ball can be, for a large ball, for the ball of radius r*, and for a very small ball">

Green: where the centre of the ball can be. A large ball (left) has two separate
places to live and cannot get from one to the other. Shrink it, and at radius r*
(middle) the two places just join through the corridor. For every smaller ball,
down to nothing (right), there is one place only.

<img src="figures/trapped_paper.svg" width="760" alt="Two rooms and a corridor: the largest balls that fit, the largest ball that is not trapped, the largest inscribed square, and the smallest one">

The same polygon with everything the guess compares. Blue dashed: the largest
balls that fit in each room. Orange: the largest ball that is not trapped,
radius r* = 0.34. Large red square: the largest inscribed square, side 2.58.
Small red square: the smallest one, which sits at the narrow place.

```
Conjecture. Every simple polygon has an inscribed square
            of side at least √2 · r*.
```

√2 is the value for a circle. Put the other way round: the only way to make all
the inscribed squares of a shape small would be to give it a narrow doorway.

- It holds for every polygon we tried. That includes the three-room polygons of
  Result 1, whose ball gets trapped at the tiny doorway, and every earlier
  example we know of whose squares are small compared with the ball that fits
  inside.
- Direct computer searches for a counterexample went through more than seven
  million polygons. The smallest ratio they reached was 1.4142, which is √2 to
  four decimal places.

It is not proved, and a search that finds nothing is not a proof. As far as we
know the statement is new.

```
python3 trapped_ball.py      # the table in that paper, in floating point, ~15 s
```

The table in the paper itself is exact: it was recomputed with the program in
[quasicircles/](quasicircles/), which found the floating-point inradius too small by up
to half a percent in five rows. The numbers the conjecture depends on did not change.

**Why "polygon" and not "every curve".** The trapped ball makes sense for any closed
curve, so one can ask the same of every curve with r* above zero. That is a much
stronger question, and the paper only poses it: such a curve can still be wild (thin
slits, tapering spirals), and for those nobody knows that a square exists at all. We
tested polygons, so the guess is stated for polygons.

## A second conjecture: curves that are rough at every scale

Also a guess, not a result. It is in the same paper,
[paper/conjecture.pdf](paper/conjecture.pdf). The program that checks both guesses
exactly is in its own directory, [quasicircles/](quasicircles/).

The trapped ball measures the narrowest doorway as a length. A shape with ever smaller
doorways, like a snowflake curve with ever smaller bumps, has no narrowest one: r* is
zero and the conjecture above says nothing. What such a shape can still have is
*proportion*: a gap of width w only ever has a piece of size at most T · w behind it,
at every scale. Curves with a finite T are called quasicircles. A circle has T = 1, and
every polygon has some finite T.

```
Conjecture. Every quasicircle has an inscribed square
            of side at least √2 · ρ / T,
            where ρ is the radius of the biggest ball that fits inside.
```

<img src="figures/koch.svg" width="760" alt="A snowflake-type polygon with its largest disc, its largest inscribed square, and the pair of points that gives T">

A snowflake-type polygon with 192 sides. Green: the biggest disc that fits, of
radius ρ = 3.15. Red: the largest inscribed square, side 7.07. On the right, the
small frame enlarged: the two points where the outline comes closest to itself
compared with how far it wanders in between. That ratio, reach ÷ gap, is T; here
it is about 1.44, so the guess promises a square of side at least 3.07.

How the two guesses compare:

- **They are different statements and neither implies the other.**
- **For ordinary polygons the trapped ball is the stronger one.** On the 38 polygons
  collected here it gives the larger bound in 36 cases.
- **For fractal-like polygons the new one is the stronger one**, and the trapped ball
  fades out. On a snowflake-type polygon with 192 sides the largest square has side
  7.07; the trapped ball guarantees only 0.40, the new guess 3.08.
- **That a square exists at all on a quasicircle is not ours.** It was proved in 2024–2026
  by T. Asano and Y. Ike (preprints). The guess is only about how large it is.
- **Neither guess touches the original problem.** The curves for which that is still open
  are the ones where both yardsticks give nothing.

It holds for every polygon we tried, and here every number is proved: the squares are
exact, and ρ and T are enclosed in intervals by exact arithmetic. Searches for a
counterexample pushed the product (square × T ÷ ρ) down to 1.4172; the guess says it
cannot go below √2 = 1.4142. It is not proved, and as far as we know it is new.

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
the three-room family the same calculation is done with `m` left as a letter;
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

**Checked with someone else's code.** [B. J. Schulz's repository](https://github.com/HiroSakuraba/Toeplitz.-Round-peg)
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
| `trapped_ball.py` | the numbers behind the conjecture |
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
constructions; the survivors were simplified by further search until they had
few corners and small whole-number coordinates, and then put through the exact
checker. Many ideas failed along the way. Only what survived the exact
check is here.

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

A circle's inscribed square has side √2 times the radius, so one might guess a
polygon always has a square at least √2 times its inner circle. **That is false.** Zoltán Szabó and Richard Schwartz found the first examples
in May 2026 (unpublished), with pentagons near ratio 1.138. Grisha Pochuev
independently published a 10-sided polygon of ratio 1.4104 in August 2026,
checked by listing every inscribed square.

The pentagon (1,2), (3,5), (8,0), (7,7), (0,8) is a smaller example of the same
fact: one inscribed square of side 2.569, a circle of radius 1.886, ratio 1.362.
It is here because it is small enough to verify with pencil and paper, and it is
also the first row of the table above.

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
