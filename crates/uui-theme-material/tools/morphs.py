# SPDX-License-Identifier: Apache-2.0
#
# Works out the shapes of the loading indicator of Material 3 Expressive, and
# how each one turns into the next, and writes them as whole numbers:
#
#   python -I tools/morphs.py > src/expressive/morphs.rs
#
# It is run by hand and its result is versioned; nothing at build time or at run
# time needs it. Ported from Kotlin, androidx/androidx commit 3dba9d2e, with only
# what these shapes use (../ORIGEM.md):
#   graphics/graphics-shapes: RoundedPolygon.kt, Shapes.kt, Cubic.kt, Morph.kt,
#     FeatureMapping.kt, FloatMapping.kt, PolygonMeasure.kt
#   compose/material3: MaterialShapes.kt, LoadingIndicator.kt
# Copyright 2022-2024 The Android Open Source Project
#
# Licensed under the Apache License, Version 2.0 (the "License");
# you may not use this file except in compliance with the License.
# You may obtain a copy of the License at
#
#      http://www.apache.org/licenses/LICENSE-2.0
#
# Unless required by applicable law or agreed to in writing, software
# distributed under the License is distributed on an "AS IS" BASIS,
# WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
# See the License for the specific language governing permissions and
# limitations under the License.
#
# Changes: written again in Python with complex numbers as points; the ends of a
# morph are cut into short lines that go together, which moves along the same
# paths as the curves would, because both move in straight lines.

import cmath
import math
import sys

EPS = 1e-4
ANGLE_EPS = 1e-6


def dot(a, b):
    return a.real * b.real + a.imag * b.imag


def unit(a):
    return a / abs(a)


# ----- curves: four points each -----


def at(c, t):
    u = 1 - t
    return c[0] * u**3 + c[1] * 3 * t * u * u + c[2] * 3 * t * t * u + c[3] * t**3


def split(c, t):
    u, p = 1 - t, at(c, t)
    return (
        (c[0], c[0] * u + c[1] * t, c[0] * u * u + c[1] * 2 * u * t + c[2] * t * t, p),
        (p, c[1] * u * u + c[2] * 2 * u * t + c[3] * t * t, c[2] * u + c[3] * t, c[3]),
    )


def straight(a, b):
    return (a, a * 2 / 3 + b / 3, a / 3 + b * 2 / 3, b)


def arc(centre, a, b):
    d0, d1 = unit(a - centre), unit(b - centre)
    r0, r1 = d0 * 1j, d1 * 1j
    clockwise = dot(r0, b - centre) >= 0
    cos = dot(d0, d1)
    if cos > 0.999:
        return straight(a, b)
    k = abs(a - centre) * 4 / 3 * (math.sqrt(2 * (1 - cos)) - math.sqrt(1 - cos * cos)) / (1 - cos)
    k = k if clockwise else -k
    return (a, a + r0 * k, b - r1 * k, b)


# ----- rounded polygons: a list of (curves, corner, convex) -----


class Corner:
    def __init__(self, p0, p1, p2, rounding):
        self.p0, self.p1, self.p2 = p0, p1, p2
        self.radius, self.smoothing = rounding
        self.d1, self.d2 = unit(p0 - p1), unit(p2 - p1)
        cos = dot(self.d1, self.d2)
        sin = math.sqrt(max(0, 1 - cos * cos))
        self.round_cut = self.radius * (cos + 1) / sin if sin > 1e-3 else 0
        self.cut = (1 + self.smoothing) * self.round_cut

    def curves(self, cut0, cut1):
        allowed = min(cut0, cut1)
        if self.round_cut < EPS or allowed < EPS or self.radius < EPS:
            return [straight(self.p1, self.p1)]
        cut = min(allowed, self.round_cut)
        r = self.radius * cut / self.round_cut
        centre = self.p1 + unit((self.d1 + self.d2) / 2) * math.hypot(r, cut)
        a, b = self.p1 + self.d1 * cut, self.p1 + self.d2 * cut
        one = self.flank(cut, self.smooth(cut0), self.p0, a, b, centre, r)
        two = self.flank(cut, self.smooth(cut1), self.p2, b, a, centre, r)[::-1]
        return [one, arc(centre, one[3], two[0]), two]

    def smooth(self, cut):
        if cut > self.cut:
            return self.smoothing
        if cut > self.round_cut:
            return self.smoothing * (cut - self.round_cut) / (self.cut - self.round_cut)
        return 0

    def flank(self, cut, smoothing, start, mine, other, centre, r):
        side = unit(start - self.p1)
        first = self.p1 + side * cut * (1 + smoothing)
        p = mine * (1 - smoothing) + (mine + other) / 2 * smoothing
        end = centre + unit(p - centre) * r
        anchor = meet(start, side, end, (end - centre) * 1j)
        anchor = mine if anchor is None else anchor
        return (first, (first + anchor * 2) / 3, anchor, end)


