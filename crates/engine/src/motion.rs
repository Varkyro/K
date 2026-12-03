//! Movement read from pictures of a running program, taken while scripted input plays it (ROADMAP
//! R2.5): how fast something moves, how high it rises, how often the picture flashes. What moved
//! is found as the centre of the pixels that changed between two pictures, so it reads one thing
//! moving over a still background; a view that scrolls with the player changes most of the
//! picture and is left out rather than read as movement.

use crate::tools::web_common::Image;

/// A channel must move by more than this (out of 255) for a pixel to count as changed, so
/// dithering and compression noise don't.
const NOISE: u8 = 24;
/// A change over this share of the picture is the whole view moving, not one thing.
const WHOLE_VIEW: f64 = 0.25;
/// A change under this share of the picture is quiet (nothing happened between two pictures).
const QUIET: f64 = 0.0005;

/// How two pictures of the same size differ.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Change {
    /// The share of pixels that changed, 0..=1.
    pub fraction: f64,
    /// The centre of the changed pixels, in pixels from the top left; `None` when none changed.
    pub centre: Option<(f64, f64)>,
}

/// How `b` differs from `a`; `None` when they aren't the same size.
pub fn change(a: &Image, b: &Image) -> Option<Change> {
    if a.width != b.width || a.height != b.height || a.rgba.len() != b.rgba.len() || a.width == 0 {
        return None;
    }
    let width = a.width as usize;
    let (mut n, mut sx, mut sy) = (0u64, 0f64, 0f64);
    for (i, (p, q)) in a.rgba.as_chunks::<4>().0.iter().zip(b.rgba.as_chunks::<4>().0).enumerate() {
        if p[..3].iter().zip(&q[..3]).any(|(x, y)| x.abs_diff(*y) > NOISE) {
            n += 1;
            sx += (i % width) as f64;
            sy += (i / width) as f64;
        }
    }
    let total = (u64::from(a.width) * u64::from(a.height)).max(1) as f64;
    Some(Change { fraction: n as f64 / total, centre: (n > 0).then(|| (sx / n as f64, sy / n as f64)) })
}

/// A picture and when it was taken, in milliseconds from the start of the input.
pub struct Frame {
    pub at_ms: u64,
    pub image: Image,
}

/// Where the moving thing was, between each two pictures: (seconds, x, y).
fn track(frames: &[Frame]) -> Vec<(f64, f64, f64)> {
    frames
        .windows(2)
        .filter_map(|pair| {
            let [a, b] = pair else { return None };
            let c = change(&a.image, &b.image)?;
            let (x, y) = c.centre.filter(|_| c.fraction >= QUIET && c.fraction <= WHOLE_VIEW)?;
            Some(((a.at_ms + b.at_ms) as f64 / 2000.0, x, y))
        })
        .collect()
}

/// Along which way a speed is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    Across,
    Down,
}

/// How fast the moving thing went along `axis`, in pixels a second (a least-squares line through
/// where it was). `None` without at least three places spanning a third of a second.
pub fn speed(frames: &[Frame], axis: Axis) -> Option<f64> {
    let points: Vec<(f64, f64)> = track(frames).into_iter().map(|(t, x, y)| (t, if axis == Axis::Across { x } else { y })).collect();
    let (first, last) = (points.first()?.0, points.last()?.0);
    if points.len() < 3 || last - first < 0.3 {
        return None;
    }
    let n = points.len() as f64;
    let (mt, mv) = (points.iter().map(|p| p.0).sum::<f64>() / n, points.iter().map(|p| p.1).sum::<f64>() / n);
    let var = points.iter().map(|(t, _)| (t - mt).powi(2)).sum::<f64>();
    (var > 0.0).then(|| (points.iter().map(|(t, v)| (t - mt) * (v - mv)).sum::<f64>() / var).abs())
}

/// How far the moving thing rose above where it started, in pixels. `None` without at least
/// three places.
pub fn rise(frames: &[Frame]) -> Option<f64> {
    let points = track(frames);
    let start = points.first()?.2;
    if points.len() < 3 {
        return None;
    }
    Some(points.iter().map(|(_, _, y)| start - y).fold(0.0, f64::max))
}

/// How often the picture changes after being still, a second: shots fired, flashes, blinks.
/// `None` over less than half a second.
pub fn rate(frames: &[Frame]) -> Option<f64> {
    let secs = (frames.last()?.at_ms.saturating_sub(frames.first()?.at_ms)) as f64 / 1000.0;
    if secs < 0.5 {
        return None;
    }
    let mut quiet = true;
    let mut bursts = 0u32;
    for pair in frames.windows(2) {
        let [a, b] = pair else { continue };
        let active = change(&a.image, &b.image).is_some_and(|c| c.fraction >= QUIET);
        if active && quiet {
            bursts += 1;
        }
        quiet = !active;
    }
    Some(f64::from(bursts) / secs)
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: u32 = 160;
    const H: u32 = 120;

    /// A dark picture with a light 8×8 square at (x, y).
    fn square(x: u32, y: u32) -> Image {
        let mut rgba = vec![20u8; (W * H * 4) as usize];
        for row in y..(y + 8).min(H) {
            for col in x..(x + 8).min(W) {
                let i = ((row * W + col) * 4) as usize;
                rgba[i..i + 3].copy_from_slice(&[230, 230, 230]);
            }
        }
        Image { width: W, height: H, rgba }
    }

    #[test]
    fn a_square_moving_right_is_read_at_its_speed() {
        // 6 px every 100 ms: 60 px/s.
        let frames: Vec<Frame> = (0..10).map(|i| Frame { at_ms: i * 100, image: square(10 + 6 * i as u32, 50) }).collect();
        let across = speed(&frames, Axis::Across).unwrap();
        assert!((across - 60.0).abs() < 3.0, "{across}");
        assert!(speed(&frames, Axis::Down).unwrap() < 3.0, "it didn't move down");
        let slower: Vec<Frame> = (0..10).map(|i| Frame { at_ms: i * 100, image: square(10 + 3 * i as u32, 50) }).collect();
        assert!(speed(&slower, Axis::Across).unwrap() < across, "half the steps read slower");
    }

    #[test]
    fn a_jump_is_read_as_its_height_and_a_scrolling_view_is_not_movement() {
        let ys = [90, 80, 70, 62, 58, 56, 58, 62, 70, 80, 90];
        let frames: Vec<Frame> = ys.iter().enumerate().map(|(i, y)| Frame { at_ms: i as u64 * 50, image: square(70, *y) }).collect();
        let height = rise(&frames).unwrap();
        assert!(height > 25.0 && height < 40.0, "it rose about 34 px: {height}");
        let scrolled: Vec<Frame> =
            (0..6u8).map(|i| Frame { at_ms: u64::from(i) * 100, image: Image { width: W, height: H, rgba: vec![i * 40; (W * H * 4) as usize] } }).collect();
        assert_eq!(speed(&scrolled, Axis::Across), None, "the whole picture changing isn't one thing moving");
    }

    #[test]
    fn flashes_are_counted_a_second() {
        // A flash every 4th picture at 100 ms: 2.5 a second.
        let frames: Vec<Frame> = (0..21).map(|i| Frame { at_ms: i * 100, image: if i % 4 == 1 { square(30, 30) } else { square(200, 200) } }).collect();
        let r = rate(&frames).unwrap();
        assert!((r - 2.5).abs() < 0.3, "{r}");
        assert_eq!(rate(&frames[..3]), None, "too short to say");
        assert_eq!(change(&square(0, 0), &Image { width: 1, height: 1, rgba: vec![0; 4] }), None, "different sizes don't compare");
    }
}
