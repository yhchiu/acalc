//! Opt-in Xvfb measurements at 1x DPI, 14-point desktop sizes and 100% zoom.
use super::*;
use desktop::Window;

fn settled_rss(app: &App) -> String {
    std::thread::sleep(Duration::from_secs(1));
    let status = fs::read_to_string(format!("/proc/{}/status", app.child.id())).unwrap();
    status
        .lines()
        .find(|line| line.starts_with("VmRSS:"))
        .unwrap()
        .into()
}

#[test]
#[ignore = "requires Xvfb and a packaged release"]
fn release_metrics() {
    if std::env::var_os("ACALC_MEASURE").is_none() {
        return;
    }
    assert!(std::env::var_os("ACALC_TEST_BINARY").is_some());
    let profile = Profile::new("metrics");
    for sample in 0..=7 {
        let start = Instant::now();
        let (app, window) = launch(&profile);
        let elapsed = app.painted_at.duration_since(start);
        eprintln!(
            "sample={sample} ms={:.2} {}",
            elapsed.as_secs_f64() * 1000.,
            settled_rss(&app)
        );
        app.close(&window);
    }
}

fn xdotool(args: &[&str]) {
    assert!(Command::new("xdotool")
        .args(args)
        .status()
        .unwrap()
        .success());
}

fn switch(app: &mut App, window: &Window, index: usize) -> f64 {
    let Window::X11(id) = window else {
        panic!("use Xvfb")
    };
    let press = |x, y| {
        xdotool(&[
            "mousemove",
            "--window",
            &id.to_string(),
            &format!("{x}"),
            &format!("{y}"),
        ]);
        std::thread::sleep(Duration::from_millis(40));
        xdotool(&["mousedown", "1"]);
    };
    for (x, y) in [(16, 12), (48, 152)] {
        press(x, y);
        xdotool(&["mouseup", "1"]);
        std::thread::sleep(Duration::from_millis(60));
    }
    let (code, title) = TITLES[index];
    app.language = code.into();
    press(48, 68 + 25 * index);
    let start = Instant::now();
    xdotool(&["mouseup", "1"]);
    app.until("localized keypad", 5, || {
        if window.title().as_deref() != Some(title) {
            return None;
        }
        let image = window.capture()?;
        let elapsed = start.elapsed().as_secs_f64() * 1000.;
        // At rest the left side of the display is empty. Reject a frame
        // that still shows the language popup over the keypad.
        let closed = (33..80).all(|y| (10..100).all(|x| image.get_pixel(x, y)[0] > 180));
        (closed && keypad(&image)).then_some(elapsed)
    })
}

#[test]
#[ignore = "requires Xvfb and a packaged release"]
fn release_switch_metrics() {
    let Ok(kind) = std::env::var("ACALC_MEASURE") else {
        return;
    };
    assert!(std::env::var_os("ACALC_TEST_BINARY").is_some());
    let baseline = kind == "baseline";
    if !baseline {
        for sample in 0..=7 {
            let profile = Profile::new("first");
            let (mut app, window) = launch(&profile);
            eprintln!(
                "first={sample} ms={:.2} {}",
                switch(&mut app, &window, 1),
                settled_rss(&app)
            );
            app.close(&window);
        }
    }
    let profile = Profile::new("cycle");
    let (mut app, window) = launch(&profile);
    let Window::X11(id) = window else {
        panic!("use Xvfb")
    };
    assert_eq!(window.capture().unwrap().dimensions(), (316, 402));
    xdotool(&["windowfocus", &id.to_string()]);
    eprintln!("cycle=0 {}", settled_rss(&app));
    for round in 1..=20 {
        if !baseline {
            for index in [1, 2, 3, 4, 0] {
                eprintln!(
                    "switch={} ms={:.2}",
                    TITLES[index].0,
                    switch(&mut app, &window, index)
                );
            }
        }
        for (key, width) in [("ctrl+equal", 395), ("ctrl+0", 316)] {
            xdotool(&["key", key]);
            app.until("painted zoom change", 5, || {
                window.capture().filter(|i| i.width() == width && keypad(i))
            });
        }
        if [1, 5, 10, 15, 20].contains(&round) {
            eprintln!("cycle={round} {}", settled_rss(&app));
        }
    }
    app.close(&window);
}
