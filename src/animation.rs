use eframe::egui::{self, ColorImage, TextureHandle, TextureOptions};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum AnimationKind {
    Idle,
    Hide,
    Show,
    Hole,
    HeadExercise,
    Eating,
}

impl AnimationKind {
    fn prefix(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Hide => "hide",
            Self::Show => "show",
            Self::Hole => "hole",
            Self::HeadExercise => "head_exercise",
            Self::Eating => "eating",
        }
    }

    fn subdirectory(self) -> Option<&'static str> {
        match self {
            Self::HeadExercise => Some("head_exercise"),
            Self::Eating => Some("eating"),
            _ => None,
        }
    }
}

#[derive(Clone)]
pub struct Frame {
    pub texture: TextureHandle,
    pub size: egui::Vec2,
}

#[derive(Clone, Copy, Debug)]
struct OneShotPlayback {
    kind: AnimationKind,
    repeat_count: u32,
    completed_repeats: u32,
}

pub struct AnimationSet {
    idle: Vec<Frame>,
    hide: Vec<Frame>,
    show: Vec<Frame>,
    hole: Vec<Frame>,
    head_exercise: Vec<Frame>,
    eating: Vec<Frame>,
    placeholder: Frame,
    frame_index: usize,
    last_tick: Instant,
    current_kind: Option<AnimationKind>,
    one_shot: Option<OneShotPlayback>,
    completed_one_shot: Option<AnimationKind>,
}

impl AnimationSet {
    pub fn load(ctx: &egui::Context, assets_root: impl AsRef<Path>) -> Self {
        let assets_root = assets_root.as_ref();
        let (root, high_dpi) = preferred_frame_root(assets_root);
        eprintln!(
            "animation: using {} frame assets from {}",
            if high_dpi { "2x" } else { "legacy" },
            root.display()
        );
        let placeholder = placeholder_frame(ctx);

        let mut idle = load_group(ctx, &root, AnimationKind::Idle, high_dpi);
        let mut hole = load_group(ctx, &root, AnimationKind::Hole, high_dpi);
        let mut hide = load_group(ctx, &root, AnimationKind::Hide, high_dpi);
        let mut show = load_group(ctx, &root, AnimationKind::Show, high_dpi);
        let mut head_exercise = load_group(ctx, &root, AnimationKind::HeadExercise, high_dpi);
        let mut eating = load_group(ctx, &root, AnimationKind::Eating, high_dpi);

        if idle.is_empty() {
            eprintln!(
                "animation: no idle PNG found under {}; using development placeholder",
                root.display()
            );
            idle.push(placeholder.clone());
        }
        if hole.is_empty() {
            eprintln!("animation: hole PNG missing; using the final idle frame");
            hole.push(idle.last().cloned().unwrap_or_else(|| placeholder.clone()));
        }
        if hide.is_empty() {
            eprintln!(
                "animation: hide PNGs missing; using a static hole frame so hide cannot stall"
            );
            hide.push(hole.last().cloned().unwrap_or_else(|| placeholder.clone()));
        }
        if show.is_empty() {
            eprintln!(
                "animation: show PNGs missing; using a static idle frame so show cannot stall"
            );
            show.push(idle.first().cloned().unwrap_or_else(|| placeholder.clone()));
        }
        if head_exercise.is_empty() {
            eprintln!(
                "animation: assets/pet/head_exercise PNGs missing; mapping head exercise to idle"
            );
            head_exercise = idle.clone();
        }
        if eating.is_empty() {
            eprintln!("animation: assets/pet/eating PNGs missing; mapping eating to idle");
            eating = idle.clone();
        }

        let max_canvas_size = [&idle, &hide, &show, &hole, &head_exercise, &eating]
            .into_iter()
            .flatten()
            .fold(egui::Vec2::ZERO, |size, frame| {
                egui::vec2(size.x.max(frame.size.x), size.y.max(frame.size.y))
            });

        eprintln!(
            "animation: loaded idle={}, hide={}, show={}, hole={}, head_exercise={}, eating={}; max canvas={}x{}",
            idle.len(),
            hide.len(),
            show.len(),
            hole.len(),
            head_exercise.len(),
            eating.len(),
            max_canvas_size.x,
            max_canvas_size.y
        );

        Self {
            idle,
            hide,
            show,
            hole,
            head_exercise,
            eating,
            placeholder,
            frame_index: 0,
            last_tick: Instant::now(),
            current_kind: None,
            one_shot: None,
            completed_one_shot: None,
        }
    }

