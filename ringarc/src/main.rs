//! Matschke's annulus constant 1 + sqrt2 is optimal: an exact, finite check.
//!
//! For a real number R > 1 + sqrt2 let J_R be the closed curve made of 25 straight pieces and
//! 4 circular arcs about the origin that is built below: two arcs on the unit circle (INNER),
//! two arcs on the circle of radius R (OUTER), and segments between them.  J_R lies in the
//! annulus 1 <= |x| <= R and winds once around the origin.
//!
//! CLAIM.  For every R with 1 + sqrt2 < R <= R1, no square of side >= sqrt2 is inscribed in J_R.
//! Since J_R1 also lies in every wider annulus, the conclusion of Matschke's annulus theorem
//! fails for every outer radius > 1 + sqrt2.
//!
//! PROOF, as carried out by this program in rational arithmetic (no floating point):
//!
//! A square with corners P0, P1, P2, P3 in counterclockwise order is determined by (P0, P1):
//! P2 = P1 + T(P1 - P0), P3 = P0 + T(P1 - P0), T the quarter turn.  If it is inscribed, (P0, P1)
//! is a point of J x J.  The program covers J x J by cells (a piece of the curve cut into
//! sub-pieces, twice) and shows for every cell that no inscribed square of side >= sqrt2 has
//! (P0, P1) in it, by one of three arguments, each valid for ALL R in (1 + sqrt2, R1] at once:
//!
//!  SIDE      |P1 - P0| < sqrt2 for every (P0, P1) in the cell.
//!  DISTANCE  every possible position of P2 (or of P3) is at positive distance from the curve.
//!  LEMMA     two neighbouring corners are forced onto the unit circle and one of the other two
//!            onto the circle of radius R.  That is impossible, because
//!
//!            Lemma.  If two neighbouring corners of a square lie on the unit circle, the other
//!            two are at distance at most 1 + sqrt2 from its centre.
//!            (Let the side be s = 2 sin f, 0 < f <= pi/2.  The midpoint of the side is at
//!             distance cos f from the centre, so the other two corners are at squared distance
//!             (cos f +- 2 sin f)^2 + sin^2 f = 3 - 2 cos 2f +- 2 sin 2f <= 3 + 2 sqrt2
//!             = (1 + sqrt2)^2.)
//!
//! The computation is done on J_R1.  The curves J_R with R < R1 differ from it only in the two
//! outer arcs and the four segments ending on them, and there by at most R1 - R < DELTA: points
//! with the same parameter are within DELTA of each other.  So every disc that is to contain a
//! point of such a piece is enlarged by DELTA, and every distance to such a piece is reduced by
//! DELTA.  With that, each of the three arguments holds for every R in the range.
//!
//! A sub-piece is enclosed in a disc (centre a rational point of it, radius a rational upper
//! bound).  If P0 is within r0 of c0 and P1 within r1 of c1, then P2 is within 2 r1 + r0 of
//! c1 + T(c1 - c0) and P3 within 2 r0 + r1 of c0 + T(c1 - c0).
//!
//!   ringarc             run the proof, print the report
//!   ringarc --curve     print the pieces of J_R1
//!   ringarc --tikz      a drawing of J_R1 for the paper (floating point, display only)
//!   ringarc --svg       the same drawing as SVG
//!   ringarc --selftest  the same search on a ring NARROWER than Matschke's, without the lemma:
//!                       there the theorem says a large square exists, and the search must fail
//!                       to exclude it (a check that the search is not vacuous)
use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, Signed, ToPrimitive, Zero};

type Q = BigRational;
type P = (Q, Q);

// ---------------------------------------------------------------- the data