def meet(p0, d0, p1, d1):
    turned = d1 * 1j
    den = dot(d0, turned)
    if abs(den) < EPS:
        return None
    num = dot(p1 - p0, turned)
    if abs(den) < EPS * abs(num):
        return None
    return p0 + d0 * num / den


def polygon(points, roundings):
    n = len(points)
    corners = [Corner(points[i - 1], points[i], points[(i + 1) % n], roundings[i]) for i in range(n)]
    adjust = []
    for i in range(n):
        a, b = corners[i], corners[(i + 1) % n]
        round_cut, cut, side = a.round_cut + b.round_cut, a.cut + b.cut, abs(points[i] - points[(i + 1) % n])
        if round_cut > side:
            adjust.append((side / round_cut, 0))
        elif cut > side:
            adjust.append((1, (side - round_cut) / (cut - round_cut)))
        else:
            adjust.append((1, 1))
    curves = []
    for i, c in enumerate(corners):
        cuts = [c.round_cut * a + (c.cut - c.round_cut) * b for a, b in (adjust[i - 1], adjust[i])]
        curves.append(c.curves(*cuts))
    features = []
    for i in range(n):
        before, after = points[i] - points[i - 1], points[(i + 1) % n] - points[i]
        convex = before.real * after.imag - before.imag * after.real > 0
        features.append((curves[i], True, convex))
        features.append(([straight(curves[i][-1][3], curves[(i + 1) % n][0][0])], False, False))
    return features


def moved(features, f):
    return [([tuple(map(f, c)) for c in curves], corner, convex) for curves, corner, convex in features]


def outline(features):
    return [c for f in features for c in f[0] if abs(c[0] - c[3]) >= EPS]


def bounds(curves):
    """The box of the points and the control points, as the library has it."""
    xs, ys = [p.real for c in curves for p in c], [p.imag for c in curves for p in c]
    return min(xs), min(ys), max(xs), max(ys)


def normalized(features):
    x0, y0, x1, y1 = bounds(outline(features))
    side = max(x1 - x0, y1 - y0)
    offset = complex((side - (x1 - x0)) / 2 - x0, (side - (y1 - y0)) / 2 - y0)
    return moved(features, lambda p: (p + offset) / side)


def turned(features, degrees, about=0):
    turn = cmath.rect(1, math.radians(degrees))
    return moved(features, lambda p: (p - about) * turn + about)


# ----- the shapes -----


def circle(n):
    radius = 1 / math.cos(math.pi / n)
    return polygon([cmath.rect(radius, 2 * math.pi / n * i) for i in range(n)], [(1, 0)] * n)


def star(n, inner, rounding):
    points = [cmath.rect(1 if i % 2 == 0 else inner, math.pi / n * i) for i in range(2 * n)]
    return polygon(points, [(rounding, 0)] * (2 * n))


def custom(points, reps, mirror=False):
    centre, all_points = 0.5 + 0.5j, []
    if mirror:
        angles = [cmath.phase(p - centre) for p, _ in points]
        section = math.pi / reps
        for rep in range(2 * reps):
            for index in range(len(points)):
                i = index if rep % 2 == 0 else len(points) - 1 - index
                if i > 0 or rep % 2 == 0:
                    a = section * rep + (angles[i] if rep % 2 == 0 else section - angles[i] + 2 * angles[0])
                    all_points.append((centre + cmath.rect(abs(points[i][0] - centre), a), points[i][1]))
    else:
        for rep in range(reps):
            turn = cmath.rect(1, 2 * math.pi * rep / reps)
            all_points += [((p - centre) * turn + centre, r) for p, r in points]
    return polygon([p for p, _ in all_points], [(r, 0) for _, r in all_points])


