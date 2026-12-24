// SPDX-License-Identifier: MPL-2.0
// Adapted from acadrust/examples/render_view.rs by Hakan AK, revision fda4db0.
use super::*;
use acadrust::render::{Renderer, RendererConfig, View};
use std::sync::Arc;
use winit::window::Window;
fn anchor((x, y): (f64, f64), w: u32, h: u32, span: f64) -> (f64, f64) {
    let scale = span / h as f64;
    ((x - w as f64 / 2.) * scale, (h as f64 / 2. - y) * scale)
}
#[test]
fn cursor_stays_fixed() {
    let p = (650., 100.);
    let before = anchor(p, 800, 600, 120.);
    let after = anchor(p, 800, 600, 60.);
    let shift = anchor(p, 800, 600, 120. - 60.);
    assert_eq!(before, (after.0 + shift.0, after.1 + shift.1));
}
pub(super) struct Gpu {
    instance: wgpu::Instance,
    pub(super) window: Arc<Window>,
    pub(super) surface: wgpu::Surface<'static>,
    pub(super) device: wgpu::Device,
    pub(super) queue: wgpu::Queue,
    pub(super) config: wgpu::SurfaceConfiguration,
    pub(super) renderer: Renderer,
    pub(super) scene: acadrust::render::Scene,
    pub(super) view: View,
    pub(super) prepared: bool,
    pub(super) dragging: bool,
    pub(super) drag_moved: bool,
    pub(super) press_cursor: Option<(f64, f64)>,
    pub(super) last_cursor: Option<(f64, f64)>,
}

impl Gpu {
    pub(super) fn new(window: Arc<Window>) -> Self {
        let instance =
            wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle().with_env());
        let surface = instance
            .create_surface(Arc::clone(&window))
            .expect("create surface");
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            compatible_surface: Some(&surface),
            ..Default::default()
        }))
        .expect("GPU adapter");
        eprintln!("Adapter {:?}", adapter.get_info());
        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
                .expect("GPU device");
        let size = window.inner_size();
        let config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .expect("surface config");
        surface.configure(&device, &config);
        let renderer = Renderer::new(
            &device,
            &queue,
            &RendererConfig {
                format: config.format,
                ..RendererConfig::default()
            },
        );
        let scene = compile(&CadDocument::new(), &CompileOptions::default());
        let view = View::zoom_extents(&scene, config.width, config.height);
        Self {
            instance,
            window,
            surface,
            device,
            queue,
            config,
            renderer,
            scene,
            view,
            prepared: false,
            dragging: false,
            drag_moved: false,
            press_cursor: None,
            last_cursor: None,
        }
    }

    pub(super) fn select_at(&mut self, x: f64, y: f64) {
        let picked = self
            .scene
            .pick_screen(
                &self.view,
                (self.config.width, self.config.height),
                x,
                y,
                4.0,
            )
            .map(|source| source.selection_handle());
        self.renderer.set_selection(picked);
        self.window
            .set_title(&format!("PromptCAD | ID {picked:?} | Home · Tab · L · Esc"));
        self.prepared = false;
        self.window.request_redraw();
    }

    pub(super) fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);
        self.renderer.resize(&self.device, width, height);
        self.window.request_redraw();
    }

    pub(super) fn redraw(&mut self) -> bool {
        if !self.prepared {
            self.renderer.prepare(
                &self.device,
                &self.queue,
                &self.scene,
                &self.view,
                (self.config.width, self.config.height),
            );
            self.prepared = true;
        }
        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame)
            | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
            wgpu::CurrentSurfaceTexture::Lost => {
                match self.instance.create_surface(self.window.clone()) {
                    Ok(surface) => {
                        self.surface = surface;
                        self.resize(self.config.width, self.config.height);
                    }
                    Err(e) => self.window.set_title(&format!("PromptCAD | {e}")),
                }
                return false;
            }
            wgpu::CurrentSurfaceTexture::Outdated => {
                self.resize(self.config.width, self.config.height);
                return false;
            }
            wgpu::CurrentSurfaceTexture::Timeout => {
                self.window.request_redraw();
                return false;
            }
            wgpu::CurrentSurfaceTexture::Occluded | wgpu::CurrentSurfaceTexture::Validation => {
                return false;
            }
        };
        let target = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        self.renderer.render(
            &mut encoder,
            &target,
            &self.view,
            (self.config.width, self.config.height),
            &self.queue,
        );
        self.queue.submit(Some(encoder.finish()));
        self.queue.present(frame);
        true
    }

    pub(super) fn zoom(&mut self, steps: f32) {
        let old = self.view.height;
        let factor = 0.9_f64.powf(steps as f64);
        self.view.height = (self.view.height * factor).clamp(1e-3, 1e14);
        if let Some(p) = self.last_cursor {
            let (dx, dy) = anchor(
                p,
                self.config.width,
                self.config.height,
                old - self.view.height,
            );
            self.view.target.x += dx;
            self.view.target.y += dy;
        }
        self.window.request_redraw();
    }

    pub(super) fn pan(&mut self, dx_px: f64, dy_px: f64) {
        let pixels_y = self.config.height.max(1) as f64;
        let scale = self.view.height / pixels_y;
        self.view.target.x -= dx_px * scale;
        self.view.target.y += dy_px * scale;
        self.window.request_redraw();
    }
}

impl Gpu {
    pub fn world(&self, p: (f64, f64)) -> (f64, f64) {
        let (x, y) = anchor(p, self.config.width, self.config.height, self.view.height);
        (self.view.target.x + x, self.view.target.y + y)
    }
}