/// The 35-gon the curve is built from (a ring example found by search), in its own units.
const BASE: &str = "129876,209262;119143,235474;112653,247917;107200,257831;91865,281570;75987,319866;-103980,400448;-180713,354766;-347189,303128;-450000,163075;-372733,63817;-216117,-65488;-174092,-82426;-164562,-85476;-156622,-87837;-144803,-91065;-113728,-98810;-38642,-108089;-26049,-117989;-193004,-128991;-234050,-100235;-131696,-378906;100119,-361827;120775,-377249;174814,-359484;185539,-353512;209628,-338523;420405,-94725;444165,-34911;447162,-25601;450000,-15553;174001,96308;145992,65318;140833,104425;148882,138171";
/// Centre and unit of length, as decimal fractions.
const CENTRE_X: &str = "-93693.99766";
const CENTRE_Y: &str = "137562.73891";
const UNIT: &str = "233986.245687";
/// Runs of BASE corners replaced by an arc: (first, last, inner?, t at the start, t at the end).
/// An arc end is the point (1 - t^2, 2t) / (1 + t^2) times the radius, with t = k / 2^30.
const ARCS: [(usize, usize, bool, i64, i64); 4] = [
    (0, 3, true, 145422859, 316182530),
    (12, 15, true, -1585919146, -1340000832),
    (24, 26, false, -640355271, -589052050),
    (28, 30, false, -167945170, -148309687),
];
/// The largest outer radius treated directly, and a bound for R1 - (1 + sqrt2).
const R1: &str = "2.4142136";
const DELTA: &str = "0.00000004";
const MAX_DEPTH: u32 = 60;

// ---------------------------------------------------------------- rational helpers

fn q(n: i64) -> Q { Q::from_integer(BigInt::from(n)) }
fn dec(s: &str) -> Q {
    let neg = s.starts_with('-');
    let s = s.trim_start_matches('-');
    let (a, b) = s.split_once('.').unwrap_or((s, ""));
    let num: BigInt = format!("{a}{b}").parse().unwrap();
    let den = BigInt::from(10).pow(b.len() as u32);
    let v = Q::new(num, den);
    if neg { -v } else { v }
}
fn f(x: &Q) -> f64 { x.to_f64().unwrap() }
fn dot(a: &P, b: &P) -> Q { &a.0 * &b.0 + &a.1 * &b.1 }
fn cross(a: &P, b: &P) -> Q { &a.0 * &b.1 - &a.1 * &b.0 }
fn sub(a: &P, b: &P) -> P { (&a.0 - &b.0, &a.1 - &b.1) }
fn norm2(a: &P) -> Q { dot(a, a) }
fn dist2(a: &P, b: &P) -> Q { norm2(&sub(a, b)) }
/// A rational number >= sqrt(x), within 2^-60 (relative to 1) of it.
fn sqrt_up(x: &Q) -> Q {
    assert!(!x.is_negative());
    let k = 60u32;
    let scale = BigInt::one() << (2 * k);
    let n = x.numer() * &scale;
    let d = x.denom();
    let mut m = &n / d;
    if &m * d != n { m += 1 } // ceiling of x * 4^k
    let mut s = m.sqrt();
    if &s * &s < m { s += 1 }
    Q::new(s, BigInt::one() << k)
}

// ---------------------------------------------------------------- the curve

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind { Line, Inner, Outer }

#[derive(Clone, Debug)]
struct Piece {
    kind: Kind,
    a: P,      // start
    b: P,      // end
    rho: Q,    // arcs: radius
    ta: Q,     // arcs: parameter at the start
    tb: Q,     // arcs: parameter at the end
    moves: bool, // true if the piece depends on R (outer arcs and the segments ending on them)
}

fn circle_point(rho: &Q, t: &Q) -> P {
    let t2 = t * t;
    let d = Q::one() + &t2;
    (rho * (Q::one() - &t2) / &d, rho * q(2) * t / &d)
}
fn line(a: P, b: P) -> Piece { Piece { kind: Kind::Line, a, b, rho: Q::zero(), ta: Q::zero(), tb: Q::zero(), moves: false } }
fn arc(kind: Kind, rho: &Q, ta: Q, tb: Q) -> Piece {
    Piece { kind, a: circle_point(rho, &ta), b: circle_point(rho, &tb), rho: rho.clone(), ta, tb, moves: kind == Kind::Outer }
}

fn base_corners() -> Vec<P> {
    let (cx, cy, unit) = (dec(CENTRE_X), dec(CENTRE_Y), dec(UNIT));
    BASE.split(';')
        .map(|p| {
            let (x, y) = p.split_once(',').unwrap();
            ((q(x.parse().unwrap()) - &cx) / &unit, (q(y.parse().unwrap()) - &cy) / &unit)
        })
        .collect()
}

