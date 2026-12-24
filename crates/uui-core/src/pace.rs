// SPDX-License-Identifier: MPL-2.0

//! When what moves is painted. One [`Pacer`] serves all the trees that share a
//! thread: the windows of a program, the examples of a page. It has no clock and
//! no thread of its own: the host tells it facts, and it decides.
//!
//! What it decides, and why:
//!
//! - **The display sets the rhythm.** A frame begins when the display goes to
//!   its next picture, for every window at once. A timer beats against the
//!   display, so it is used only where the display does not tell.
//! - **A window takes as many frames as its monitor shows.** The display may go
//!   at the rate of the fastest monitor.
//! - **What moves takes at most half of the thread.** After a frame that took a
//!   time there is as much time without one, for the keys, the pointer and the
//!   rest of the program. A slow machine gets fewer frames, and all the windows
//!   share what there is.
//! - **A window that nobody sees stands still.**
//! - **A machine too slow for a movement does not show it.** With less than one
//!   frame in [`Pacer::SLOWEST_MS`] what is seen is jumps, so what has an end
//!   goes to it at once ([`crate::Ui::hurry`]), and the machine is tried again
//!   later: after a longer time each time that it still is slow. What is busy
//!   goes on, with the frames there are.
//!
//! None of it changes how fast a thing moves or where it ends: that comes from
//! the clock ([`crate::Ui::tick`]).
//!
//! ```
//! use uui_core::{Ask, Pacer};
//!
//! let mut pacer = Pacer::new();
//! pacer.monitor(1, Some(60), 0);
//! pacer.moves(1, true); // Ui::needs_paint
//! // once for each frame: tell the display thread to say when it goes to a new
//! // picture, from this moment on
//! assert_eq!(pacer.request(0), Some(0));
//! assert_eq!(pacer.request(0), None);
//! // it did
//! if pacer.picture(16_667) {
//!     while let Some(window) = pacer.next_window() {
//!         // Ui::tick, Ui::take_damage, Ui::paint
//!         pacer.moves(window, true);
//!     }
//!     pacer.end(20_667);
//! }
//! // 4 ms of painting, 4 ms of rest
//! assert_eq!(pacer.request(20_667), Some(24_667));
//! ```

use alloc::vec::Vec;

/// A moment, in microseconds from any point; it never goes back.
pub type Micros = u64;

/// What a window waits for, once something in it moves or not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    /// Nothing moves: until [`crate::Ui::next_wake`], or an input.
    Sleep,
    /// The next picture of the display ([`Pacer::request`]), with a timer behind
    /// it in case it does not come: at the end of these milliseconds the host
    /// calls [`Pacer::timer`].
    Picture {
        /// Milliseconds.
        late: u32,
    },
    /// The display does not tell, or nobody sees the window: a timer of these
    /// milliseconds, again and again, and [`Pacer::timer`] at each.
    Timer {
        /// Milliseconds.
        ms: u32,
    },
}

struct Window<K> {
    key: K,
    moves: bool,
    hidden: bool,
    /// Time of a picture of its monitor; 0 when it is not known.
    each: Micros,
    /// When that was told.
    asked: Option<Micros>,
    /// When its next frame is, counted by the rate from `since` on.
    next: Option<Micros>,
    since: Micros,
    /// It is in the frame being painted.
    due: bool,
}

/// See the module. `K` tells the windows apart: a handle, or a number.
pub struct Pacer<K> {
    windows: Vec<Window<K>>,
    /// The display does not tell when it goes to a new picture.
    silent: bool,
    /// The host was asked to tell the next one.
    asked: bool,
    /// When the frame being painted began.
    painting: Option<Micros>,
    /// When the last one began, and the moment before which there is no other.
    last: Option<Micros>,
    rest: Micros,
    /// What the last one took.
    took: Micros,
    /// Frames too slow, close to each other, and until when the machine counts as slow.
    slow: u32,
    slow_until: Micros,
    /// How long that was, in milliseconds; 0 when it was not, or is long past.
    slow_for: u32,
    /// Frames in a row that were not too slow, with everything moving.
    fine: u32,
}

impl<K: Copy + PartialEq> Default for Pacer<K> {
    fn default() -> Pacer<K> {
        Pacer::new()
    }
}

