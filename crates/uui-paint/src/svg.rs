// SPDX-License-Identifier: MPL-2.0

//! A path from its text form.

use crate::path::Path;

/// What is still to be read.
struct Text<'a>(&'a str);

impl Text<'_> {
    fn skip(&mut self) {
        self.0 = self.0.trim_start_matches([' ', '\t', '\r', '\n', '\u{c}', ',']);
    }

    /// The next number, when there is one.
    fn number(&mut self) -> Option<f64> {
        self.skip();
        let (bytes, mut end) = (self.0.as_bytes(), 0);
        let (mut point, mut power) = (false, false);
        while let Some(b) = bytes.get(end) {
            match b {
                b'0'..=b'9' => {}
                b'+' | b'-' if end == 0 || matches!(bytes[end - 1], b'e' | b'E') => {}
                b'.' if !point && !power => point = true,
                b'e' | b'E' if !power && end > 0 => power = true,
                _ => break,
            }
            end += 1;
        }
        let v = self.0[..end].parse::<f64>().ok().filter(|v| v.is_finite())?;
        self.0 = &self.0[end..];
        Some(v)
    }

    /// The 0 or 1 of an arc, which may have the next number right after it.
    fn flag(&mut self) -> Option<bool> {
        self.skip();
        let on = match self.0.as_bytes().first()? {
            b'0' => false,
            b'1' => true,
            _ => return None,
        };
        self.0 = &self.0[1..];
        Some(on)
    }

    fn numbers<const N: usize>(&mut self) -> Option<[f64; N]> {
        let mut out = [0.0; N];
        for v in &mut out {
            *v = self.number()?;
        }
        Some(out)
    }
}

impl Path {
    /// The path of a text in the syntax of SVG: `M 10 10 h 80 v 80 z`. `None` when some of it is not in that syntax.
    pub fn from_svg(text: &str) -> Option<Path> {
        let (mut path, mut t, mut command) = (Path::new(), Text(text), b' ');
        // the last control point, of a cubic and of a quadratic curve
        let (mut cubic, mut quadratic) = (None, None);
        loop {
            t.skip();
            let Some(first) = t.0.bytes().next() else { return Some(path) };
            if first.is_ascii_alphabetic() {
                command = first;
                t.0 = &t.0[1..];
            } else {
                // the same command again; after a start they are lines
                command = match command {
                    b'M' => b'L',
                    b'm' => b'l',
                    b' ' | b'Z' | b'z' => return None,
                    c => c,
                };
            }
            if path.is_empty() && !matches!(command, b'M' | b'm') {
                return None;
            }
            let (x, y) = path.last();
            let (ox, oy) = if command.is_ascii_lowercase() { (x, y) } else { (0.0, 0.0) };
            let (old_cubic, old_quadratic) = (cubic.take().unwrap_or((x, y)), quadratic.take().unwrap_or((x, y)));
            match command.to_ascii_uppercase() {
                b'M' => {
                    let [a, b] = t.numbers()?;
                    path.move_to(ox + a, oy + b);
                }
                b'L' => {
                    let [a, b] = t.numbers()?;
                    path.line_to(ox + a, oy + b);
                }
                b'H' => {
                    let [a] = t.numbers()?;
                    path.line_to(ox + a, y);
                }
                b'V' => {
                    let [a] = t.numbers()?;
                    path.line_to(x, oy + a);
                }
                b'C' | b'S' => {
                    let (cx, cy) = if command.eq_ignore_ascii_case(&b'C') {
                        let [a, b] = t.numbers()?;
                        (ox + a, oy + b)
                    } else {
                        (2.0 * x - old_cubic.0, 2.0 * y - old_cubic.1)
                    };
                    let [c, d, e, f] = t.numbers()?;
                    path.cubic_to(cx, cy, ox + c, oy + d, ox + e, oy + f);
                    cubic = Some((ox + c, oy + d));
                }
                b'Q' | b'T' => {
                    let (cx, cy) = if command.eq_ignore_ascii_case(&b'Q') {
                        let [a, b] = t.numbers()?;
                        (ox + a, oy + b)
                    } else {
                        (2.0 * x - old_quadratic.0, 2.0 * y - old_quadratic.1)
                    };
                    let [a, b] = t.numbers()?;
                    path.quadratic_to(cx, cy, ox + a, oy + b);
                    quadratic = Some((cx, cy));
                }
                b'A' => {
                    let [rx, ry, turn] = t.numbers()?;
                    let (large, sweep) = (t.flag()?, t.flag()?);
                    let [a, b] = t.numbers()?;
                    path.arc_to(rx, ry, turn, large, sweep, ox + a, oy + b);
                }
                b'Z' => {
                    path.close();
                }
                _ => return None,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_text_form_is_the_same_path() {
        let mut want = Path::new();
        want.move_to(10.0, 10.0).line_to(20.0, 10.0).line_to(20.0, 15.5).line_to(19.5, 15.5).close();
        assert_eq!(Path::from_svg("M10,10 h10 v5.5l-.5 0z"), Some(want));
        let mut want = Path::new();
        want.move_to(1.0, 1.0).line_to(3.0, 3.0).cubic_to(3.0, 4.0, 5.0, 6.0, 7.0, 8.0).cubic_to(9.0, 10.0, 1.0, 2.0, 3.0, 4.0);
        want.quadratic_to(5.0, 5.0, 6.0, 6.0).quadratic_to(7.0, 7.0, 8.0, 8.0).arc_to(5.0, 5.0, 0.0, true, false, 9.0, 9e0);
        assert_eq!(Path::from_svg("m1 1 2 2C3 4 5 6 7 8S1 2 3 4Q5 5 6 6T8 8A5 5 0 109 9e0"), Some(want));
        assert_eq!(Path::from_svg(" "), Some(Path::new()));
        for wrong in ["L 1 1", "M 1", "M 1 1 K", "M1 1 z 3 3", "M 1 é", "M 1 1 A 1 1 0 2 0 3 3", "5"] {
            assert_eq!(Path::from_svg(wrong), None, "{wrong}");
        }
    }
}