/// J_R for a rational R, counterclockwise, starting with the segment that ends at the first arc.
fn curve(big_r: &Q) -> Vec<Piece> {
    let base = base_corners();
    let n = base.len();
    let grid = Q::new(BigInt::one(), BigInt::one() << 30);
    let mut out = Vec::new();
    let mut cur = base[n - 1].clone();
    let mut i = 0;
    while i < n {
        if let Some(&(_, last, inner, ka, kb)) = ARCS.iter().find(|c| c.0 == i) {
            let rho = if inner { Q::one() } else { big_r.clone() };
            let a = arc(if inner { Kind::Inner } else { Kind::Outer }, &rho, q(ka) * &grid, q(kb) * &grid);
            out.push(line(cur, a.a.clone()));
            cur = a.b.clone();
            out.push(a);
            i = last + 1;
        } else {
            out.push(line(cur, base[i].clone()));
            cur = base[i].clone();
            i += 1;
        }
    }
    let m = out.len();
    for k in 0..m {
        if out[k].kind == Kind::Outer {
            out[(k + m - 1) % m].moves = true;
            out[(k + 1) % m].moves = true;
        }
    }
    out
}

// ---------------------------------------------------------------- distances

/// Is every point of the piece farther than m from x?  (true only if proved)
fn farther(x: &P, p: &Piece, m: &Q) -> bool {
    let m2 = m * m;
    match p.kind {
        Kind::Line => {
            let d = sub(&p.b, &p.a);
            let l2 = norm2(&d);
            let w = sub(x, &p.a);
            let t = dot(&w, &d);
            let d2 = if !t.is_positive() { norm2(&w) } else if t >= l2 { dist2(x, &p.b) } else { cross(&d, &w).pow(2) / l2 };
            d2 > m2
        }
        _ => {
            // an arc shorter than a half circle, counterclockwise from a to b
            if !cross(&p.a, x).is_negative() && !cross(x, &p.b).is_negative() {
                // x is in the sector of the arc: the nearest point is on the same ray
                let n2 = norm2(x);
                n2 > (&p.rho + m).pow(2) || (p.rho > *m && n2 < (&p.rho - m).pow(2))
            } else {
                dist2(x, &p.a) > m2 && dist2(x, &p.b) > m2
            }
        }
    }
}

/// A disc containing the sub-piece with parameters in [u0, u1] (of [0, 1]).
fn enclose(p: &Piece, u0: &Q, u1: &Q) -> (P, Q) {
    let um = (u0 + u1) / q(2);
    match p.kind {
        Kind::Line => {
            let d = sub(&p.b, &p.a);
            let c = (&p.a.0 + &um * &d.0, &p.a.1 + &um * &d.1);
            let half = (u1 - u0) / q(2);
            (c, sqrt_up(&(&half * &half * norm2(&d))))
        }
        _ => {
            let t = |u: &Q| &p.ta + u * (&p.tb - &p.ta);
            let c = circle_point(&p.rho, &t(&um));
            let r2 = dist2(&c, &circle_point(&p.rho, &t(u0))).max(dist2(&c, &circle_point(&p.rho, &t(u1))));
            (c, sqrt_up(&r2))
        }
    }
}

// ---------------------------------------------------------------- the covering

#[derive(Default)]
struct Count { cells: u64, side: u64, distance: u64, lemma: u64, open: u64, deepest: u32, smallest: f64 }

struct Ctx<'a> { c: &'a [Piece], delta: Q, two: Q, lemma: bool, max_depth: u32 }