impl<K: Copy + PartialEq> Pacer<K> {
    /// How often a frame is tried where the display does not tell: the shortest
    /// a timer of Windows takes, which comes at each step of the clock of the
    /// system, about 16 ms.
    pub const TIMER_MS: u32 = 10;
    /// How long a picture of the display may take to be told.
    pub const LATE_MS: u32 = 100;
    /// How often a window that nobody sees looks whether it is seen.
    pub const HIDDEN_MS: u32 = 250;
    /// How long the rate of a monitor is believed: a window goes to another.
    pub const RATE_MS: u32 = 1000;
    /// The longest time between two frames that still is a movement: 12 a second,
    /// as many as a drawn film has (our choice).
    pub const SLOWEST_MS: u32 = 83;
    /// Frames slower than that for the machine to be slow, with fewer than
    /// [`Pacer::SMOOTH_FRAMES`] between them. One alone may be a large window that opens.
    pub const SLOW_FRAMES: u32 = 3;
    /// Frames that are not too slow, one after the other, for the slow ones before
    /// them not to count: half a second at 60 a second. Fewer say nothing: a large menu that
    /// opens in two slow frames has the ripple of its button in quick ones.
    pub const SMOOTH_FRAMES: u32 = 30;
    /// How long before it is tried again; twice as long each time that it is slow
    /// again, up to [`Pacer::SLOW_MOST_MS`].
    pub const SLOW_FOR_MS: u32 = 5000;
    /// The longest time before it is tried again.
    pub const SLOW_MOST_MS: u32 = 300_000;
    /// Frames that are not too slow, one after the other, for what was before to be
    /// forgotten: 5 seconds of movement at 60 a second.
    pub const FINE_FRAMES: u32 = 300;
    /// A window that takes every picture and gets ahead of the rate of its monitor by
    /// half a picture in no less than this time is not on a faster display: the
    /// rate was told as a whole number, 59 for 59.94.
    const ROUNDED_MS: u32 = 400;

    /// No window, and a display that tells.
    pub const fn new() -> Pacer<K> {
        Pacer { windows: Vec::new(), silent: false, asked: false, painting: None, last: None, rest: 0, took: 0, slow: 0, slow_until: 0, slow_for: 0, fine: 0 }
    }

    // ----- what the host tells -----

    /// Something moves in a window ([`crate::Ui::needs_paint`]), or nothing does.
    /// To be told after everything that changed it, and after each paint: a
    /// window that was given to be painted waits for nothing until then.
    pub fn moves(&mut self, key: K, on: bool) {
        self.window(key).moves = on;
    }

    /// Nobody can see a window, or somebody can.
    pub fn hidden(&mut self, key: K, on: bool) {
        self.window(key).hidden = on;
    }

    /// Pictures a second of the monitor of a window; `None` when it is not known,
    /// and then the window takes every frame.
    pub fn monitor(&mut self, key: K, hz: Option<u32>, now: Micros) {
        let window = self.window(key);
        // 1 is what a system says of a monitor it does not know
        window.each = hz.filter(|hz| *hz > 1).map_or(0, |hz| 1_000_000 / Micros::from(hz));
        window.asked = Some(now);
    }

    /// The rate of the monitor of a window is not known, or is old.
    pub fn wants_monitor(&self, key: K, now: Micros) -> bool {
        self.windows.iter().find(|w| w.key == key).and_then(|w| w.asked).is_none_or(|at| now.saturating_sub(at) >= ms(Self::RATE_MS))
    }

    /// A window is not there any more.
    pub fn gone(&mut self, key: K) {
        self.windows.retain(|w| w.key != key);
    }

    /// Whether the display tells when it goes to a new picture.
    pub fn display(&mut self, tells: bool) {
        self.silent = !tells;
        self.asked &= tells;
    }

    fn window(&mut self, key: K) -> &mut Window<K> {
        let at = self.windows.iter().position(|w| w.key == key).unwrap_or_else(|| {
            self.windows.push(Window { key, moves: false, hidden: false, each: 0, asked: None, next: None, since: 0, due: false });
            self.windows.len() - 1
        });
        &mut self.windows[at]
    }

    // ----- what it answers -----

