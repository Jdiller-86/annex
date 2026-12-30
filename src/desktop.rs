use crate::{
    game::{Game, Options},
    render::Renderer,
};
use std::{sync::Arc, time::Instant};
use winit::{
    application::ApplicationHandler,
    dpi::PhysicalSize,
    event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{Fullscreen, Window, WindowId},
};

struct Desktop {
    options: Options,
    game: Game,
    active: Option<Active>,
}
struct Active {
    window: Arc<Window>,
    renderer: Renderer,
    input: egui_winit::State,
    ctx: egui::Context,
    last: Instant,
    frames: u64,
    occluded: bool,
    layout_ready: bool,
    runner: Option<crate::benchmark::Runner>,
}

pub(super) fn cancel_pointer(
    game: &mut Game,
    ctx: &egui::Context,
    raw: &mut egui::RawInput,
    lost_focus: bool,
) {
    game.lose_pointer();
    if lost_focus {
        game.keys.clear();
        game.tools.cancel();
    }
    // egui allows drags to outlive PointerGone. Disarm both the previous
    // frame and pending presses without generating a click on a HUD button.
    ctx.stop_dragging();
    ctx.input_mut(|input| input.pointer = Default::default());
    raw.events.retain(|event| {
        !matches!(
            event,
            egui::Event::PointerButton { .. } | egui::Event::PointerMoved(_)
        )
    });
}

pub(super) fn camera_button(game: &mut Game, button: MouseButton, pressed: bool, size: [u32; 2]) {
    let down = pressed && game.world_pointer(size);
    match button {
        MouseButton::Middle => game.hold_map(down),
        MouseButton::Right => game.right_button(down),
        _ => {}
    }
}

pub(super) fn wheel_lines(delta: MouseScrollDelta, native: f32) -> f32 {
    match delta {
        MouseScrollDelta::LineDelta(_, y) => y,
        MouseScrollDelta::PixelDelta(p) => p.y as f32 / (64. * native),
    }
}

pub(super) fn accept_key(
    game: &mut Game,
    key: KeyCode,
    state: ElementState,
    repeated_or_synthetic: bool,
    hud_focus: bool,
) -> bool {
    use KeyCode::*;
    // Always accept releases, including those synthesized on focus changes.
    if state == ElementState::Released {
        game.keys.remove(&key);
        return false;
    }
    #[cfg(feature = "households")]
    if game.household_typing() && key != F11 {
        return false;
    }
    if repeated_or_synthetic
        || (hud_focus && matches!(key, Space | ArrowDown | ArrowLeft | ArrowRight | ArrowUp))
    {
        return false;
    }
    if game.slots.award.is_some() {
        return matches!(key, Escape | Enter | NumpadEnter | Space | F11);
    }
    if game.slots.meeting.is_some() {
        return matches!(key, Escape | KeyU | KeyC | F11);
    }
    if game.tools.planner.rename.is_some() {
        return key == F11;
    }
    if game.slots.modal() {
        return matches!(key, Escape | F11);
    }
    if game.tools.pane == crate::tools::Pane::Transit && game.tools.lines.typing && key != F11 {
        // TextEdit owns letters, spaces and its own undo until it loses focus.
        return false;
    }
    game.keys.insert(key)
}

impl Active {
    fn key(
        &mut self,
        game: &mut Game,
        key: KeyCode,
        state: ElementState,
        repeated_or_synthetic: bool,
        consumed: bool,
    ) {
        if !accept_key(game, key, state, repeated_or_synthetic, consumed) {
            return;
        }
        match key {
            KeyCode::F11 => game.set_fullscreen(self.window.fullscreen().is_none()),
            KeyCode::F4 if self.runner.is_none() => game.tell(self.renderer.cycle_pacing()),
            _ => game.key(key),
        }
    }
}

