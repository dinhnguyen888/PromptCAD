mod gpu;
mod selection;
use acadrust::{
    CadDocument, DwgReader, DxfReader,
    render::{CompileOptions, Scene, View, compile},
};
use gpu::Gpu;
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Instant,
};
use winit::{
    application::ApplicationHandler,
    event::{MouseButton, MouseScrollDelta, WindowEvent},
    event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy},
    keyboard::{Key, NamedKey},
    window::{Window, WindowId},
};

fn read(path: &Path) -> Result<CadDocument, Box<dyn std::error::Error>> {
    let start = Instant::now();
    let doc = match path
        .extension()
        .and_then(|x| x.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "dwg" => DwgReader::from_file(path)?.read()?,
        "dxf" => DxfReader::from_file(path)?.read()?,
        _ => return Err("Chỉ nhận DWG hoặc DXF".into()),
    };
    let elapsed = start.elapsed();
    println!(
        "{} entities={} decode={elapsed:?}",
        path.display(),
        doc.entities().count()
    );
    Ok(doc)
}

fn scene(doc: &CadDocument, path: &Path) -> Scene {
    let mut options = CompileOptions::default();
    if let Some(dir) = path.parent() {
        options.resource_dirs.push(dir.into());
    }
    options.font_dirs.extend(
        ["C:/Windows/Fonts", "/usr/share/fonts/truetype/dejavu"]
            .into_iter()
            .map(PathBuf::from)
            .filter(|p| p.is_dir()),
    );
    let now = Instant::now();
    let result = compile(doc, &options);
    println!(
        "compile={:?} strokes={} fills={} glyphs={} skipped={} fallback={} missing_fonts={:?}",
        now.elapsed(),
        result.strokes.len(),
        result.fills.len(),
        result.glyphs.len(),
        result.skipped.len(),
        result.fallbacks.len(),
        result.missing_fonts
    );
    result
}
struct Drawing {
    doc: CadDocument,
    path: PathBuf,
    layer: usize,
}
impl Drawing {
    fn title(&self, s: &Scene) -> String {
        let l = self
            .doc
            .layers
            .iter()
            .nth(self.layer)
            .map(|l| format!("{} {}", l.name, if l.flags.off { "OFF" } else { "ON" }))
            .unwrap_or_default();
        let refs = self
            .doc
            .block_records
            .iter()
            .filter(|b| !b.xref_path.is_empty())
            .count();
        format!(
            "PromptCAD | {} | Tab/L: {l} | Font thiếu {} · Xref {refs} · Bỏ qua {} · Thay thế {} | Home: vừa khung",
            self.path.file_name().unwrap_or_default().to_string_lossy(),
            s.missing_fonts.len(),
            s.skipped.len(),
            s.fallbacks.len()
        )
    }
}
struct Loaded {
    token: Arc<AtomicBool>,
    result: Result<(Drawing, Scene), String>,
}
struct Benchmark {
    rebuild: bool,
    frame: u32,
    clock: Instant,
    samples: Vec<f64>,
}
impl Benchmark {
    fn advance(&mut self, gpu: &mut Gpu, el: &ActiveEventLoop) {
        if self.frame > 0 {
            self.samples
                .push(self.clock.elapsed().as_secs_f64() * 1000.);
        }
        if self.frame == 60 {
            self.samples.sort_by(f64::total_cmp);
            println!(
                "mode={} frames=60 median_ms={:.2} p95_ms={:.2}",
                if self.rebuild { "prepare" } else { "reuse" },
                self.samples[29],
                self.samples[56]
            );
            el.exit();
            return;
        }
        self.clock = Instant::now();
        gpu.last_cursor = None;
        gpu.zoom(if self.frame < 30 { 0.5 } else { -0.5 });
        if self.rebuild {
            gpu.prepared = false
        }
        self.frame += 1;
    }
}
struct App {
    bench: Option<Benchmark>,
    corner: Option<(f64, f64)>,
    gpu: Option<Gpu>,
    proxy: EventLoopProxy<Loaded>,
    initial: Option<PathBuf>,
    pending: Option<Arc<AtomicBool>>,
    drawing: Option<Drawing>,
    start: Option<Instant>,
}
const WELCOME: &str = "PromptCAD | Thả tệp DWG hoặc DXF vào cửa sổ";
impl App {
    fn cancel(&mut self) {
        self.corner = None;
        if let Some(t) = self.pending.take() {
            t.store(true, Ordering::Release);
        }
    }
    fn open(&mut self, path: PathBuf) {
        self.cancel();
        self.start = Some(Instant::now());
        self.gpu
            .as_ref()
            .unwrap()
            .window
            .set_title("PromptCAD | Đang mở… Esc để hủy");
        let token = Arc::new(AtomicBool::new(false));
        self.pending = Some(token.clone());
        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            let result = std::panic::catch_unwind(|| {
                let doc = read(&path).map_err(|e| e.to_string())?;
                if token.load(Ordering::Acquire) {
                    return Err("Đã hủy".into());
                }
                let s = scene(&doc, &path);
                Ok((
                    Drawing {
                        doc,
                        path,
                        layer: 0,
                    },
                    s,
                ))
            })
            .unwrap_or_else(|_| Err("Lỗi giải mã bản vẽ".into()));
            if !token.load(Ordering::Acquire) {
                let _ = proxy.send_event(Loaded { token, result });
            }
        });
    }
}
fn fit(g: &mut Gpu) {
    g.view = View::zoom_extents(&g.scene, g.config.width, g.config.height);
    g.window.request_redraw();
}
impl ApplicationHandler<Loaded> for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.gpu.is_some() {
            return;
        }
        let window = Arc::new(
            el.create_window(Window::default_attributes().with_title(WELCOME))
                .expect("window"),
        );
        self.gpu = Some(Gpu::new(window));
        if let Some(path) = self.initial.take() {
            self.open(path)
        }
    }
    fn user_event(&mut self, _: &ActiveEventLoop, msg: Loaded) {
        if msg.token.load(Ordering::Acquire) {
            return;
        }
        self.pending = None;
        let gpu = self.gpu.as_mut().unwrap();
        match msg.result {
            Ok((drawing, s)) => {
                gpu.window.set_title(&drawing.title(&s));
                self.drawing = Some(drawing);
                gpu.scene = s;
                gpu.renderer.set_selection([]);
                gpu.prepared = false;
                fit(gpu);
            }
            Err(e) => {
                self.start = None;
                gpu.window.set_title(&format!("PromptCAD | {e}"));
                eprintln!("{e}");
                if self.bench.is_some() {
                    std::process::exit(1)
                }
            }
        }
    }
    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        if let WindowEvent::DroppedFile(p) = event {
            self.open(p);
            return;
        }
        if let WindowEvent::KeyboardInput { ref event, .. } = event {
            if !event.state.is_pressed() || event.repeat {
                return;
            }
            if matches!(event.logical_key, Key::Named(NamedKey::Escape)) {
                self.cancel();
                self.start = None;
                let g = self.gpu.as_mut().unwrap();
                g.renderer.set_selection([]);
                g.prepared = false;
                g.dragging = false;
                g.window.set_title(
                    &self
                        .drawing
                        .as_ref()
                        .map(|d| d.title(&g.scene))
                        .unwrap_or(WELCOME.into()),
                );
                g.window.request_redraw();
                return;
            }
            if self.pending.is_some() {
                return;
            }
            let g = self.gpu.as_mut().unwrap();
            if let Some(d) = self.drawing.as_mut() {
                match event.logical_key.as_ref() {
                    Key::Named(NamedKey::Home) => fit(g),
                    Key::Named(NamedKey::Tab) => {
                        d.layer = (d.layer + 1) % d.doc.layers.iter().count().max(1)
                    }
                    Key::Character("l" | "L") => {
                        if let Some(l) = d.doc.layers.iter_mut().nth(d.layer) {
                            l.flags.off = !l.flags.off;
                        }
                        g.scene = scene(&d.doc, &d.path);
                        g.prepared = false;
                        g.renderer.set_selection([]);
                        g.window.request_redraw();
                    }
                    Key::Character("w" | "W") => {
                        self.corner = None;
                        self.drawing = None;
                        g.scene = compile(&CadDocument::new(), &Default::default());
                        g.renderer.set_selection([]);
                        g.prepared = false;
                        g.window.set_title(WELCOME);
                        fit(g);
                        return;
                    }
                    _ => return,
                }
                g.window.set_title(&d.title(&g.scene));
            }
            return;
        }
        let Some(gpu) = self.gpu.as_mut() else { return };
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => gpu.resize(size.width, size.height),
            WindowEvent::RedrawRequested => {
                if !gpu.redraw() {
                    return;
                }
                if self.pending.is_none() && self.drawing.is_some() {
                    if let Some(t) = self.start.take() {
                        println!("first redraw={:?}", t.elapsed());
                    }
                    if let Some(b) = self.bench.as_mut() {
                        b.advance(gpu, event_loop);
                    }
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let steps = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(delta) => (delta.y / 60.0) as f32,
                };
                gpu.zoom(steps);
            }
            WindowEvent::MouseInput {
                button: MouseButton::Right,
                state: winit::event::ElementState::Pressed,
                ..
            } => {
                if let Some(cursor) = gpu.last_cursor {
                    let p = gpu.world(cursor);
                    if let Some(a) = self.corner.take() {
                        let ids = selection::enclosed(&gpu.scene, a, p);
                        gpu.window
                            .set_title(&format!("PromptCAD | Đã chọn {} đối tượng", ids.len()));
                        gpu.renderer.set_selection(ids);
                        gpu.prepared = false;
                        gpu.window.request_redraw();
                    } else {
                        self.corner = Some(p);
                        gpu.window
                            .set_title("PromptCAD | Nhấp phải góc đối diện · Esc để hủy");
                    }
                }
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => {
                if state.is_pressed() {
                    gpu.dragging = true;
                    gpu.drag_moved = false;
                    gpu.press_cursor = gpu.last_cursor;
                } else {
                    let clicked = gpu.dragging && !gpu.drag_moved;
                    gpu.dragging = false;
                    gpu.press_cursor = None;
                    if clicked {
                        if let Some((x, y)) = gpu.last_cursor {
                            gpu.select_at(x, y);
                        }
                    }
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                if gpu.dragging {
                    if let Some((x, y)) = gpu.last_cursor {
                        if gpu.press_cursor.is_none() {
                            gpu.press_cursor = Some((x, y));
                        }
                        if let Some((px, py)) = gpu.press_cursor {
                            if (position.x - px).abs() + (position.y - py).abs() > 3.0 {
                                gpu.drag_moved = true;
                            }
                        }
                        gpu.pan(position.x - x, position.y - y);
                    }
                }
                gpu.last_cursor = Some((position.x, position.y));
            }
            _ => {}
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let mut first = args.next();
    let bench = match first.as_deref().and_then(|x| x.to_str()) {
        Some(mode @ ("--reuse" | "--prepare")) => {
            let rebuild = mode == "--prepare";
            first = Some(args.next().ok_or("Missing path")?);
            Some(Benchmark {
                rebuild,
                frame: 0,
                clock: Instant::now(),
                samples: vec![],
            })
        }
        _ => None,
    };
    if first.as_deref() == Some(std::ffi::OsStr::new("--inspect")) {
        let p = PathBuf::from(args.next().ok_or("Missing path")?);
        let doc = read(&p)?;
        scene(&doc, &p);
        return Ok(());
    }
    let el = EventLoop::<Loaded>::with_user_event().build()?;
    let mut app = App {
        bench,
        corner: None,
        proxy: el.create_proxy(),
        gpu: None,
        initial: first.map(Into::into),
        drawing: None,
        pending: None,
        start: None,
    };
    el.run_app(&mut app)?;
    Ok(())
}
