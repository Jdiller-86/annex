//! Exercise the real winit window and render surface on a Windows desktop.
//! Keep the title and F11 changes out of the player's settings and slots.
use super::*;
use crate::settings::Settings;
use std::time::Duration;
use winit::platform::{
    pump_events::{EventLoopExtPumpEvents, PumpStatus},
    windows::EventLoopBuilderExtWindows,
};

#[test]
#[ignore = "opens a fullscreen game window and requires a Windows display"]
fn first_launch_and_both_f11_transitions() {
    let dir = std::env::temp_dir().join(format!("annex-first-screen-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("settings.json");
    let mut options = Options::parse();
    options.save_path = Some(dir.join("test.annex"));
    let mut app = Desktop::new(Game::new(&options), options);
    assert!(app.game.shell.title && app.game.fullscreen());
    let mut events = EventLoop::builder().with_any_thread(true).build().unwrap();
    events.set_control_flow(ControlFlow::Poll);
    for (pass, want) in [true, false, true].into_iter().enumerate() {
        if let Some(active) = &mut app.active {
            for state in [ElementState::Pressed, ElementState::Released] {
                active.key(&mut app.game, KeyCode::F11, state, false, false);
            }
            assert_eq!(Settings::read(&path).fullscreen, want);
        }
        let limit = Instant::now() + Duration::from_secs(45);
        let begin = app.active.as_ref().map_or(0, |a| a.frames);
        loop {
            assert!(Instant::now() < limit, "no presentation in pass {pass}");
            let status = events.pump_app_events(Some(Duration::from_millis(16)), &mut app);
            assert!(matches!(status, PumpStatus::Continue));
            if app.active.as_ref().is_some_and(|a| a.frames >= begin + 32) {
                break;
            }
        }
        let active = app.active.as_ref().unwrap();
        let size = active.window.inner_size();
        let display = active.window.fullscreen().is_some();
        println!(
            "Title pass {pass}: {size:?}, fullscreen {display}, {} frames",
            active.frames
        );
        assert_eq!(display, want);
        assert_eq!(app.game.fullscreen(), want);
        assert_eq!(active.renderer.size, [size.width, size.height]);
        assert!(active.layout_ready && app.game.rendered && app.game.shell.title);
        if display {
            assert_eq!(size, active.window.current_monitor().unwrap().size());
        }
        active.renderer.wait();
    }
    drop(app);
    std::fs::remove_dir_all(dir).unwrap();
}