    pub fn current(&self, requested_kind: AnimationKind) -> &Frame {
        let kind = self.effective_kind(requested_kind);
        let frames = self.frames(kind);
        if frames.is_empty() {
            return &self.placeholder;
        }
        &frames[self.frame_index.min(frames.len() - 1)]
    }

    pub fn advance(&mut self, requested_kind: AnimationKind, fps: u32, looping: bool) -> bool {
        let kind = self.effective_kind(requested_kind);
        self.reset_if_kind_changed(kind);

        if fps == 0 {
            return false;
        }

        let frame_duration = Duration::from_secs_f32(1.0 / fps as f32);
        if self.last_tick.elapsed() < frame_duration {
            return false;
        }

        let frames_len = self.frames(kind).len().max(1);
        if self.frame_index + 1 < frames_len {
            self.last_tick = Instant::now();
            self.frame_index += 1;
            return true;
        }

        if let Some(mut playback) = self.one_shot {
            self.last_tick = Instant::now();
            playback.completed_repeats += 1;
            if playback.completed_repeats >= playback.repeat_count {
                self.one_shot = None;
                self.completed_one_shot = Some(playback.kind);
                self.frame_index = 0;
                self.current_kind = Some(requested_kind);
                eprintln!(
                    "animation: completed {:?} after {} repeat(s)",
                    playback.kind, playback.repeat_count
                );
            } else {
                self.one_shot = Some(playback);
                self.frame_index = 0;
            }
            return true;
        }

        if looping {
            self.last_tick = Instant::now();
            self.frame_index = 0;
            true
        } else {
            self.frame_index = frames_len - 1;
            false
        }
    }

    /// Starts a temporary animation that repeats a complete frame sequence, then
    /// automatically returns to the kind requested by `current`/`advance`.
    pub fn play_once(&mut self, kind: AnimationKind, repeat_count: u32) {
        let repeat_count = repeat_count.max(1);
        self.one_shot = Some(OneShotPlayback {
            kind,
            repeat_count,
            completed_repeats: 0,
        });
        self.completed_one_shot = None;
        self.frame_index = 0;
        self.current_kind = Some(kind);
        self.last_tick = Instant::now();
        eprintln!(
            "animation: starting one-shot {:?} for {} repeat(s)",
            kind, repeat_count
        );
    }

    pub fn is_one_shot_playing(&self) -> bool {
        self.one_shot.is_some()
    }

    pub fn one_shot_kind(&self) -> Option<AnimationKind> {
        self.one_shot.map(|playback| playback.kind)
    }

    pub fn take_completed_one_shot(&mut self) -> Option<AnimationKind> {
        self.completed_one_shot.take()
    }

    pub fn canvas_size(&self, kind: AnimationKind) -> egui::Vec2 {
        self.frames(kind)
            .iter()
            .fold(egui::Vec2::ZERO, |size, frame| {
                egui::vec2(size.x.max(frame.size.x), size.y.max(frame.size.y))
            })
    }

    pub fn reset(&mut self) {
        self.one_shot = None;
        self.completed_one_shot = None;
        self.frame_index = 0;
        self.current_kind = None;
        self.last_tick = Instant::now();
    }

    pub fn is_last_frame(&self, kind: AnimationKind) -> bool {
        let len = self.frames(kind).len();
        len <= 1 || self.frame_index >= len - 1
    }

    pub fn has_multiple_frames(&self, kind: AnimationKind) -> bool {
        self.frames(kind).len() > 1
    }

    pub fn sequence_finished(&self, kind: AnimationKind, fps: u32) -> bool {
        let frame_duration = Duration::from_secs_f32(1.0 / fps.max(1) as f32);
        self.current_kind == Some(kind)
            && self.is_last_frame(kind)
            && self.last_tick.elapsed() >= frame_duration
    }

    fn effective_kind(&self, requested_kind: AnimationKind) -> AnimationKind {
        self.one_shot
            .map(|playback| playback.kind)
            .unwrap_or(requested_kind)
    }

    fn reset_if_kind_changed(&mut self, kind: AnimationKind) {
        if self.current_kind != Some(kind) {
            if let Some(previous) = self.current_kind {
                eprintln!("animation: kind changed from {previous:?} to {kind:?}; resetting");
            }
            self.frame_index = 0;
            self.last_tick = Instant::now();
            self.current_kind = Some(kind);
        }
    }

    fn frames(&self, kind: AnimationKind) -> &[Frame] {
        match kind {
            AnimationKind::Idle => &self.idle,
            AnimationKind::Hide => &self.hide,
            AnimationKind::Show => &self.show,
            AnimationKind::Hole => &self.hole,
            AnimationKind::HeadExercise => &self.head_exercise,
            AnimationKind::Eating => &self.eating,
        }
    }
}

