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
    runner: Option<crate::benchmark::Runner>,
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
        let ctx = egui::Context::default();
        crate::hud::fit(&ctx, renderer.size, window.scale_factor() as f32);
        let input = egui_winit::State::new(
            ctx.clone(),
            egui::ViewportId::ROOT,
            window.as_ref(),
            Some(window.scale_factor() as f32),
            window.theme(),
            None,
        );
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
        });
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(active) = &mut self.active else {
            return;
        };
        let window = &active.window;
        let _ = active.input.on_window_event(window, &event);
        let game = &mut self.game;
        match event {
            WindowEvent::CloseRequested => {
                if self.options.benchmark || self.options.frames.is_some() {
                    events.exit();
                    return;
                }
                game.request_close();
                if game.slots.exit == crate::save::ExitState::Ready {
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
                active.renderer.resize([s.width, s.height]);
                crate::hud::fit(
                    &active.ctx,
                    active.renderer.size,
                    window.scale_factor() as f32,
                );
            }
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                crate::hud::fit(&active.ctx, active.renderer.size, scale_factor as f32);
            }
            WindowEvent::CursorLeft { .. } => {
                game.cursor = glam::Vec2::NEG_ONE;
            }
            WindowEvent::Focused(false) => {
                game.cursor = glam::Vec2::NEG_ONE;
                game.keys.clear();
                game.tools.cancel();
                game.pan = false;
                game.orbit = false;
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(key) = event.physical_key {
                    if event.state == ElementState::Released {
                        game.keys.remove(&key);
                    } else if !event.repeat {
                        game.keys.insert(key);
                        if key == KeyCode::F11 {
                            let full = window
                                .fullscreen()
                                .is_none()
                                .then_some(Fullscreen::Borderless(None));
                            window.set_fullscreen(full);
                        } else {
                            game.key(key);
                        }
                    }
                }
            }
            WindowEvent::MouseInput { button, state, .. } => {
                let pressed = state == ElementState::Pressed;
                match button {
                    MouseButton::Left => game.mouse(pressed, active.renderer.size),
                    MouseButton::Middle => game.pan = pressed,
                    MouseButton::Right => game.orbit = pressed,
                    _ => {}
                }
            }
            WindowEvent::CursorMoved { position, .. } => game.motion(
                glam::vec2(position.x as f32, position.y as f32),
                active.renderer.size,
            ),
            WindowEvent::MouseWheel { delta, .. } => {
                let lines = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 / 64.,
                };
                if !game.tools.blocks_world(game.cursor) {
                    game.zoom(lines, active.renderer.size);
                }
            }
            WindowEvent::RedrawRequested => {
                let now = Instant::now();
                let dt = (now - active.last).as_secs_f64().clamp(0.00001, 0.1);
                active.last = now;
                if let Some(run) = &active.runner {
                    run.before_frame(game, dt);
                }
                game.tick(dt);
                let tick_ms = now.elapsed().as_secs_f64() * 1000.;
                let raw = active.input.take_egui_input(window);
                let output = game.draw(&mut active.renderer, &active.ctx, raw, None);
                active.input.handle_platform_output(window, output);
                if game.slots.exit == crate::save::ExitState::Ready {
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

pub fn run(game: Game, options: Options) {
    let events = EventLoop::new().expect("desktop event loop");
    events.set_control_flow(ControlFlow::Poll);
    events
        .run_app(&mut Desktop {
            game,
            options,
            active: None,
        })
        .expect("running Annex");
}