SOFT_BURST = normalized(custom([(0.193 + 0.277j, 0.053), (0.176 + 0.055j, 0.053)], 10))
COOKIE_9 = normalized(turned(star(9, 0.8, 0.5), -90))
PENTAGON = normalized(custom([(0.5 - 0.009j, 0.172), (1.03 + 0.365j, 0.164), (0.828 + 0.97j, 0.169)], 1, True))
PILL = normalized(custom([(0.961 + 0.039j, 0.426), (1.001 + 0.428j, 0), (1.0 + 0.609j, 1.0)], 2, True))
SUNNY = normalized(star(8, 0.8, 0.15))
COOKIE_4 = normalized(custom([(1.237 + 1.236j, 0.258), (0.5 + 0.918j, 0.233)], 4))
OVAL = normalized(turned(moved(circle(8), lambda p: complex(p.real, p.imag * 0.64)), -45))
CIRCLE = normalized(turned(normalized(circle(10)), 18))

BUSY = [SOFT_BURST, COOKIE_9, PENTAGON, PILL, SUNNY, COOKIE_4, OVAL]
KNOWN = [CIRCLE, SOFT_BURST]

# ----- a morph: which part of one outline goes to which of the other -----


def length(c, most=math.inf):
    total, left, last = 0, most, c[0]
    for i in range(1, 4):
        point = at(c, i / 3)
        step = abs(point - last)
        if step >= left:
            return i / 3 - (1 - left / step) / 3, most
        left, total, last = left - step, total + step, point
    return 1, total


def measured(curves, marks):
    """The curves with where each starts and ends along the outline, from 0 to 1."""
    kept, start = [], 0
    for c, (a, b) in zip(curves, zip(marks, marks[1:])):
        if b - a > EPS:
            kept.append([c, start, b])
            start = b
    kept[-1][2] = 1
    return kept


def measure(features):
    curves, middles = [], []
    for feature in features:
        for i, c in enumerate(feature[0]):
            if feature[1] and i == len(feature[0]) // 2:
                middles.append((feature, len(curves)))
            curves.append(c)
    marks = [0]
    for c in curves:
        marks.append(marks[-1] + length(c)[1])
    marks = [m / marks[-1] for m in marks]
    return measured(curves, marks), [((marks[i] + marks[i + 1]) / 2 % 1, f) for f, i in middles]


def cut(piece, where):
    c, start, end = piece
    where = min(max(where, start), end)
    t = length(c, (where - start) / (end - start) * length(c)[1])[0]
    one, two = split(c, t)
    return [one, start, where], [two, where, end]


def shifted(pieces, where):
    if where < EPS:
        return pieces
    n = len(pieces)
    target = next(i for i, p in enumerate(pieces) if p[1] <= where <= p[2])
    one, two = cut(pieces[target], where)
    curves = [two[0]] + [pieces[(i + target) % n][0] for i in range(1, n)] + [one[0]]
    marks = [0] + [(pieces[(target + i - 1) % n][2] - where) % 1 for i in range(1, n + 1)] + [1]
    return measured(curves, marks)


def apart(a, b):
    return min(abs(a - b), 1 - abs(a - b))


def within(v, a, b):
    return a <= v <= b if b >= a else v >= a or v <= b


def pairs(one, two):
    middle = lambda f: (f[0][0][0] + f[0][-1][3]) / 2
    all_pairs = [(abs(middle(f) - middle(g)) ** 2, p, q) for p, f in one for q, g in two if f[2] == g[2]]
    found, used = [], (set(), set())
    for _, p, q in sorted(all_pairs, key=lambda v: v[0]):
        if p in used[0] or q in used[1]:
            continue
        i, n = sum(1 for f in found if f[0] < p), len(found)
        if n >= 1:
            before, after = found[i - 1], found[i % n]
            if min(apart(p, before[0]), apart(p, after[0]), apart(q, before[1]), apart(q, after[1])) < EPS:
                continue
            if n > 1 and not within(q, before[1], after[1]):
                continue
        found.insert(i, (p, q))
        used[0].add(p)
        used[1].add(q)
    return found


def through(xs, ys, x):
    n = len(xs)
    i = next(i for i in range(n) if within(x, xs[i], xs[(i + 1) % n]))
    j = (i + 1) % n
    size = (xs[j] - xs[i]) % 1
    share = 0.5 if size < 0.001 else ((x - xs[i]) % 1) / size
    return (ys[i] + (ys[j] - ys[i]) % 1 * share) % 1


