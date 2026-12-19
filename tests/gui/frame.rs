use image::{Rgb, RgbImage};

/// GDI and the 24-bit Xvfb display both return top-down BGRX pixels.
pub fn from_bgrx(width: u32, height: u32, bytes: &[u8]) -> RgbImage {
    assert_eq!(bytes.len(), width as usize * height as usize * 4);
    let mut frame = RgbImage::new(width, height);
    for (dst, src) in frame.pixels_mut().zip(bytes.chunks_exact(4)) {
        *dst = Rgb([src[2], src[1], src[0]]);
    }
    frame
}

/// Look for labels on a light background across the keypad. Ignore the menu,
/// display and window edges so a border or a single message cannot pass.
pub fn painted(frame: &RgbImage) -> bool {
    let (w, h) = frame.dimensions();
    let mut black = [0; 6];
    let mut dark = [0; 6];
    let mut light = [0; 6];
    let mut total = [0; 6];
    for (x, y, color) in frame.enumerate_pixels() {
        if x < w / 20 || x >= w - w / 20 || y < h * 2 / 5 || y >= h - h / 20 {
            continue;
        }
        let cell = (3 * x / w + 3 * u32::from(y >= h * 7 / 10)) as usize;
        let [r, g, b] = color.0;
        let brightness = u32::from(r) + u32::from(g) + u32::from(b);
        black[cell] += u64::from(brightness < 3 * 10);
        dark[cell] += u64::from(brightness < 3 * 145);
        light[cell] += u64::from(brightness > 3 * 200);
        total[cell] += 1u64;
    }
    (0..6).all(|i| black[i] * 30 < total[i] && dark[i] * 1000 > total[i] && light[i] * 2 > total[i])
}

/// The blue equals key occupies the bottom-right corner in every mode.
/// Require a patch of color there even when the rest of the grid is visible.
pub fn equals_key(frame: &RgbImage) -> bool {
    let (w, h) = frame.dimensions();
    let mut blue = 0u64;
    for y in h * 86 / 100..h * 97 / 100 {
        for x in w * 90 / 100..w * 97 / 100 {
            let [r, g, b] = frame.get_pixel(x, y).0;
            if b.saturating_sub(r) > 75 && b > g {
                blue += 1;
            }
        }
    }
    blue * 1000 > u64::from(w) * u64::from(h)
}

/// Find two widely populated horizontal bands above the keys. Count occupied
/// bins rather than comparing glyph shapes or requiring exact coordinates.
pub fn bit_rows(frame: &RgbImage) -> bool {
    let (w, h) = frame.dimensions();
    if w < 64 || h < 64 {
        return false;
    }
    let mut first = None;
    for y in h / 5..h / 2 {
        let mut mask = 0u32;
        let mut ink = 0;
        for x in 0..w {
            let [r, g, b] = frame.get_pixel(x, y).0;
            if u32::from(r) + u32::from(g) + u32::from(b) < 3 * 180 {
                ink += 1;
                mask |= 1 << (32 * x / w);
            }
        }
        if mask.count_ones() >= 22 && ink * 2 < w && y - *first.get_or_insert(y) > h / 22 {
            return true;
        }
    }
    false
}

#[test]
fn bit_field_needs_two_bands_across_the_window() {
    for scale in [1, 2] {
        let mut image = RgbImage::from_pixel(576 * scale, 480 * scale, Rgb([242; 3]));
        for row in [140, 180] {
            assert!(!bit_rows(&image));
            for bit in 0..32 {
                image.put_pixel((bit * 18 + 9) * scale, row * scale, Rgb([110; 3]));
            }
        }
        assert!(bit_rows(&image));
    }
}

#[test]
fn rejects_blank_and_partially_drawn_windows_at_different_scales() {
    for scale in [1, 2] {
        let (w, h) = (300 * scale, 400 * scale);
        for gray in [0, 130, 255] {
            assert!(!painted(&RgbImage::from_pixel(w, h, Rgb([gray; 3]))));
        }
        let mut image = RgbImage::from_fn(w, h, |x, y| {
            let label = x % (60 * scale) < 5 * scale && y % (40 * scale) < 8 * scale;
            Rgb([if label { 55 } else { 245 }; 3])
        });
        assert!(painted(&image));
        assert!(!equals_key(&image));
        for (x, y, pixel) in image.enumerate_pixels_mut() {
            if x > w * 9 / 10 && y > h * 9 / 10 {
                *pixel = Rgb([12, 100, 200]);
            }
        }
        assert!(equals_key(&image));
        let mut clipped = image.clone();
        for (x, y, pixel) in clipped.enumerate_pixels_mut() {
            if x >= w * 4 / 5 || y >= h * 4 / 5 {
                *pixel = Rgb([0; 3]);
            }
        }
        assert!(!painted(&clipped));
        assert!(!bit_rows(&RgbImage::new(w, h)));
        for (x, _, pixel) in image.enumerate_pixels_mut() {
            if x >= w * 2 / 3 {
                *pixel = Rgb([255; 3]);
            }
        }
        assert!(!painted(&image));
    }
}