impl ApplicationHandler for Desktop {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.active.is_some() {
            return;
        }
        let [w, h] = self.options.size;
        let attr = Window::default_attributes()
            .with_title("Annex")
            .with_fullscreen(
                self.options
                    .fullscreen
                    .unwrap_or(false)
                    .then_some(Fullscreen::Borderless(None)),
            )
            .with_window_icon(winit::window::Icon::from_rgba(crate::brand::rgba(64), 64, 64).ok())
            .with_inner_size(PhysicalSize::new(w, h))
            .with_min_inner_size(PhysicalSize::new(900, 600));
        let window = Arc::new(events.create_window(attr).expect("desktop window"));
        let size = window.inner_size();
        let mut renderer = pollster::block_on(Renderer::new(
            Some(window.clone()),
            [size.width, size.height],
            &self.game.land,
            self.options.vsync,
        ));
        if let Some(fps) = self.options.fps_limit {
            renderer.set_limit(fps);
            if renderer.pacing().limit().is_none() {
                eprintln!("Frame cap unavailable on this display. Using VSync.");
                self.game.tell("This display supports VSync only");
            }
        }
        let ctx = egui::Context::default();
        crate::hud::fit(&ctx, renderer.size, window.scale_factor() as f32);
        let mut input = egui_winit::State::new(
            ctx.clone(),
            egui::ViewportId::ROOT,
            window.as_ref(),
            Some(window.scale_factor() as f32),
            window.theme(),
            None,
        );
        input.egui_input_mut().focused = window.has_focus();
        let runner = self.options.benchmark.then(|| {
            let refresh = window
                .current_monitor()
                .and_then(|m| m.refresh_rate_millihertz());
            crate::benchmark::Runner::new(&mut self.game, &self.options, &mut renderer, refresh)
        });
        self.active = Some(Active {
            runner,
            window,
            renderer,
            input,
            ctx,
            last: Instant::now(),
            frames: 0,
            occluded: false,
            layout_ready: false,
        });
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(active) = &mut self.active else {
            return;
        };
        let window = &active.window;
        let game = &mut self.game;
        if (active.occluded || !active.input.egui_input().focused)
            && matches!(
                event,
                WindowEvent::CursorMoved { .. }
                    | WindowEvent::MouseInput { .. }
                    | WindowEvent::MouseWheel { .. }
                    | WindowEvent::KeyboardInput { .. }
            )
        {
            return;
        }
        // HUD hit rectangles are produced by the last draw. After a resize
        // require both a current layout and a fresh physical pointer position.
        if (!active.layout_ready || game.cursor == glam::Vec2::NEG_ONE)
            && matches!(
                event,
                WindowEvent::MouseInput { .. } | WindowEvent::MouseWheel { .. }
            )
        {
            return;
        }
        if let WindowEvent::MouseInput {
            button: button @ (MouseButton::Middle | MouseButton::Right),
            state,
            ..
        } = event
        {
            // The minimap also listens for drags. Camera buttons belong only
            // to a gesture that started in the world, even over a panel later.
            camera_button(
                game,
                button,
                state == ElementState::Pressed,
                active.renderer.size,
            );
            return;
        }
        let response = active.input.on_window_event(window, &event);
        if matches!(
            event,
            WindowEvent::CursorLeft { .. }
                | WindowEvent::Focused(false)
                | WindowEvent::Occluded(true)
                | WindowEvent::Resized(_)
                | WindowEvent::ScaleFactorChanged { .. }
        ) {
            cancel_pointer(
                game,
                &active.ctx,
                active.input.egui_input_mut(),
                matches!(
                    event,
                    WindowEvent::Focused(false) | WindowEvent::Occluded(true)
                ),
            );
        }
        match event {
            WindowEvent::CloseRequested => {
                if self.options.benchmark || self.options.frames.is_some() {
                    events.exit();
                    return;
                }
                game.request_close();
                if game.slots.exit == crate::save::ExitState::Ready {
                    game.finish_autosave();
                    events.exit();
                } else {
                    window.request_redraw();
                }
            }
            WindowEvent::Occluded(v) => {
                active.occluded = v;
                events.set_control_flow(if v {
                    ControlFlow::Wait
                } else {
                    ControlFlow::Poll
                });
            }
            WindowEvent::Resized(s) => {
                active.layout_ready = false;
                active.renderer.resize([s.width, s.height]);
                crate::hud::fit(
                    &active.ctx,
                    active.renderer.size,
                    window.scale_factor() as f32,
                );
            }
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                active.layout_ready = false;
                crate::hud::fit(&active.ctx, active.renderer.size, scale_factor as f32);
            }
            WindowEvent::KeyboardInput {
                event,
                is_synthetic,
                ..
            } => {
                if let PhysicalKey::Code(key) = event.physical_key {
                    active.key(
                        game,
                        key,
                        event.state,
                        event.repeat || is_synthetic,
                        response.consumed,
                    );
                }
            }
            WindowEvent::MouseInput {
                button: MouseButton::Left,
                state,
                ..
            } => {
                game.mouse(state == ElementState::Pressed, active.renderer.size);
            }
            WindowEvent::CursorMoved { position, .. } => game.motion_scaled(
                glam::vec2(position.x as f32, position.y as f32),
                active.renderer.size,
                window.scale_factor() as f32,
            ),
            WindowEvent::MouseWheel { delta, .. } => {
                let lines = wheel_lines(delta, window.scale_factor() as f32);
                game.zoom(lines, active.renderer.size);
            }
            WindowEvent::RedrawRequested => {
                if let Some(on) = game.shell.fullscreen.take() {
                    window.set_fullscreen(on.then_some(Fullscreen::Borderless(None)));
                }
                // Follow a changed interface size as well as the window.
                crate::hud::fit(
                    &active.ctx,
                    active.renderer.size,
                    window.scale_factor() as f32,
                );
                let now = Instant::now();
                let elapsed = (now - active.last).as_secs_f64();
                game.observe_frame(elapsed);
                let dt = elapsed.clamp(0.00001, 0.1);
                active.last = now;
                if let Some(run) = &mut active.runner {
                    run.before_frame(game, dt);
                }
                game.tick(dt);
                let tick_ms = now.elapsed().as_secs_f64() * 1000.;
                let raw = active.input.take_egui_input(window);
                let output = game.draw(&mut active.renderer, &active.ctx, raw, None);
                active.layout_ready = true;
                active.input.handle_platform_output(window, output);
                if game.slots.exit == crate::save::ExitState::Ready {
                    game.finish_autosave();
                    events.exit();
                    return;
                }
                active.frames += 1;
                if let Some(run) = &mut active.runner {
                    if run.after_frame(game, &mut active.renderer, now, tick_ms) {
                        events.exit();
                    }
                } else if self.options.frames.is_some_and(|n| active.frames >= n) {
                    active.renderer.wait();
                    println!(
                        "Window completed {} frames. {:?}",
                        active.frames, game.counts
                    );
                    events.exit();
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _: &ActiveEventLoop) {
        if let Some(active) = &self.active
            && !active.occluded
        {
            active.window.request_redraw();
        }
    }
}

impl Desktop {
    fn new(mut game: Game, mut options: Options) -> Self {
        // Timed runs and measurements open straight into the city.
        if !options.benchmark && options.frames.is_none() {
            let title = options.preset == crate::play::Start::Empty
                && options.framing.is_none()
                && options.pane == crate::tools::Pane::None
                && !options.load
                && !options.setup
                && !options.clean;
            game.begin_session(title);
            game.shell.display_override = options.fullscreen;
            options.fullscreen = Some(game.fullscreen());
        }
        Self {
            game,
            options,
            active: None,
        }
    }
}

pub fn run(game: Game, options: Options) {
    let mut app = Desktop::new(game, options);
    let events = EventLoop::new().expect("desktop event loop");
    events.set_control_flow(ControlFlow::Poll);
    events.run_app(&mut app).expect("running Annex");
}

#[cfg(all(test, windows))]
mod display_test;