    /// What a window waits for now.
    pub fn ask(&self, key: K) -> Ask {
        match self.windows.iter().find(|w| w.key == key).filter(|w| w.moves) {
            None => Ask::Sleep,
            Some(w) if w.hidden => Ask::Timer { ms: Self::HIDDEN_MS },
            Some(_) if self.silent => Ask::Timer { ms: Self::TIMER_MS },
            Some(_) => Ask::Picture { late: Self::LATE_MS },
        }
    }

    /// The moment from which the next picture of the display is a frame, for the
    /// host to have it told, by [`Pacer::picture`]. `Some` once for each frame:
    /// `None` when it was asked already, when nothing moves, and while a frame is
    /// painted, whose end is to be known first.
    pub fn request(&mut self, now: Micros) -> Option<Micros> {
        if self.asked || self.silent || self.painting.is_some() || !self.windows.iter().any(|w| w.moves && !w.hidden) {
            return None;
        }
        self.asked = true;
        Some(self.rest.max(now))
    }

    /// The display goes to a new picture. True when a frame begins: then the host
    /// paints each [`Pacer::next_window`] and tells the [`Pacer::end`].
    pub fn picture(&mut self, now: Micros) -> bool {
        self.asked = false;
        self.begin(now)
    }

    /// The timer of a window came ([`Pacer::ask`]). True when a frame begins, as
    /// in [`Pacer::picture`].
    pub fn timer(&mut self, now: Micros) -> bool {
        let old = |t: Micros| now.saturating_sub(t) >= ms(Self::LATE_MS);
        // the display told nothing: what was asked is lost
        if !self.silent && !(self.last.is_none_or(old) && old(self.rest)) {
            return false;
        }
        self.asked = false;
        self.begin(now)
    }

    fn begin(&mut self, now: Micros) -> bool {
        // a frame inside another is of a program that runs its messages while it paints
        if self.painting.is_some() || now < self.rest {
            return false;
        }
        let mut any = false;
        for w in self.windows.iter_mut().filter(|w| w.moves && !w.hidden) {
            if w.takes(now, ms(Self::ROUNDED_MS)) {
                (w.due, any) = (true, true);
            }
        }
        if any {
            (self.painting, self.last) = (Some(now), Some(now));
        }
        any
    }

    /// The next window of the frame that began.
    pub fn next_window(&mut self) -> Option<K> {
        let w = self.windows.iter_mut().find(|w| w.due)?;
        (w.due, w.moves) = (false, false);
        Some(w.key)
    }

    /// Everything of the frame was painted.
    pub fn end(&mut self, now: Micros) {
        let Some(start) = self.painting.take() else { return };
        self.windows.iter_mut().for_each(|w| w.due = false);
        let took = now.saturating_sub(start);
        // one much longer than the one before it is something that happened: a file
        // that was read, or a machine that slept
        self.rest = now + took.min(self.took.max(ms(Self::SLOWEST_MS)));
        self.took = took;
        if start < self.slow_until {
            // only what is busy moves: it does not tell how the rest would be
            return;
        }
        // with the rest, this is how long one frame stays
        if 2 * took > ms(Self::SLOWEST_MS) {
            (self.slow, self.fine) = (self.slow + 1, 0);
        } else {
            self.fine = self.fine.saturating_add(1);
            if self.fine >= Self::SMOOTH_FRAMES {
                self.slow = 0;
            }
            if self.fine >= Self::FINE_FRAMES {
                self.slow_for = 0;
            }
        }
        if self.slow >= Self::SLOW_FRAMES {
            self.slow_for = (self.slow_for * 2).clamp(Self::SLOW_FOR_MS, Self::SLOW_MOST_MS);
            (self.slow, self.slow_until) = (0, now + ms(self.slow_for));
        }
    }

    /// What has an end should go to it at once: to be told to each tree with
    /// [`crate::Ui::hurry`] before it is painted.
    pub fn is_slow(&self, now: Micros) -> bool {
        now < self.slow_until
    }
}

const fn ms(v: u32) -> Micros {
    v as Micros * 1000
}