impl Ctx<'_> {
    /// For a point known to lie within `rad` of x: which kinds of piece can it NOT lie on?
    /// Returns (not on a segment, not on an inner arc, not on an outer arc).
    fn excluded(&self, x: &P, rad: &Q) -> (bool, bool, bool) {
        let mut far = [true, true, true];
        for p in self.c {
            let k = match p.kind { Kind::Line => 0, Kind::Inner => 1, Kind::Outer => 2 };
            if !far[k] { continue }
            let m = if p.moves { rad + &self.delta } else { rad.clone() };
            if !farther(x, p, &m) { far[k] = false }
        }
        (far[0], far[1], far[2])
    }

    fn cover(&self, i: usize, j: usize, u: (&Q, &Q), w: (&Q, &Q), depth: u32, n: &mut Count) {
        n.cells += 1;
        n.deepest = n.deepest.max(depth);
        let (c0, mut r0) = enclose(&self.c[i], u.0, u.1);
        let (c1, mut r1) = enclose(&self.c[j], w.0, w.1);
        if self.c[i].moves { r0 += &self.delta }
        if self.c[j].moves { r1 += &self.delta }
        let v = sub(&c1, &c0);
        // SIDE: |P1 - P0| <= |c1 - c0| + r0 + r1 < sqrt2
        let reach = sqrt_up(&norm2(&v)) + &r0 + &r1;
        if &reach * &reach < self.two { n.side += 1; return }
        let p2 = (&c1.0 - &v.1, &c1.1 + &v.0);
        let p3 = (&c0.0 - &v.1, &c0.1 + &v.0);
        let rad2 = q(2) * &r1 + &r0;
        let rad3 = q(2) * &r0 + &r1;
        let e2 = self.excluded(&p2, &rad2);
        // DISTANCE
        if e2.0 && e2.1 && e2.2 { n.distance += 1; return }
        let e3 = self.excluded(&p3, &rad3);
        if e3.0 && e3.1 && e3.2 { n.distance += 1; return }
        // LEMMA: corners in cyclic order P0, P1, P2, P3
        let on_inner = [self.c[i].kind == Kind::Inner, self.c[j].kind == Kind::Inner, e2.0 && e2.2, e3.0 && e3.2];
        let on_outer = [self.c[i].kind == Kind::Outer, self.c[j].kind == Kind::Outer, e2.0 && e2.1, e3.0 && e3.1];
        for k in 0..4 {
            if !self.lemma { break }
            if on_inner[k] && on_inner[(k + 1) % 4] && (on_outer[(k + 2) % 4] || on_outer[(k + 3) % 4]) { n.lemma += 1; return }
        }
        if depth >= self.max_depth { n.open += 1; return }
        n.smallest = n.smallest.min(f(&r0).max(f(&r1)));
        if r0 >= r1 {
            let m = (u.0 + u.1) / q(2);
            self.cover(i, j, (u.0, &m), w, depth + 1, n);
            self.cover(i, j, (&m, u.1), w, depth + 1, n);
        } else {
            let m = (w.0 + w.1) / q(2);
            self.cover(i, j, u, (w.0, &m), depth + 1, n);
            self.cover(i, j, u, (&m, w.1), depth + 1, n);
        }
    }

    /// Are the sub-pieces [u] of piece i and [w] of piece j disjoint, for every R?  (non-neighbours)
    fn apart(&self, i: usize, j: usize, u: (&Q, &Q), w: (&Q, &Q), depth: u32) -> bool {
        let (c0, mut r0) = enclose(&self.c[i], u.0, u.1);
        let (c1, mut r1) = enclose(&self.c[j], w.0, w.1);
        if self.c[i].moves { r0 += &self.delta }
        if self.c[j].moves { r1 += &self.delta }
        let s = &r0 + &r1;
        if dist2(&c0, &c1) > &s * &s { return true }
        if depth >= 40 { return false }
        if r0 >= r1 {
            let m = (u.0 + u.1) / q(2);
            self.apart(i, j, (u.0, &m), w, depth + 1) && self.apart(i, j, (&m, u.1), w, depth + 1)
        } else {
            let m = (w.0 + w.1) / q(2);
            self.apart(i, j, u, (w.0, &m), depth + 1) && self.apart(i, j, u, (&m, w.1), depth + 1)
        }
    }
}

// ---------------------------------------------------------------- main

fn check(ok: bool, text: &str, failed: &mut bool) {
    println!("  {}  {text}", if ok { "ok  " } else { "FAIL" });
    if !ok { *failed = true }
}