fn preferred_frame_root(assets_root: &Path) -> (PathBuf, bool) {
    let high_dpi = assets_root.join("frames_2x");
    if high_dpi.is_dir() {
        (high_dpi, true)
    } else {
        (assets_root.join("pet"), false)
    }
}

fn load_group(ctx: &egui::Context, root: &Path, kind: AnimationKind, high_dpi: bool) -> Vec<Frame> {
    let mut paths = discover_paths(root, kind);
    paths.sort_by_key(|path| frame_sort_key(kind, path));
    paths
        .into_iter()
        .filter_map(|path| load_frame(ctx, &path, high_dpi))
        .collect()
}

fn frame_sort_key(kind: AnimationKind, path: &Path) -> (u8, String) {
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    let semantic_order = match kind {
        AnimationKind::HeadExercise if name.contains("center_01") => 0,
        AnimationKind::HeadExercise if name.contains("left_01") => 1,
        AnimationKind::HeadExercise if name.contains("left_02") => 2,
        AnimationKind::HeadExercise if name.contains("center_02") => 3,
        AnimationKind::HeadExercise if name.contains("right_01") => 4,
        AnimationKind::HeadExercise if name.contains("right_02") => 5,
        AnimationKind::HeadExercise if name.contains("center_03") => 6,
        _ => 4,
    };
    (semantic_order, name)
}

fn discover_paths(root: &Path, kind: AnimationKind) -> Vec<PathBuf> {
    if let Some(directory) = kind.subdirectory() {
        let preferred = discover_pngs_in_directory(&root.join(directory));
        if !preferred.is_empty() {
            return preferred;
        }
    }

    let prefix = kind.prefix();
    let mut paths = Vec::new();
    let single = root.join(format!("{prefix}.png"));
    if single.exists() {
        paths.push(single);
    }

    if let Ok(entries) = fs::read_dir(root) {
        for entry in entries.flatten() {
            let path = entry.path();
            let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
                continue;
            };
            if name.starts_with(&format!("{prefix}_")) && is_png(&path) {
                paths.push(path);
            }
        }
    }

    paths
}

fn discover_pngs_in_directory(directory: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(directory) else {
        return Vec::new();
    };
    entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_file() && is_png(path))
        .collect()
}

fn is_png(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("png"))
}

fn load_frame(ctx: &egui::Context, path: &Path, high_dpi: bool) -> Option<Frame> {
    let image = match image::open(path) {
        Ok(image) => image.to_rgba8(),
        Err(error) => {
            eprintln!("animation: failed to load {}: {error}", path.display());
            return None;
        }
    };
    let size = [image.width() as usize, image.height() as usize];
    let pixels = image.into_raw();
    let color_image = ColorImage::from_rgba_unmultiplied(size, &pixels);
    let texture = ctx.load_texture(path.to_string_lossy(), color_image, TextureOptions::LINEAR);
    let logical_scale = if high_dpi { 0.5 } else { 1.0 };
    Some(Frame {
        texture,
        size: egui::vec2(
            size[0] as f32 * logical_scale,
            size[1] as f32 * logical_scale,
        ),
    })
}

fn placeholder_frame(ctx: &egui::Context) -> Frame {
    let size = [160, 180];
    let mut pixels = vec![0_u8; size[0] * size[1] * 4];
    for y in 0..size[1] {
        for x in 0..size[0] {
            let dx = x as f32 - 80.0;
            let dy = y as f32 - 95.0;
            let body = (dx * dx) / 55.0_f32.powi(2) + (dy * dy) / 70.0_f32.powi(2) <= 1.0;
            let eye_l = (x as i32 - 60).pow(2) + (y as i32 - 78).pow(2) <= 18;
            let eye_r = (x as i32 - 100).pow(2) + (y as i32 - 78).pow(2) <= 18;
            let idx = (y * size[0] + x) * 4;
            if body {
                pixels[idx] = 248;
                pixels[idx + 1] = 190;
                pixels[idx + 2] = 89;
                pixels[idx + 3] = 230;
            }
            if eye_l || eye_r {
                pixels[idx] = 40;
                pixels[idx + 1] = 38;
                pixels[idx + 2] = 35;
                pixels[idx + 3] = 255;
            }
        }
    }
    let color_image = ColorImage::from_rgba_unmultiplied(size, &pixels);
    let texture = ctx.load_texture(
        "development-placeholder-pet",
        color_image,
        TextureOptions::LINEAR,
    );
    Frame {
        texture,
        size: egui::vec2(size[0] as f32, size[1] as f32),
    }
}