def morph(a, b):
    one, features1 = measure(a)
    two, features2 = measure(b)
    found = pairs(features1, features2)
    xs, ys = [f[0] for f in found], [f[1] for f in found]
    start = through(xs, ys, 0)
    two = shifted(two, start)
    result, i, j = [], 1, 1
    p, q = one[0], two[0]
    take = lambda pieces, i: pieces[i] if i < len(pieces) else None
    while p and q:
        end1 = 1 if i == len(one) else p[2]
        end2 = 1 if j == len(two) else through(ys, xs, (q[2] + start) % 1)
        end = min(end1, end2)
        if end1 > end + ANGLE_EPS:
            first, p = cut(p, end)
        else:
            first, p, i = p, take(one, i), i + 1
        if end2 > end + ANGLE_EPS:
            second, q = cut(q, (through(xs, ys, end) - start) % 1)
        else:
            second, q, j = q, take(two, j), j + 1
        result.append((first[0], second[0]))
    assert not p and not q
    return result


# ----- to whole numbers -----

# the side of the box of a shape is this
UNIT = 1 << 14
# how far a line may be from its curve, in sides: 1/25 of a pixel at 38
NEAR = 1 / 950


def lines(matched):
    points = []
    for pair in matched:
        bend = max(abs(c[k] - 2 * c[k + 1] + c[k + 2]) for c in pair for k in (0, 1))
        steps = max(1, math.ceil(math.sqrt(bend * 6 / 8 / NEAR)))
        points += [tuple(at(c, i / steps) for c in pair) for i in range(steps)]
    # each shape turns around the middle of its box
    centres = []
    for side in (0, 1):
        xs, ys = [p[side].real for p in points], [p[side].imag for p in points]
        centres.append(complex((min(xs) + max(xs)) / 2, (min(ys) + max(ys)) / 2))
    whole = []
    for p in points:
        a, b = p[0] - centres[0], p[1] - centres[1]
        now = tuple(round(v * UNIT) for v in (a.real, a.imag, b.real, b.imag))
        if not whole or whole[-1] != now:
            whole.append(now)
    return whole


def scale(shapes):
    """What makes every one of them fit when it turns."""
    least = 1
    for features in shapes:
        curves = outline(features)
        x0, y0, x1, y1 = bounds(curves)
        most = max(max(abs(c[0] - 0.5 - 0.5j), abs(at(c, 0.5) - 0.5 - 0.5j)) for c in curves)
        least = min(least, max((x1 - x0) / (2 * most), (y1 - y0) / (2 * most)))
    return least


def main():
    out = sys.stdout
    out.reconfigure(newline="\n")
    out.write("// SPDX-License-Identifier: Apache-2.0\n//\n")
    out.write("// Written by tools/morphs.py, from the shapes and the morphs of androidx: its notice\n")
    out.write("// is there and in ../../ORIGEM.md. Do not edit.\n")
    out.write("// Copyright 2022-2024 The Android Open Source Project\n\n")
    out.write("//! The shapes of the loading indicator, in pairs.\n\n")
    out.write("/// Points of an outline and where each goes in the next: x and y of the first, x and y\n")
    out.write("/// of the second, from the middle, in 1/%d of the side of the shape.\n" % UNIT)
    out.write("pub(super) type Morph = [[i16; 4]];\n\n")
    out.write("#[rustfmt::skip]\n")
    out.write("mod points {\n")
    names = []
    todo = [(BUSY, "BUSY", list(zip(BUSY, BUSY[1:] + BUSY[:1]))), (KNOWN, "KNOWN", [(CIRCLE, SOFT_BURST)])]
    for shapes, name, all_pairs in todo:
        for i, (a, b) in enumerate(all_pairs):
            points = lines(morph(a, b))
            print(name, i, len(points), file=sys.stderr)
            names.append((name, i))
            out.write("    pub static %s_%d: [[i16; 4]; %d] = [\n" % (name, i, len(points)))
            for k in range(0, len(points), 6):
                out.write("        " + " ".join("[%d, %d, %d, %d]," % p for p in points[k : k + 6]) + "\n")
            out.write("    ];\n")
    out.write("}\n\n")
    out.write("/// The seven it goes through, over and over: soft burst, cookie of nine, pentagon, pill,\n/// sunny, cookie of four, oval.\n")
    out.write("pub(super) static BUSY: [&Morph; 7] = [%s];\n" % ", ".join("&points::BUSY_%d" % i for i in range(7)))
    out.write("/// How large they are drawn, in thousandths, so that they fit when they turn.\n")
    out.write("pub(super) const BUSY_FIT: i32 = %d;\n" % round(scale(BUSY) * 1000))
    out.write("/// With a value: from a circle to the soft burst.\n")
    out.write("pub(super) static KNOWN: &Morph = &points::KNOWN_0;\n")
    out.write("/// As [`BUSY_FIT`].\npub(super) const KNOWN_FIT: i32 = %d;\n" % round(scale(KNOWN) * 1000))


main()
