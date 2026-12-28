//! 静止的页面不该重绘：真机上 814 帧连续 Charge、529 帧连续 Logs 的对照。
use skyward_ui::app::{App, Screen};

const W: u32 = 1220;
const H: u32 = 2656;
const PPD: f32 = 2.75;

/// 入场动画走完（2 s）之后，一分钟的静止时间不该有一帧。
fn settles(screen: Screen, name: &str) {
    let mut app = App::new(screen, W, H, PPD);
    for i in 0..250u64 {
        app.tick(i * 8);
        app.take_dirty();
    }
    let refreshes = app.refreshes();
    let mut dirty = 0;
    for i in 250..7750u64 {
        app.tick(i * 8);
        if app.take_dirty() {
            dirty += 1;
        }
    }
    assert_eq!(dirty, 0, "{name} drew {dirty} frames with nothing happening");
    assert_eq!(app.refreshes(), refreshes, "{name} laid itself out again while idle");
}

#[test]
fn idle_pages_draw_nothing() {
    settles(Screen::Home, "Home");
    settles(Screen::Charge, "Charge");
    settles(Screen::Logs, "Logs");
    settles(Screen::Settings, "Settings");
    settles(Screen::Advanced, "Advanced");
}