impl<K> Window<K> {
    /// Whether it is painted in the frame that begins `now`; then its next one is
    /// a picture of its monitor later.
    fn takes(&mut self, now: Micros, rounded: Micros) -> bool {
        let Some(next) = self.next else {
            (self.next, self.since) = (Some(now + self.each), now);
            return true;
        };
        // the nearest frame is taken, which may be a little before
        if now + self.each / 2 < next {
            let every = now.saturating_sub(core::mem::replace(&mut self.since, now)) >= rounded;
            if every {
                self.next = Some(now + self.each);
            }
            return every;
        }
        // counted from the last one, so that the average is right; not after a pause
        if now > next + self.each {
            (self.next, self.since) = (Some(now + self.each), now);
        } else {
            self.next = Some(next + self.each);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A window: the rate its monitor tells, and what a paint of it takes.
    #[derive(Clone, Copy)]
    struct Sim {
        hz: Option<u32>,
        cost: Micros,
        hidden: bool,
    }

    const fn window(hz: u32, cost: Micros) -> Sim {
        Sim { hz: Some(hz), cost, hidden: false }
    }

    struct Seen {
        /// When each window was painted.
        frames: Vec<Vec<Micros>>,
        /// Share of the thread that painted, in thousandths.
        busy: u64,
        slow: bool,
    }

    impl Seen {
        fn rate(&self, window: usize) -> f64 {
            self.frames[window].len() as f64 / SECONDS as f64
        }
    }

    const SECONDS: u64 = 10;

    /// Ten seconds of a thread with a display of `hz`, or one that does not tell
    /// and a timer at the steps of a clock of 15.6 ms.
    fn run(hz: Option<f64>, windows: &[Sim]) -> Seen {
        let mut pacer = Pacer::new();
        pacer.display(hz.is_some());
        let mut seen = Seen { frames: windows.iter().map(|_| Vec::new()).collect(), busy: 0, slow: false };
        for (i, w) in windows.iter().enumerate() {
            pacer.monitor(i, w.hz, 0);
            pacer.hidden(i, w.hidden);
            pacer.moves(i, true);
        }
        let (mut now, mut last) = (0, 0);
        while now < SECONDS * 1_000_000 {
            // the first picture from the moment asked on, or the next step of the clock
            let (step, after) = match hz {
                Some(hz) => (1e6 / hz, pacer.request(now)),
                None => (15_625.0, windows.iter().enumerate().any(|(i, _)| pacer.ask(i) == Ask::Timer { ms: Pacer::<usize>::TIMER_MS }).then_some(now)),
            };
            let Some(after) = after else { break };
            let mut n = ((after as f64 / step) as u64).max(last + 1);
            // with a little of the noise measured on a real one
            let at = |n: u64| (n as f64 * step) as Micros + n * 7 % 5 * 150;
            while at(n) < after {
                n += 1;
            }
            (now, last) = (at(n), n);
            if !(if hz.is_some() { pacer.picture(now) } else { pacer.timer(now) }) {
                continue;
            }
            let start = now;
            while let Some(i) = pacer.next_window() {
                assert!(!windows[i].hidden, "a hidden window was painted");
                seen.frames[i].push(now);
                now += windows[i].cost;
                pacer.moves(i, true);
                assert_eq!(pacer.request(now), None, "asked before the end");
            }
            pacer.end(now);
            seen.busy += now - start;
            seen.slow |= pacer.is_slow(now);
        }
        seen.busy = seen.busy * 1000 / now.max(1);
        seen
    }

    #[test]
    fn a_window_takes_the_frames_of_its_monitor() {
        for display in [59.94f64, 60.0, 75.0, 144.0, 165.0, 240.0] {
            for monitor in [60u32, 75, 144, 165, 240] {
                let want = display.min(f64::from(monitor));
                let rate = run(Some(display), &[window(monitor, 200)]).rate(0);
                assert!((rate - want).abs() <= want * 0.01 + 0.2, "display {display}, monitor {monitor}: {rate}");
            }
        }
        // two windows, each on its own monitor
        let seen = run(Some(165.0), &[window(165, 300), window(60, 300)]);
        assert!((seen.rate(0) - 165.0).abs() < 2.0 && (seen.rate(1) - 60.0).abs() < 1.0, "{} {}", seen.rate(0), seen.rate(1));
    }

    #[test]
    fn a_monitor_that_does_not_tell_takes_every_frame() {
        for hz in [None, Some(0), Some(1)] {
            let seen = run(Some(144.0), &[Sim { hz, cost: 100, hidden: false }]);
            assert!((seen.rate(0) - 144.0).abs() < 2.0, "{hz:?}: {}", seen.rate(0));
        }
    }

    #[test]
    fn what_moves_takes_at_most_half_of_the_thread() {
        for display in [Some(60.0), Some(75.0), Some(144.0), Some(165.0), Some(240.0), None] {
            for cost in [0, 1, 2, 4, 8, 12, 16, 25, 40, 80].map(|c| c * 1000) {
                for count in [1u64, 4, 9] {
                    let windows: Vec<Sim> = (0..count).map(|_| window(display.unwrap_or(60.0) as u32, cost / count)).collect();
                    let seen = run(display, &windows);
                    assert!(seen.busy <= 505, "display {display:?}, {cost} us in {count} windows: {} of the thread", seen.busy);
                    // and no less than it could: a frame, its rest, and at most a picture more
                    let step = 1e6 / display.unwrap_or(64.0);
                    let least = 1e6 / (2.0 * (cost / count * count) as f64 + 2.1 * step);
                    for i in 0..count as usize {
                        assert!(seen.rate(i) >= least, "display {display:?}, {cost} us in {count} windows: {} a second, not {least}", seen.rate(i));
                    }
                }
            }
        }
    }

    #[test]
    fn a_cheap_frame_loses_none() {
        for display in [60.0, 75.0, 144.0, 165.0, 240.0] {
            // a little less than half of a picture
            let cost = (1e6 / display * 0.4) as Micros;
            let rate = run(Some(display), &[window(display as u32, cost)]).rate(0);
            assert!(rate > display * 0.97, "{rate} of {display}");
        }
    }

    #[test]
    fn a_hidden_window_stands_still() {
        let hidden = Sim { hidden: true, ..window(60, 40_000) };
        let seen = run(Some(60.0), &[hidden, window(60, 500)]);
        assert!(seen.frames[0].is_empty() && seen.rate(1) > 59.0);
        // alone, nothing is even asked of the display
        assert_eq!(run(Some(60.0), &[hidden]).busy, 0);
        let mut pacer = Pacer::new();
        pacer.moves(7, true);
        assert_eq!(pacer.ask(7), Ask::Picture { late: 100 });
        pacer.hidden(7, true);
        assert_eq!((pacer.ask(7), pacer.request(0)), (Ask::Timer { ms: 250 }, None));
        pacer.hidden(7, false);
        pacer.moves(7, false);
        assert_eq!((pacer.ask(7), pacer.request(0)), (Ask::Sleep, None));
    }

    #[test]
    fn only_a_machine_that_shows_jumps_is_slow() {
        for cost in [0, 5_000, 20_000, 40_000] {
            assert!(!run(Some(60.0), &[window(60, cost)]).slow, "{cost}");
        }
        assert!(run(Some(60.0), &[window(60, 45_000)]).slow);
        assert!(run(Some(60.0), &[window(60, 12_000); 4]).slow, "all the windows count");
        // one slow frame alone is a window that opened, and a slow machine is tried again
        let mut pacer = Pacer::new();
        let mut now = 0;
        let mut frame = |cost: Micros| {
            pacer.moves(1, true);
            now += 1_000_000;
            assert!(pacer.picture(now) && pacer.next_window() == Some(1) && pacer.next_window().is_none());
            now += cost;
            pacer.end(now);
            (pacer.is_slow(now), pacer.is_slow(now + 6_000_000))
        };
        let slow = [200_000, 1_000, 200_000, 1_000, 1_000].map(&mut frame);
        assert!(slow.iter().all(|s| !s.0));
        // a second of smooth movement, and they are forgotten
        assert!((0..60).all(|_| !frame(1_000).0));
        // the menus of a slow machine: two frames too slow, and some quick ones
        let slow = [60_000, 60_000, 1_000, 1_000, 60_000, 1_000].map(&mut frame);
        assert_eq!(slow.map(|s| s.0), [false, false, false, false, true, true]);
        assert!(slow.iter().all(|s| !s.1));
    }

    #[test]
    fn a_rate_told_as_a_whole_number_loses_no_picture() {
        for (display, told) in [(59.94, 59), (59.94, 60), (119.88, 119), (143.86, 143), (74.97, 74), (29.97, 29), (23.976, 23), (239.76, 239)] {
            let step = (1e6 / display) as Micros;
            let seen = run(Some(display), &[window(told, 1000)]);
            let gaps = seen.frames[0].windows(2).filter(|w| w[1] - w[0] > step * 3 / 2).count();
            assert_eq!(gaps, 0, "display {display}, told {told}");
        }
    }

    #[test]
    fn a_frame_that_took_for_ever_stops_nothing() {
        let mut pacer = Pacer::new();
        let mut frame = |now: Micros, cost: Micros| {
            pacer.moves(1, true);
            assert!(pacer.picture(now) && pacer.next_window() == Some(1));
            pacer.moves(1, true);
            pacer.end(now + cost);
            pacer.request(now + cost).unwrap() - now - cost
        };
        assert_eq!(frame(0, 16_000), 16_000);
        // the machine slept while it painted
        let hour = 3_600_000_000;
        assert_eq!(frame(100_000, hour), 83_000);
        assert_eq!(frame(2 * hour, 16_000), 16_000);
        // where every frame is as long, the program still gets its half
        assert_eq!(frame(3 * hour, 300_000), 83_000);
        assert_eq!(frame(3 * hour + 1_000_000, 300_000), 300_000);
        let mut pacer = Pacer::new();
        pacer.moves(1, true);
        assert!(pacer.picture(0) && pacer.next_window() == Some(1));
        pacer.moves(1, true);
        pacer.end(hour);
        assert!(pacer.timer(hour + 200_000), "the timer behind it");
    }

    #[test]
    fn a_machine_that_stays_slow_is_tried_less_and_less() {
        let mut pacer = Pacer::new();
        let mut now = 0;
        // some frames of a cost; how long the machine counts as slow after them, in seconds
        let mut frames = |after: Micros, count: usize, cost: Micros| {
            now += after;
            for _ in 0..count {
                pacer.moves(1, true);
                now += 200_000;
                assert!(pacer.picture(now) && pacer.next_window() == Some(1));
                now += cost;
                pacer.end(now);
            }
            (0..1000).take_while(|s| pacer.is_slow(now + s * 1_000_000)).count() as u64
        };
        let minutes = 60_000_000;
        // a menu now and then, on a machine that cannot show it, with a hover between them
        let menus: Vec<u64> = (0..8).map(|_| {
            frames(minutes * 6, 20, 5_000);
            frames(0, 3, 150_000)
        }).collect();
        assert_eq!(menus, [5, 10, 20, 40, 80, 160, 300, 300]);
        // what is painted while nothing moves tells nothing
        assert_eq!(frames(0, 9, 150_000), 297);
        assert_eq!(frames(0, 400, 5_000), 215);
        // it was busy, and is not any more
        assert_eq!(frames(minutes * 6, 300, 5_000), 0);
        assert_eq!(frames(0, 3, 150_000), 5);
    }

    #[test]
    fn a_display_that_goes_silent_is_noticed() {
        let mut pacer = Pacer::new();
        pacer.moves('a', true);
        assert_eq!(pacer.request(0), Some(0));
        // nothing comes: the timer behind it
        assert!(!pacer.timer(50_000));
        assert!(pacer.timer(100_000));
        assert_eq!(pacer.next_window(), Some('a'));
        pacer.moves('a', true);
        pacer.end(101_000);
        assert_eq!(pacer.request(101_000), Some(102_000));
        assert!(pacer.picture(110_000));
        // the timer inside of a frame, and one frame inside another
        assert!(!pacer.timer(400_000) && !pacer.picture(400_000));
        pacer.gone('a');
        assert_eq!(pacer.next_window(), None);
        pacer.end(410_000);
        assert_eq!((pacer.request(500_000), pacer.ask('a')), (None, Ask::Sleep));
        // where it never tells
        pacer.display(false);
        pacer.moves('b', true);
        assert_eq!((pacer.ask('b'), pacer.request(900_000)), (Ask::Timer { ms: 10 }, None));
        assert!(pacer.timer(900_000));
    }
}