fn main() {
    let r1 = dec(R1);
    let delta = dec(DELTA);
    let c = curve(&r1);
    let n = c.len();
    let (zero, one, two) = (Q::zero(), Q::one(), q(2));
    if std::env::args().any(|a| a == "--curve") {
        for (k, p) in c.iter().enumerate() {
            println!("{k:2} {:?}{} ({:.9}, {:.9}) -> ({:.9}, {:.9})", p.kind, if p.moves { " (depends on R)" } else { "" }, f(&p.a.0), f(&p.a.1), f(&p.b.0), f(&p.b.1));
        }
        return;
    }
    if std::env::args().any(|a| a == "--selftest") {
        // R = 2.41 < 1 + sqrt2: Matschke's theorem gives an inscribed square of side >= sqrt2
        let c = curve(&dec("2.41"));
        let ctx = Ctx { c: &c, delta: Q::zero(), two: two.clone(), lemma: false, max_depth: 16 };
        let mut total = Count { smallest: f64::INFINITY, ..Default::default() };
        for i in 0..n { for j in 0..n { ctx.cover(i, j, (&zero, &one), (&zero, &one), 0, &mut total); } }
        println!("selftest, R = 2.41, lemma off, depth 16: cells {}, left open {}", total.cells, total.open);
        // and with R > 1 + sqrt2 by a wide margin the DISTANCE argument alone must close everything
        let c = curve(&dec("2.416"));
        let ctx = Ctx { c: &c, delta: Q::zero(), two: two.clone(), lemma: false, max_depth: 40 };
        let mut wide = Count { smallest: f64::INFINITY, ..Default::default() };
        for i in 0..n { for j in 0..n { ctx.cover(i, j, (&zero, &one), (&zero, &one), 0, &mut wide); } }
        println!("selftest, R = 2.416, lemma off, depth 40: cells {}, left open {}", wide.cells, wide.open);
        let ok = total.open > 0 && wide.open == 0;
        println!("{}", if ok { "SELFTEST PASSED" } else { "SELFTEST FAILED" });
        std::process::exit(if ok { 0 } else { 1 });
    }
    if std::env::args().any(|a| a == "--svg") {
        // display only: floating point
        let k = 185.0;
        let at = |x: f64, y: f64| (470.0 + k * x, 470.0 - k * y);
        let lim = 1.0 + 2f64.sqrt();
        println!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 940 940\" width=\"620\">");
        println!("<rect width=\"940\" height=\"940\" fill=\"white\"/>");
        println!("<circle cx=\"470\" cy=\"470\" r=\"{:.1}\" fill=\"none\" stroke=\"#aaa\" stroke-width=\"1.2\"/>", k);
        println!("<circle cx=\"470\" cy=\"470\" r=\"{:.1}\" fill=\"none\" stroke=\"#aaa\" stroke-width=\"1.2\" stroke-dasharray=\"7 6\"/>", k * lim);
        let th: f64 = 0.485;
        let (a, b) = ((th.cos(), th.sin()), ((th + 1.25 * std::f64::consts::PI).cos(), (th + 1.25 * std::f64::consts::PI).sin()));
        for (p0, p1) in [(a, b), (b, a)] {
            let v = (p1.0 - p0.0, p1.1 - p0.1);
            let (p2, p3) = ((p1.0 - v.1, p1.1 + v.0), (p0.0 - v.1, p0.1 + v.0));
            if (p2.0.hypot(p2.1) - lim).abs() < 1e-6 {
                let pts: Vec<String> = [p0, p1, p2, p3].iter().map(|p| { let (x, y) = at(p.0, p.1); format!("{x:.1},{y:.1}") }).collect();
                println!("<polygon points=\"{}\" fill=\"none\" stroke=\"#7a3db8\" stroke-width=\"2\" stroke-dasharray=\"9 6\"/>", pts.join(" "));
            }
        }
        for p in &c {
            let (x0, y0) = at(f(&p.a.0), f(&p.a.1));
            let (x1, y1) = at(f(&p.b.0), f(&p.b.1));
            match p.kind {
                Kind::Line => println!("<line x1=\"{x0:.1}\" y1=\"{y0:.1}\" x2=\"{x1:.1}\" y2=\"{y1:.1}\" stroke=\"#111\" stroke-width=\"1.8\" stroke-linecap=\"round\"/>"),
                _ => println!("<path d=\"M {x0:.1} {y0:.1} A {r:.1} {r:.1} 0 0 0 {x1:.1} {y1:.1}\" fill=\"none\" stroke=\"{}\" stroke-width=\"7\" stroke-linecap=\"round\"/>", if p.kind == Kind::Inner { "#2a7de1" } else { "#d1342f" }, r = k * f(&p.rho)),
            }
        }
        println!("</svg>");
        return;
    }
    if std::env::args().any(|a| a == "--tikz") {
        // display only: floating point
        let xy = |p: &P| format!("({:.4},{:.4})", f(&p.0), f(&p.1));
        let lim = 1.0 + 2f64.sqrt();
        println!("\\begin{{tikzpicture}}[x=2.1cm,y=2.1cm,line join=round,line cap=round]");
        println!("\\draw[black!35, line width=0.4pt] (0,0) circle (1);");
        println!("\\draw[black!35, line width=0.4pt, dashed] (0,0) circle ({lim:.4});");
        println!("\\fill[black!60] (0,0) circle (0.8pt);");
        // the square of the lemma: two corners on the inner arcs, two at distance 1 + sqrt2
        let th: f64 = 0.485;
        let (a, b) = ((th.cos(), th.sin()), ((th + 1.25 * std::f64::consts::PI).cos(), (th + 1.25 * std::f64::consts::PI).sin()));
        for (p0, p1) in [(a, b), (b, a)] {
            let v = (p1.0 - p0.0, p1.1 - p0.1);
            let (p2, p3) = ((p1.0 - v.1, p1.1 + v.0), (p0.0 - v.1, p0.1 + v.0));
            if (p2.0.hypot(p2.1) - lim).abs() < 1e-6 {
                println!("\\draw[sqC, dashed, line width=0.7pt] ({:.4},{:.4}) -- ({:.4},{:.4}) -- ({:.4},{:.4}) -- ({:.4},{:.4}) -- cycle;", p0.0, p0.1, p1.0, p1.1, p2.0, p2.1, p3.0, p3.1);
            }
        }
        for p in &c {
            match p.kind {
                Kind::Line => println!("\\draw[black, line width=0.6pt] {} -- {};", xy(&p.a), xy(&p.b)),
                _ => {
                    let (t0, t1) = (f(&p.a.1).atan2(f(&p.a.0)).to_degrees(), f(&p.b.1).atan2(f(&p.b.0)).to_degrees());
                    let t1 = if t1 < t0 { t1 + 360.0 } else { t1 };
                    println!("\\draw[{}, line width=2.2pt] {} arc ({t0:.3}:{t1:.3}:{:.5});", if p.kind == Kind::Inner { "inC" } else { "outC" }, xy(&p.a), f(&p.rho));
                }
            }
        }
        println!("\\end{{tikzpicture}}");
        return;
    }
    let mut failed = false;
    println!("The curve J_R: {n} pieces ({} segments, {} inner arcs, {} outer arcs)", c.iter().filter(|p| p.kind == Kind::Line).count(), c.iter().filter(|p| p.kind == Kind::Inner).count(), c.iter().filter(|p| p.kind == Kind::Outer).count());
    println!("R1 = {R1}, DELTA = {DELTA}");

    // --- the range of R
    let lo = &r1 - &delta - &one;
    check((&r1 - &one).pow(2) > two && lo.is_positive() && lo.pow(2) < two, "1 + sqrt2 lies strictly between R1 - DELTA and R1", &mut failed);

    // --- the curve is closed, and arcs are shorter than a half circle
    check((0..n).all(|k| c[k].b == c[(k + 1) % n].a), "consecutive pieces share an endpoint", &mut failed);
    check(c.iter().filter(|p| p.kind != Kind::Line).all(|p| cross(&p.a, &p.b).is_positive() && dot(&p.a, &p.b).is_positive() && p.ta < p.tb), "each arc runs counterclockwise through less than a quarter turn", &mut failed);

    // --- it lies in the annulus 1 <= |x| <= R, for every R in the range
    let seg_inner_ok = c.iter().filter(|p| p.kind == Kind::Line).all(|p| {
        let d = sub(&p.b, &p.a);
        let t = -dot(&p.a, &d);
        let l2 = norm2(&d);
        let d2 = if !t.is_positive() { norm2(&p.a) } else if t >= l2 { norm2(&p.b) } else { cross(&p.a, &d).pow(2) / l2 };
        d2 >= one
    });
    check(seg_inner_ok, "every segment stays at distance >= 1 from the origin", &mut failed);
    // the segments that move with R stay clear of the unit circle by more than DELTA
    let clear = (&one + &delta).pow(2);
    let moving_ok = c.iter().filter(|p| p.kind == Kind::Line && p.moves).all(|p| {
        let d = sub(&p.b, &p.a);
        let t = -dot(&p.a, &d);
        let l2 = norm2(&d);
        let d2 = if !t.is_positive() { norm2(&p.a) } else if t >= l2 { norm2(&p.b) } else { cross(&p.a, &d).pow(2) / l2 };
        d2 > clear
    });
    check(moving_ok, "the four segments that depend on R stay at distance > 1 + DELTA from the origin", &mut failed);
    // |x| < 1 + sqrt2  <=>  |x|^2 < 3 + 2 sqrt2  <=>  |x|^2 < 3 or (|x|^2 - 3)^2 < 8
    let inside = |x: &P| { let s = norm2(x); s < q(3) || (&s - q(3)).pow(2) < q(8) };
    let ends_ok = (0..n).all(|k| c[k].kind == Kind::Outer || c[(k + 1) % n].kind == Kind::Outer || inside(&c[k].b));
    check(ends_ok, "every corner that is not the end of an outer arc is at distance < 1 + sqrt2 from the origin", &mut failed);

    // --- it is simple: neighbours meet only in their common endpoint, others are apart
    let ctx = Ctx { c: &c, delta: delta.clone(), two: two.clone(), lemma: true, max_depth: MAX_DEPTH };
    let mut neighbours_ok = true;
    for k in 0..n {
        let (p, r) = (&c[k], &c[(k + 1) % n]);
        neighbours_ok &= match (p.kind, r.kind) {
            // two segments: not folded back on each other
            (Kind::Line, Kind::Line) => { let (d, e) = (sub(&p.b, &p.a), sub(&r.b, &r.a)); !cross(&d, &e).is_zero() || dot(&d, &e).is_positive() }
            // a segment and an inner arc: the segment stays in the half plane x.E >= 1, E the common point
            (Kind::Line, Kind::Inner) => dot(&p.a, &p.b) >= one && p.a != p.b,
            (Kind::Inner, Kind::Line) => dot(&r.b, &r.a) >= one && r.a != r.b,
            // a segment and an outer arc: its other end is strictly inside the circle of radius 1 + sqrt2 < R
            (Kind::Line, Kind::Outer) => inside(&p.a),
            (Kind::Outer, Kind::Line) => inside(&r.b),
            _ => false,
        };
    }
    check(neighbours_ok, "neighbouring pieces meet only in their common endpoint (for every R)", &mut failed);
    let mut apart_ok = true;
    for i in 0..n {
        for j in (i + 2)..n {
            if i == 0 && j == n - 1 { continue }
            apart_ok &= ctx.apart(i, j, (&zero, &one), (&zero, &one), 0);
        }
    }
    check(apart_ok, "pieces that are not neighbours are disjoint (for every R)", &mut failed);

    // --- it winds once around the origin: the ray from the origin along (0, 1) crosses it once
    let mut crossings = 0;
    let mut generic = true;
    for p in &c {
        let (sa, sb) = (p.a.0.signum(), p.b.0.signum());
        if sa.is_zero() || sb.is_zero() { generic = false }
        if sa != sb {
            // the piece crosses the line x = 0; on which side of the origin?
            let y = match p.kind {
                Kind::Line => &p.a.1 + (&p.b.1 - &p.a.1) * (-&p.a.0) / (&p.b.0 - &p.a.0),
                _ => if (&p.a.1 + &p.b.1).is_positive() { p.rho.clone() } else { -p.rho.clone() },
            };
            if y.is_positive() { crossings += 1; if p.moves { generic = false } }
        }
    }
    check(generic && crossings == 1, "the ray from the origin along (0, 1) crosses the curve exactly once, in a piece that does not depend on R", &mut failed);

    // --- no inscribed square of side >= sqrt2
    let mut total = Count { smallest: f64::INFINITY, ..Default::default() };
    for i in 0..n {
        for j in 0..n {
            ctx.cover(i, j, (&zero, &one), (&zero, &one), 0, &mut total);
        }
    }
    println!("Covering of J x J by cells (P0 in the first factor, P1 in the second):");
    println!("  cells examined {}", total.cells);
    println!("  closed by SIDE {}, by DISTANCE {}, by the LEMMA {}", total.side, total.distance, total.lemma);
    println!("  deepest subdivision {}, smallest sub-piece radius about {:.2e}", total.deepest, total.smallest);
    check(total.open == 0, &format!("cells left open: {}", total.open), &mut failed);

    if failed {
        println!("\nNOT PROVED");
        std::process::exit(1);
    }
    println!("\nPROVED: for every R with 1 + sqrt2 < R <= {R1}, the curve J_R lies in the annulus 1 <= |x| <= R,");
    println!("winds once around the origin, and has no inscribed square of side >= sqrt2.");
}
