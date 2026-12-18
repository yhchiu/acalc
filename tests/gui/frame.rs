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
        dark[cell] += u64::from(brightness < 3 * 145);
        light[cell] += u64::from(brightness > 3 * 200);
        total[cell] += 1u64;
    }
    (0..6).all(|i| dark[i] * 1000 > total[i] && light[i] * 2 > total[i])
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
        for (x, _, pixel) in image.enumerate_pixels_mut() {
            if x >= w * 2 / 3 {
                *pixel = Rgb([255; 3]);
            }
        }
        assert!(!painted(&image));
    }
}
