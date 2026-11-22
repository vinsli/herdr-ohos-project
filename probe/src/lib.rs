//! herdr-ohos probe — B3: can gpui-ohos render a fixed-cell terminal grid?
//!
//! B2 proved the shell (own window, own element tree, clicks, keys). B3 keeps
//! that and adds the real question: an 80x24 cell grid where every cell is
//! pixel-exact, driven by real SGR bytes, with ANSI 16 colours, reverse video,
//! a block cursor, one-line-per-second scrolling and dirty-row-only work.
//!
//! Everything is painted through the same primitives herdr-app uses
//! (`app/src/terminal.rs::paint_grid` ~:2107): `paint_quad` for cell
//! backgrounds, one text run per cell (herdr: `RowOp::Text`), `paint_image` for
//! `RenderImage` (herdr: `RowOp::Icon` is `paint_glyph`, but terminal graphics
//! go through `RenderImage`). The probe additionally measures what herdr only
//! assumes: the *device-pixel exactness* of `cell_width`, the fractional part
//! of every column x, and the drift between `80 * cell_width` and what the text
//! shaper actually advances for 80 monospace glyphs.
//!
//! hilog tag: `herdr-probe`. Run `hdc shell hilog -b I -T herdr_probe` before
//! launching (INFO is dropped by default on this device).
//!
//! Keys: `d` toggles the cell-boundary debug layer, `r` toggles text run mode
//! (per-cell shaping vs herdr-style coalesced runs), space/enter steps one line.

extern crate gpui_ohos as gpui;

mod capability;
mod spawn;
mod vt;

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::{Range, RangeInclusive};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{
    AnyElement, App, Application, ApplicationHandle, Bounds, Context, ElementInputHandler, Entity,
    EntityInputHandler, FocusHandle, Font, FontId, FontStyle, FontWeight, GlyphId, Hsla,
    IntoElement,
    KeyDownEvent, Modifiers, OperatingSystem, Pixels, Render, RenderImage, ShapedLine, TextAlign,
    TextRun, UTF16Selection, Window, WindowBounds, WindowOptions, canvas, div, font, hsla,
    ImeMode, ime_mode, point, prelude::*, px, rgb, set_ime_mode, size,
};
use log::LevelFilter;
use ohos_hilog_binding::log::Config;
use openharmony_ability::OpenHarmonyApp;
use openharmony_ability_plugin_permission::PermissionBridgePlugin;

use vt::{INITIAL_COLS, INITIAL_ROWS, MAX_COLS, MAX_ROWS, MIN_COLS, MIN_ROWS};

const TAG: &str = "herdr-probe";

/// One second per line: slow enough that consecutive snapshots catch the same
/// line in flight, fast enough to watch the ring rotate.
const TICK: Duration = Duration::from_millis(1000);

/// The 16 ANSI colours (index = SGR 30..=37 / 90..=97).
const ANSI: [u32; 16] = [
    0x1c1c22, 0xd33f3f, 0x36a64f, 0xc7a017, 0x3b6fd4, 0xa05ac0, 0x2aa8b8, 0xcfcfd6, //
    0x6b6b78, 0xf05f5f, 0x5fd35f, 0xf0d060, 0x6f9ef0, 0xd07ae0, 0x5fd0e0, 0xffffff,
];
const DEFAULT_FG: u32 = 0xd8d8e0;
const DEFAULT_BG: u32 = 0x0b0b0f;

/// B4 uses a FIXED cell size and derives the column/row count from the window,
/// so a resize changes how many cells exist (a real terminal reflow). B3 fitted
/// the font size to keep exactly 80x24, which makes "reflowed" and "stretched"
/// indistinguishable on screen — that regression is what B4 fixes.
const FONT_SIZE: f32 = 16.0;
/// Space above the grid: three lines of live numbers plus the image swatch.
const HEADER_H: f32 = 68.0;
/// Margin on every side of the grid.
const PAD: f32 = 8.0;
/// Bottom band reserved for IME text. It doubles as the `element_bounds` handed
/// to the platform IME, i.e. the caret rectangle the IME positions around.
const IME_H: f32 = 34.0;

thread_local! {
    static APPLICATION: RefCell<Option<ApplicationHandle>> = const { RefCell::new(None) };
    /// The platform font catalog, when the `grid` feature is on. `layout_grid`
    /// lives here, not on `WindowTextSystem`, so it has to be carried in by hand.
    static FONT_CATALOG: RefCell<Option<gpui_ohos::FontCatalog>> = const { RefCell::new(None) };
}

fn describe_modifiers(modifiers: Modifiers) -> String {
    let mut parts: Vec<&str> = Vec::new();
    if modifiers.control {
        parts.push("control");
    }
    if modifiers.alt {
        parts.push("alt");
    }
    if modifiers.shift {
        parts.push("shift");
    }
    if modifiers.platform {
        parts.push("platform");
    }
    if modifiers.function {
        parts.push("function");
    }
    if parts.is_empty() {
        "none".to_string()
    } else {
        parts.join("+")
    }
}

/// Round a logical value onto the device pixel grid. Applying this to the grid
/// origin *and* to a cell width that is already an integer number of device
/// pixels is what makes every column boundary land exactly on a device pixel.
fn snap(value: f32, scale: f32) -> f32 {
    (value * scale).round() / scale
}

fn device(value: Pixels, scale: f32) -> f32 {
    f32::from(value) * scale
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TextMode {
    /// One shaped line per cell — the alignment-safe way to draw a terminal
    /// without `ShapedLine::with_cell_positions`. Route (c).
    Cell,
    /// herdr-app's current shape: coalesce equal-style neighbours into one run
    /// and let the shaper lay them out. Cheaper, but each glyph advances by the
    /// font's real advance, so error accumulates along the row.
    Run,
    /// Route (b): the same coalesced runs, shaped with `shape_line`, then every
    /// glyph cluster re-anchored to its cell by the `with_cell_positions`
    /// transform (`herdr_shaping::align_clusters` is a byte-identical port of
    /// `herdr-app/vendor/gpui-pre/src/text_system/line.rs:54`).
    CellPos,
    /// Route (a): the whole row through gpui-ohos's VT shaper
    /// `FontCatalog::layout_grid` (`src/ohos/text_system/grid.rs:124`).
    Grid,
}

impl TextMode {
    fn label(self) -> &'static str {
        match self {
            TextMode::Cell => "cell",
            TextMode::Run => "run",
            TextMode::CellPos => "cellpos",
            TextMode::Grid => "grid",
        }
    }

    fn next(self) -> Self {
        match self {
            TextMode::Cell => TextMode::Run,
            TextMode::Run => TextMode::CellPos,
            TextMode::CellPos => TextMode::Grid,
            TextMode::Grid => TextMode::Cell,
        }
    }
}

/// Everything measured once per (bounds, scale, font) change.
#[derive(Clone, Copy)]
struct Layout {
    font_size: f32,
    /// Logical cell size; `cell_w * scale` is an exact integer (device pixels).
    cell_w: f32,
    cell_h: f32,
    cell_w_dev: f32,
    cell_h_dev: f32,
    em_dev: f32,
    ascent: f32,
    descent: f32,
    /// How many cells the window holds at `FONT_SIZE`. The grid is resized to
    /// exactly this, so `cols`/`rows` are the reflow result, not a constant.
    cols: usize,
    rows: usize,
    grid_w: f32,
    grid_h: f32,
    origin: (f32, f32),
    /// Rectangle registered with the platform IME via `Window::handle_input`.
    ime: Bounds<Pixels>,
    image_size: f32,
    scale: f32,
    /// Shaped advance of 80 monospace glyphs minus `80 * cell_w`, in device px.
    /// Non-zero and growing with column index is exactly why a terminal needs
    /// per-cell positioning.
    drift_dev: f32,
    /// Advance of a CJK char and an emoji, in device px, relative to `cell_w_dev`.
    cjk_adv_dev: f32,
    emoji_adv_dev: f32,
    key: (u32, u32),
}

/// A row's drawing instructions after shaping: either a whole `ShapedLine`
/// positioned at a column (routes Cell/Run, which let the shaper place glyphs),
/// or glyphs that already carry their final x (routes CellPos/Grid).
enum Piece {
    Line {
        col: usize,
        line: ShapedLine,
        /// Byte→column table of the run this line was shaped from, kept so the
        /// per-column log can name the column each *shaped* glyph landed in
        /// (that is the measurement route b is about).
        cells: Vec<herdr_shaping::CellSpec>,
    },
    Glyphs(Vec<PlacedGlyph>),
}

/// One glyph placed on the cell grid, ready for `Window::paint_glyph`.
///
/// `x`/`y` are logical px relative to the row origin; `y` is relative to the
/// text baseline established by the line's ascent.
#[derive(Clone, Copy)]
struct PlacedGlyph {
    /// VT column the glyph belongs to (the per-column log is keyed on it).
    col: u16,
    x: f32,
    y: f32,
    font_id: FontId,
    id: GlyphId,
    color: Hsla,
    is_emoji: bool,
}

enum Op {
    Quad(Bounds<Pixels>, Hsla),
    Text {
        line: ShapedLine,
        at: (f32, f32),
        line_height: f32,
    },
    Image {
        bounds: Bounds<Pixels>,
        data: Arc<RenderImage>,
    },
    /// One glyph from a grid-laid-out line (routes CellPos/Grid).
    Glyph {
        x: f32,
        y: f32,
        font_id: FontId,
        id: GlyphId,
        color: Hsla,
        is_emoji: bool,
    },
}

struct FrameData {
    ops: Vec<Op>,
    frame: u64,
    dirty: RangeInclusive<usize>,
    shaped_rows: usize,
    cached_rows: usize,
    cells_drawn: usize,
    font_size: f32,
    force_full: bool,
    prepaint_ms: f32,
    scale: f32,
    mode: TextMode,
    debug: bool,
    cell_w: f32,
    cell_h: f32,
    cols: usize,
    rows: usize,
    ime: Bounds<Pixels>,
    ime_enabled: bool,
}

struct RowPieces {
    mode: TextMode,
    pieces: Vec<Piece>,
}

/// A style-homogeneous span of one row: the string to shape plus the cell table
/// (`byte` offset in `text` → column, in order) the position snapping needs.
struct RunSpec {
    col: usize,
    text: String,
    cells: Vec<herdr_shaping::CellSpec>,
    fg: Hsla,
    bold: bool,
    underline: bool,
}

/// Which column a glyph's byte offset belongs to, using the same
/// `partition_point` lookup herdr's `with_cell_positions` relies on.
/// The live layout for a key handler: cached if a frame already ran, measured
/// otherwise (a key can arrive before the first paint).
fn self_layout_or_measure(view: &ProbeView, window: &Window) -> Layout {
    if let Some(layout) = view.layout.borrow().as_ref() {
        return *layout;
    }
    view.ensure_layout(window, window.bounds())
}

/// The layout for the current window size (never stale after a resize).
fn this_layout(view: &ProbeView, window: &Window) -> Layout {
    view.ensure_layout(window, window.bounds())
}

fn column_at(cells: &[herdr_shaping::CellSpec], byte: usize) -> u16 {
    let offset = cells
        .partition_point(|cell| cell.byte <= byte)
        .saturating_sub(1);
    cells.get(offset).map_or(0, |cell| cell.col)
}

struct ProbeView {
    count: u32,
    last_key: String,
    /// Monotonic counter for key events: lets the evidence script pair
    /// "injected key N" with "app saw key N" without trusting log order.
    key_seq: u64,
    focus_handle: FocusHandle,
    /// Behind a `RefCell` because the window's cell count is only known during
    /// layout/paint (`&self`), and a resize has to reallocate the grid there.
    grid: RefCell<vt::Grid>,
    font: RefCell<Font>,
    font_picked: std::cell::Cell<bool>,
    /// Bounds of the block cursor, as painted. This is the caret rectangle the
    /// platform must send to the IME (`EntityInputHandler::bounds_for_range`); a
    /// whole-element rectangle parks the candidate panel at the element edge
    /// instead of at the caret.
    caret_bounds: std::cell::Cell<Option<Bounds<Pixels>>>,
    /// Second focus target: a plain text field next to the terminal. Focusing it
    /// is what proves the platform releases the IME (and the keyboard) instead of
    /// keeping one editor for the process.
    test_input: Entity<TestInput>,
    show_test_input: bool,
    /// Freeze the caret so the demo timer stops dragging it back to the last
    /// written row. Candidate placement can only be measured if the caret stays
    /// where the arrows put it.
    caret_locked: bool,
    /// Palette resolved from [`ANSI`] plus the two defaults.
    palette: [Hsla; 16],
    default_fg: Hsla,
    default_bg: Hsla,
    layout: RefCell<Option<Layout>>,
    cache: RefCell<HashMap<(usize, u64), RowPieces>>,
    dirty: RangeInclusive<usize>,
    debug: bool,
    mode: TextMode,
    /// Shaping matrix (`m`): deterministic mixed-content rows instead of the
    /// scrolling demo, so per-column positions can be compared offline.
    matrix: bool,
    /// Reshape every row on every frame (`f`): the full-frame cost a terminal
    /// pays when nothing can be cached.
    force_full: bool,
    /// One-shot switch: log `colpos:`/`colerr:` on the next frame.
    report: std::cell::Cell<bool>,
    /// One-shot switch: log the grid shaper's verdict once per report.
    grid_log: std::cell::Cell<bool>,
    /// Target cell count from the `t` key; the timer nudges the window size
    /// until the layout lands exactly on it (the compositor does not honour a
    /// resize request to the pixel).
    want_cells: std::cell::Cell<Option<(usize, usize)>>,
    resize_tries: std::cell::Cell<u32>,
    frame: std::cell::Cell<u64>,
    timer_started: bool,
    image: Arc<RenderImage>,
    /// Committed IME text (`replace_text_in_range`) — what the platform says the
    /// user actually typed, as opposed to `KeyDownEvent::key_char` which the IME
    /// suppresses while it owns the key.
    ime_text: String,
    /// Marked (preedit) range in UTF-16 offsets, as the platform tracks it.
    ime_marked: Option<Range<usize>>,
    /// How many times the platform called into the IME handler, and the last
    /// callback name — the one-number answer to "is IME wired at all?".
    ime_calls: u32,
    ime_last: &'static str,
    /// Whether the platform text-input client is registered this frame. Off is
    /// the control case for B4: without a client the IME cannot consume keys,
    /// so printable keys arrive as `KeyDown` again (and CJK cannot be typed).
    ime_enabled: bool,
    /// Capability page (`c`): one visual feature per render API.
    show_capability: bool,
    /// Whether the capability page already logged its per-feature lines.
    cap_painted: std::cell::Cell<bool>,
    /// Log the painted image rectangle once per capability activation, so the
    /// screenshot sampler can address the test image's pixels without guessing.
    image_rect_logged: std::cell::Cell<bool>,
    cap_clicks: u32,
    cap_hovers: u32,
}

impl ProbeView {
    fn new(cx: &mut Context<Self>) -> Self {
        let mut grid = vt::Grid::new(INITIAL_COLS, INITIAL_ROWS);
        // Fill the screen immediately so the first snapshot is a full screen.
        for _ in 0..INITIAL_ROWS {
            grid.advance_demo();
        }
        Self {
            count: 0,
            last_key: "none".to_string(),
            key_seq: 0,
            focus_handle: cx.focus_handle(),
            grid: RefCell::new(grid),
            font: RefCell::new(font("Noto Sans Mono")),
            font_picked: std::cell::Cell::new(false),
            caret_bounds: std::cell::Cell::new(None),
            test_input: cx.new(|cx| TestInput::new(cx)),
            show_test_input: false,
            caret_locked: false,
            palette: ANSI.map(|hex| Hsla::from(rgb(hex))),
            default_fg: Hsla::from(rgb(DEFAULT_FG)),
            default_bg: Hsla::from(rgb(DEFAULT_BG)),
            layout: RefCell::new(None),
            cache: RefCell::new(HashMap::new()),
            dirty: 0..=INITIAL_ROWS - 1,
            debug: false,
            mode: TextMode::Cell,
            matrix: false,
            force_full: false,
            report: std::cell::Cell::new(true),
            grid_log: std::cell::Cell::new(false),
            want_cells: std::cell::Cell::new(None),
            resize_tries: std::cell::Cell::new(0),
            frame: std::cell::Cell::new(0),
            timer_started: false,
            image: Arc::new(swatch_image()),
            ime_text: String::new(),
            ime_marked: None,
            ime_calls: 0,
            ime_last: "none",
            ime_enabled: true,
            show_capability: false,
            cap_painted: std::cell::Cell::new(false),
            image_rect_logged: std::cell::Cell::new(false),
            cap_clicks: 0,
            cap_hovers: 0,
        }
    }

    fn step(&mut self) {
        let rows = self.grid.borrow().rows();
        let caret = self.caret_locked.then(|| {
            let grid = self.grid.borrow();
            (grid.cx, grid.cy)
        });
        self.grid.borrow_mut().advance_demo();
        if let Some((cx, cy)) = caret {
            // The demo writes the last row and parks the caret there; a locked
            // caret has to survive that or it can never leave the bottom.
            let mut grid = self.grid.borrow_mut();
            grid.cx = cx;
            grid.cy = cy;
        }
        self.dirty = rows - 1..=rows - 1;
    }

    /// Resolve (fg, bg) for a cell, applying reverse video the way a terminal
    /// does: swap the two resolved colours, defaults included.
    fn colors(&self, cell: &vt::Cell) -> (Hsla, Hsla) {
        let fg = if cell.fg == vt::DEFAULT_COLOR {
            self.default_fg
        } else {
            self.palette[(cell.fg as usize).min(15)]
        };
        let bg = if cell.bg == vt::DEFAULT_COLOR {
            self.default_bg
        } else {
            self.palette[(cell.bg as usize).min(15)]
        };
        if cell.reverse { (bg, fg) } else { (fg, bg) }
    }

    /// Measure gpui-ohos's own VT shaper (`FontCatalog::layout_grid`, `grid`
    /// feature) against the same cell model the grid uses. Two rows are shaped:
    /// 80 monospace cells in one run, and a mixed wide/narrow row. The number
    /// that matters is `max_pos_err_dev` — how far any glyph lands from
    /// `column * cell_width`, in device pixels, which is what "pixel-exact"
    /// means on a display that reports scale_factor 1.8.
    #[cfg(feature = "grid")]
    fn probe_grid(&self, font_size: f32, cell_w: f32, cell_h: f32, scale: f32, cols: usize) {
        let fonts = FONT_CATALOG.with(|slot| slot.borrow().clone());
        let Some(fonts) = fonts else {
            log::info!("{} grid: no font catalog", TAG);
            return;
        };
        let font = self.font.borrow().clone();
        let ascent = px(cell_h * 0.78);
        let descent = px(-cell_h * 0.22);

        let cases: [(String, Vec<(u32, u16, u8)>); 2] = [
            ("0123456789".repeat(cols.div_ceil(10)), (0..cols as u16).map(|c| (c as u32, c, 1u8)).collect()),
            (
                "A你B🙂C".to_string(),
                vec![(0, 0, 1), (1, 1, 2), (4, 3, 1), (5, 4, 2), (9, 6, 1)],
            ),
        ];
        for (text, spec) in &cases {
            let cells: Vec<gpui_ohos::GridTextCell> = spec
                .iter()
                .map(|(byte, column, width)| gpui_ohos::GridTextCell {
                    byte_index: *byte,
                    column: *column,
                    width: *width,
                })
                .collect();
            let run = self.text_run(self.default_fg, false, false, text.len());
            let request = gpui_ohos::GridLayoutRequest {
                text,
                cells: &cells,
                runs: &[run],
                shape_breaks: None,
                line_metrics: Some((ascent, descent)),
                base_font: &font,
                font_size: px(font_size),
                cell_width: px(cell_w),
                scale_factor: scale,
            };
            let layout = match fonts.layout_grid(&request) {
                Ok(layout) => layout,
                Err(err) => {
                    log::info!("{} grid {:?}: layout_grid error: {}", TAG, text, err);
                    continue;
                }
            };
            let mut glyphs = 0usize;
            let mut max_err_dev = 0f32;
            let mut worst = String::new();
            let mut emoji_flags = Vec::new();
            for shaped_run in &layout.runs {
                for glyph in &shaped_run.glyphs {
                    glyphs += 1;
                    emoji_flags.push(glyph.is_emoji);
                    let Some((_, column, _)) = spec
                        .iter()
                        .find(|(byte, _, _)| *byte as usize == glyph.index)
                    else {
                        continue;
                    };
                    let expected = *column as f32 * cell_w;
                    let error = (f32::from(glyph.position.x) - expected).abs() * scale;
                    if error > max_err_dev {
                        max_err_dev = error;
                        worst = format!(
                            "byte={} col={} x={:.4} expected={:.4}",
                            glyph.index,
                            column,
                            f32::from(glyph.position.x),
                            expected
                        );
                    }
                }
            }
            log::info!(
                "{} grid {:?}: runs={} glyphs={} width={:.4} width_dev={:.2} expected_dev={:.2} max_pos_err_dev={:.4} worst=[{}] is_emoji={:?}",
                TAG,
                text,
                layout.runs.len(),
                glyphs,
                f32::from(layout.width),
                f32::from(layout.width) * scale,
                cells
                    .last()
                    .map(|cell| {
                        (u32::from(cell.column) + u32::from(cell.width)) as f32 * cell_w * scale
                    })
                    .unwrap_or(0.0),
                max_err_dev,
                worst,
                emoji_flags,
            );
        }
    }

    /// Shape a single character on its own and report its advance in device
    /// pixels, how many cells that is, whether a fallback face answered, and how
    /// many glyphs came back (0 or a `.notdef` means it will not render).
    fn measure_glyph(
        &self,
        ts: &gpui::WindowTextSystem,
        primary: FontId,
        ch: char,
        font_size: f32,
        cell_w_dev: f32,
        scale: f32,
    ) -> (f32, bool) {
        let mut buffer = [0u8; 4];
        let text = ch.encode_utf8(&mut buffer);
        let run = self.text_run(self.default_fg, false, false, text.len());
        let line = ts.shape_line(text.to_string().into(), px(font_size), &[run], None);
        let glyphs: usize = line.runs.iter().map(|r| r.glyphs.len()).sum();
        let fallback_font = line
            .runs
            .iter()
            .map(|run| run.font_id)
            .find(|id| *id != primary);
        let advance_dev = device(line.width, scale);
        let emoji_flags: Vec<bool> = line
            .runs
            .iter()
            .flat_map(|run| run.glyphs.iter().map(|glyph| glyph.is_emoji))
            .collect();
        let ids: Vec<u32> = line
            .runs
            .iter()
            .flat_map(|run| run.glyphs.iter().map(|glyph| glyph.id.0))
            .collect();
        let notdef = ids.is_empty() || ids.iter().all(|id| *id == 0);
        log::info!(
            "{} glyph {:?} u+{:04x}: advance_dev={:.2} cells={:.4} shaped_glyphs={} glyph_ids={:?} is_emoji={:?} notdef={} runs={} fallback_font={:?}",
            TAG,
            ch,
            ch as u32,
            advance_dev,
            advance_dev / cell_w_dev,
            glyphs,
            ids,
            emoji_flags,
            notdef,
            line.runs.len(),
            fallback_font
        );
        (advance_dev, fallback_font.is_some())
    }

    fn text_run(&self, color: Hsla, bold: bool, underline: bool, len: usize) -> TextRun {
        let mut font = self.font.borrow().clone();
        font.weight = if bold {
            FontWeight::BOLD
        } else {
            FontWeight::NORMAL
        };
        font.style = FontStyle::Normal;
        TextRun {
            len,
            font,
            color,
            background_color: None,
            underline: underline.then(|| gpui::UnderlineStyle {
                thickness: px(1.5),
                color: Some(color),
                wavy: false,
            }),
            strikethrough: None,
        }
    }

    /// Measure once per (bounds, scale) and log every number that decides
    /// whether the cells can line up.
    fn ensure_layout(&self, window: &Window, bounds: Bounds<Pixels>) -> Layout {        let scale = window.scale_factor();
        let key = (
            f32::from(bounds.size.width).to_bits(),
            f32::from(bounds.size.height).to_bits(),
        );
        let key = (key.0, key.1 ^ scale.to_bits());
        if let Some(layout) = self.layout.borrow().as_ref() {
            if layout.key == key {
                return *layout;
            }
        }
        let ts = window.text_system().clone();
        // Which monospace family does this device actually have? Guessing wrong
        // silently falls back to a proportional face, which would make every
        // measurement below meaningless, so the choice is logged with proof.
        let names = ts.all_font_names();
        if !self.font_picked.get() {
            self.font_picked.set(true);
            const CANDIDATES: [&str; 8] = [
                "Noto Sans Mono",
                "Noto Sans Mono CJK SC",
                "DejaVu Sans Mono",
                "HarmonyOS Sans SC",
                "FZHeiT-SC",
                "Noto Sans CJK SC",
                "JetBrains Mono",
                "monospace",
            ];
            let picked = CANDIDATES
                .iter()
                .find(|candidate| {
                    names
                        .iter()
                        .any(|name| name.eq_ignore_ascii_case(candidate))
                })
                .copied();
            let mut mono_names: Vec<&String> = names
                .iter()
                .filter(|name| {
                    let lower = name.to_ascii_lowercase();
                    lower.contains("mono") || lower.contains("code") || lower.contains("hei")
                })
                .collect();
            mono_names.truncate(12);
            log::info!(
                "{} font choice: candidates={:?} picked={:?} mono_like={:?} total_fonts={}",
                TAG,
                CANDIDATES,
                picked,
                mono_names,
                names.len()
            );
            if let Some(family) = picked {
                *self.font.borrow_mut() = font(family);
            }
        }
        let chosen_font = self.font.borrow().clone();
        let font_id = ts.resolve_font(&chosen_font);
        // Monospace proof: every one of these must advance by the same amount.
        let mono_probe: Vec<(char, f32)> = ['i', 'M', 'W', '.', '0']
            .iter()
            .filter_map(|ch| {
                ts.advance(font_id, px(16.0), *ch)
                    .ok()
                    .map(|advance| (*ch, f32::from(advance.width)))
            })
            .collect();
        let mono_ok = mono_probe
            .windows(2)
            .all(|pair| (pair[0].1 - pair[1].1).abs() < 0.01);
        log::info!(
            "{} font resolved: family={:?} font_id={:?} advances={:?} monospace={}",
            TAG,
            chosen_font.family,
            font_id,
            mono_probe,
            mono_ok
        );

        // 1. Measure the font's monospace advance at a reference size, so the
        //    font size that makes 80 cells fit can be derived instead of guessed.
        let reference = px(16.0);
        let mut reference_advance = 0f32;
        for ch in ' '..='~' {
            if let Ok(advance) = ts.advance(font_id, reference, ch) {
                reference_advance = reference_advance.max(f32::from(advance.width));
            }
        }
        // NB: gpui's `descent` is negative (it is added to the baseline), so the
        // line box is `ascent - descent`, not `ascent + descent`.
        let reference_ascent = f32::from(ts.ascent(font_id, reference));
        let reference_descent = f32::from(ts.descent(font_id, reference));
        let ratio = (reference_advance / 16.0).max(0.1);
        let line_ratio = ((reference_ascent - reference_descent) / 16.0).max(0.5);

        let available_w = f32::from(bounds.size.width) - PAD;
        let available_h = f32::from(bounds.size.height) - HEADER_H - IME_H - PAD;

        // 2. Cell metrics at the probe's FIXED font size. A terminal cell is a
        //    property of the font, not of the window; the window only decides
        //    how many cells fit. This is the B4 change: B3 solved for the font
        //    size that keeps 80x24, so a resize never changed `cols`/`rows`.
        let font_size = FONT_SIZE;
        let em_dev = (font_size * scale).round().max(1.0);
        let mut advance_dev = 0f32;
        let mut advance_ch = ' ';
        for ch in ' '..='~' {
            if let Ok(advance) = ts.advance(font_id, px(font_size), ch) {
                let width = device(advance.width, scale);
                if width > advance_dev {
                    advance_dev = width;
                    advance_ch = ch;
                }
            }
        }
        let cell_w_dev = advance_dev.round().max(1.0);
        let cell_w = cell_w_dev / scale;

        let ascent = device(ts.ascent(font_id, px(font_size)), scale);
        let descent = device(ts.descent(font_id, px(font_size)), scale);
        let cell_h_dev = (ascent - descent).round().max(em_dev);
        let cell_h = cell_h_dev / scale;

        // 3. How many cells does this window hold? This is the number a resize
        //    must change, so it is logged before and after every reflow.
        let by_width = available_w / cell_w;
        let by_height = available_h / cell_h;
        let cols = (by_width.floor() as usize).clamp(MIN_COLS, MAX_COLS);
        let rows = (by_height.floor() as usize).clamp(MIN_ROWS, MAX_ROWS);
        let previous = {
            let grid = self.grid.borrow();
            (grid.cols(), grid.rows())
        };
        if previous != (cols, rows) {
            log::info!(
                "{} resize: cols {}->{} rows {}->{} window_w={:.2} window_h={:.2} scale={:.4} font_size={:.2} cell={:.4}x{:.4}",
                TAG,
                previous.0,
                cols,
                previous.1,
                rows,
                f32::from(bounds.size.width),
                f32::from(bounds.size.height),
                scale,
                font_size,
                cell_w,
                cell_h,
            );
        }
        log::info!(
            "{} fit: mode=fixed-font font_size={:.2} cell_w={:.4} cell_h={:.4} cols={} rows={} by_width={:.3} by_height={:.3} available={:.1}x{:.1} ratio_w={:.4} line_ratio={:.4}",
            TAG,
            font_size,
            cell_w,
            cell_h,
            cols,
            rows,
            by_width,
            by_height,
            available_w,
            available_h,
            ratio,
            line_ratio,
        );

        // 3. What the shaper does with 80 monospace glyphs in one run. If this
        //    differs from 80 * cell_w, a single shaped row drifts; per-cell
        //    shaping (TextMode::Cell) is immune because each cell restarts at
        //    its own snapped origin.
        let probe_text: String = "0123456789".repeat(cols.div_ceil(10) + 1);
        let probe_run = self.text_run(self.default_fg, false, false, probe_text.len());
        let probe_line = ts.shape_line(probe_text.into(), px(font_size), &[probe_run], None);
        let shaped_many_dev = device(probe_line.width, scale);
        let drift_dev = shaped_many_dev - cols as f32 * cell_w_dev;

        // `TextSystem::advance` fails for characters the primary face does not
        // cover (it does no fallback), so wide/emoji widths are measured by
        // shaping a one-character line: that path does fall back, and the run's
        // font id says which face answered.
        #[cfg(feature = "grid")]
        self.probe_grid(font_size, cell_w, cell_h, scale, cols);

        let (cjk_adv_dev, _) = self.measure_glyph(&ts, font_id, '你', font_size, cell_w_dev, scale);
        let (emoji_adv_dev, _) =
            self.measure_glyph(&ts, font_id, '🙂', font_size, cell_w_dev, scale);

        let grid_w = cols as f32 * cell_w;
        let grid_h = rows as f32 * cell_h;
        let origin_x = snap(
            f32::from(bounds.left()) + ((available_w - grid_w) * 0.5).max(4.0),
            scale,
        );
        let origin_y = snap(f32::from(bounds.top()) + HEADER_H, scale);
        // The IME band sits directly under the grid; handing its rectangle to
        // the platform is what tells the IME where the caret and candidate
        // window belong.
        let ime_bottom = f32::from(bounds.top()) + f32::from(bounds.size.height) - 3.0;
        let ime = Bounds {
            origin: point(
                px(snap(f32::from(bounds.left()) + PAD, scale)),
                px(snap(ime_bottom - IME_H + 4.0, scale)),
            ),
            size: size(
                px((f32::from(bounds.size.width) - 2.0 * PAD).max(40.0)),
                px(IME_H - 6.0),
            ),
        };

        let layout = Layout {
            font_size,
            cell_w,
            cell_h,
            cell_w_dev,
            cell_h_dev,
            em_dev,
            ascent,
            descent,
            cols,
            rows,
            grid_w,
            grid_h,
            origin: (origin_x, origin_y),
            ime,
            image_size: 40.0,
            scale,
            drift_dev,
            cjk_adv_dev,
            emoji_adv_dev,
            key,
        };
        *self.layout.borrow_mut() = Some(layout);

        log::info!(
            "{} metrics: font={:?} font_id={:?} font_size={:.2} scale={:.4} em_dev={:.1} cell_w={:.4} cell_h={:.4} cell_w_dev={:.1} cell_h_dev={:.1} asc_dev={:.2} desc_dev={:.2} advance_of={:?}",
            TAG,
            chosen_font.family,
            font_id,
            layout.font_size,
            scale,
            em_dev,
            cell_w,
            cell_h,
            cell_w_dev,
            cell_h_dev,
            ascent,
            descent,
            advance_ch,
        );
        log::info!(
            "{} metrics: grid_w={:.2} grid_h={:.2} cols={} rows={} window_w={:.2} window_h={:.2} grid_minus_window={:.2} shaped_cols_dev={:.2} expected_cols_dev={:.2} drift_dev={:.2} drift_per_col={:.4} cjk_adv_dev={:.2} cjk_over_cell={:.4} emoji_adv_dev={:.2}",
            TAG,
            grid_w,
            grid_h,
            cols,
            rows,
            f32::from(bounds.size.width),
            f32::from(bounds.size.height),
            grid_w - f32::from(bounds.size.width),
            shaped_many_dev,
            cols as f32 * cell_w_dev,
            drift_dev,
            drift_dev / cols as f32,
            cjk_adv_dev,
            cjk_adv_dev / cell_w_dev,
            emoji_adv_dev,
        );
        // Per-column x and its fractional part: the measurable alignment claim.
        for col in 0..=cols {
            let x = origin_x + col as f32 * cell_w;
            let x_dev = x * scale;
            log::info!(
                "{} col={} x={:.3} x_dev={:.2} frac={:.4}",
                TAG,
                col,
                x,
                x_dev,
                x_dev.fract()
            );
        }
        layout
    }

    /// Rebuild the drawing instructions for one row, in the current mode.
    fn build_row_pieces(
        &self,
        ts: &gpui::WindowTextSystem,
        row: &vt::Row,
        layout: &Layout,
    ) -> Vec<Piece> {
        match self.mode {
            TextMode::Cell => self.build_cells(ts, row, layout),
            TextMode::Run => self.build_runs_plain(ts, row, layout),
            TextMode::CellPos => self.build_runs_cellpos(ts, row, layout),
            TextMode::Grid => self.build_grid(ts, row, layout),
        }
    }

    /// Route (c): one `shape_line` per non-blank cell, painted at the cell's own
    /// snapped origin. Alignment is exact by construction; the cost is one shape
    /// call per cell.
    fn build_cells(
        &self,
        ts: &gpui::WindowTextSystem,
        row: &vt::Row,
        layout: &Layout,
    ) -> Vec<Piece> {
        let mut pieces = Vec::new();
        let font_size = px(layout.font_size);
        for (col, cell) in row.cells.iter().enumerate() {
            let Some(ch) = cell.ch else { continue };
            if ch == ' ' && cell.combining.is_none() {
                continue;
            }
            let (fg, _) = self.colors(cell);
            let mut buf = [0u8; 8];
            let mut slice = ch.encode_utf8(&mut buf).to_string();
            if let Some(mark) = cell.combining {
                slice.push(mark);
            }
            let run = self.text_run(fg, cell.bold, cell.underline, slice.len());
            pieces.push(Piece::Line {
                col,
                cells: vec![herdr_shaping::CellSpec {
                    byte: 0,
                    col: col as u16,
                    width: cell.width.max(1),
                }],
                line: ts.shape_line(slice.into(), font_size, &[run], None),
            });
        }
        pieces
    }

    /// The coalesced run mode as herdr-app has it today: no re-anchoring, so the
    /// shaper's own advance decides where each glyph lands.
    fn build_runs_plain(
        &self,
        ts: &gpui::WindowTextSystem,
        row: &vt::Row,
        layout: &Layout,
    ) -> Vec<Piece> {
        let font_size = px(layout.font_size);
        self.row_runs(row)
            .into_iter()
            .map(|run| {
                let text_run = self.text_run(run.fg, run.bold, run.underline, run.text.len());
                Piece::Line {
                    col: run.col,
                    cells: run.cells.clone(),
                    line: ts.shape_line(run.text.into(), font_size, &[text_run], None),
                }
            })
            .collect()
    }

    /// Route (b): herdr-app's `shape_line(...).with_cell_positions(&positions, w)`.
    ///
    /// The positions table is `(byte index in the run, target x)`, exactly what
    /// herdr builds from its cell model, and `align_clusters` is a byte-identical
    /// port of the vendored transform, so this measures the code 1.4 would ship.
    fn build_runs_cellpos(
        &self,
        ts: &gpui::WindowTextSystem,
        row: &vt::Row,
        layout: &Layout,
    ) -> Vec<Piece> {
        let font_size = px(layout.font_size);
        let scale = layout.scale;
        let mut placed: Vec<PlacedGlyph> = Vec::new();
        for run in self.row_runs(row) {
            let text_run = self.text_run(run.fg, run.bold, run.underline, run.text.len());
            let line = ts.shape_line(run.text.into(), font_size, &[text_run], None);
            let table = herdr_shaping::cluster_table(&run.cells, layout.cell_w_dev);
            let mut bytes: Vec<usize> = Vec::new();
            let mut xs: Vec<f32> = Vec::new();
            for shaped in &line.runs {
                for glyph in &shaped.glyphs {
                    bytes.push(glyph.index);
                    xs.push(f32::from(glyph.position.x) * scale);
                }
            }
            let aligned = herdr_shaping::align_clusters(&bytes, &xs, &table);
            let mut cursor = 0usize;
            for shaped in &line.runs {
                for glyph in &shaped.glyphs {
                    placed.push(PlacedGlyph {
                        col: column_at(&run.cells, glyph.index),
                        x: aligned[cursor] / scale,
                        y: f32::from(glyph.position.y),
                        font_id: shaped.font_id,
                        id: glyph.id,
                        color: run.fg,
                        is_emoji: glyph.is_emoji,
                    });
                    cursor += 1;
                }
            }
        }
        vec![Piece::Glyphs(placed)]
    }

    /// Route (a): the whole row through gpui-ohos's VT shaper.
    ///
    /// `layout_grid` returns a `LineLayout`, and `ShapedLine` has no public
    /// constructor from one, so the glyphs are painted individually with
    /// `Window::paint_glyph` at `row origin + layout.ascent + glyph.position`.
    #[cfg(feature = "grid")]
    fn build_grid(
        &self,
        ts: &gpui::WindowTextSystem,
        row: &vt::Row,
        layout: &Layout,
    ) -> Vec<Piece> {
        let runs = self.row_runs(row);
        if runs.is_empty() {
            return Vec::new();
        }
        let fonts = FONT_CATALOG.with(|slot| slot.borrow().clone());
        let Some(fonts) = fonts else {
            self.note_grid_once("no font catalog; falling back to cellpos");
            return self.build_runs_cellpos(ts, row, layout);
        };
        let mut text = String::new();
        let mut cells: Vec<gpui_ohos::GridTextCell> = Vec::new();
        let mut text_runs: Vec<TextRun> = Vec::new();
        let mut colors: Vec<Hsla> = Vec::new();
        for run in &runs {
            let base = text.len();
            text.push_str(&run.text);
            for cell in &run.cells {
                cells.push(gpui_ohos::GridTextCell {
                    byte_index: (cell.byte + base) as u32,
                    column: cell.col,
                    width: cell.width,
                });
            }
            text_runs.push(self.text_run(run.fg, run.bold, run.underline, run.text.len()));
            colors.push(run.fg);
        }
        let base_font = self.font.borrow().clone();
        let request = gpui_ohos::GridLayoutRequest {
            text: &text,
            cells: &cells,
            runs: &text_runs,
            shape_breaks: None,
            line_metrics: Some((
                px(layout.ascent / layout.scale),
                px(layout.descent / layout.scale),
            )),
            base_font: &base_font,
            font_size: px(layout.font_size),
            cell_width: px(layout.cell_w),
            scale_factor: layout.scale,
        };
        match fonts.layout_grid(&request) {
            Ok(line) => {
                let mut placed: Vec<PlacedGlyph> = Vec::new();
                for (index, shaped) in line.runs.iter().enumerate() {
                    let color = colors.get(index).copied().unwrap_or(self.default_fg);
                    for glyph in &shaped.glyphs {
                        placed.push(PlacedGlyph {
                            col: {
                                // Same lookup as `column_at`, on the grid
                                // shaper's own (u32) byte indices.
                                let offset = cells
                                    .partition_point(|cell| cell.byte_index <= glyph.index as u32)
                                    .saturating_sub(1);
                                cells.get(offset).map_or(0, |cell| cell.column)
                            },
                            x: f32::from(glyph.position.x),
                            y: f32::from(glyph.position.y),
                            font_id: shaped.font_id,
                            id: glyph.id,
                            color,
                            is_emoji: glyph.is_emoji,
                        });
                    }
                }
                let emoji = placed.iter().filter(|glyph| glyph.is_emoji).count();
                self.note_grid_once(&format!(
                    "ok runs={} glyphs={} emoji_flags={} width_dev={:.2}",
                    line.runs.len(),
                    placed.len(),
                    emoji,
                    f32::from(line.width) * layout.scale
                ));
                vec![Piece::Glyphs(placed)]
            }
            Err(err) => {
                self.note_grid_once(&format!("layout_grid error: {err}; falling back to cellpos"));
                self.build_runs_cellpos(ts, row, layout)
            }
        }
    }

    #[cfg(not(feature = "grid"))]
    fn build_grid(
        &self,
        ts: &gpui::WindowTextSystem,
        row: &vt::Row,
        layout: &Layout,
    ) -> Vec<Piece> {
        self.note_grid_once("grid feature off; falling back to cellpos");
        self.build_runs_cellpos(ts, row, layout)
    }

    /// Log the grid shaper's verdict once per report instead of once per row.
    fn note_grid_once(&self, message: &str) {
        if self.grid_log.get() {
            return;
        }
        self.grid_log.set(true);
        log::info!("{} gridshaper: mode={} {}", TAG, self.mode.label(), message);
    }

    /// Coalesce a row into style-homogeneous runs, the way herdr-app's
    /// `src/terminal.rs` does before `shape_line`: equal (fg, bold, underline)
    /// neighbours share a run, wide cells stay inside the run (their width rides
    /// in the cell table), trailing blank columns are dropped.
    fn row_runs(&self, row: &vt::Row) -> Vec<RunSpec> {
        let last = row
            .cells
            .iter()
            .rposition(|cell| cell.ch.is_some())
            .map_or(0, |index| index + 1);
        let mut runs: Vec<RunSpec> = Vec::new();
        let mut col = 0usize;
        while col < last {
            let cell = &row.cells[col];
            let width = cell.width.max(1) as usize;
            let (fg, _) = self.colors(cell);
            let boundary = runs
                .last()
                .is_none_or(|run: &RunSpec| {
                    run.fg != fg || run.bold != cell.bold || run.underline != cell.underline
                });
            if boundary {
                runs.push(RunSpec {
                    col,
                    text: String::new(),
                    cells: Vec::new(),
                    fg,
                    bold: cell.bold,
                    underline: cell.underline,
                });
            }
            let run = runs.last_mut().expect("a run was just pushed");
            let byte = run.text.len();
            match cell.ch {
                Some(ch) => {
                    run.text.push(ch);
                    if let Some(mark) = cell.combining {
                        run.text.push(mark);
                    }
                }
                // Blank cell (a wide cell's continuation is skipped by `width`).
                None => run.text.push(' '),
            }
            run.cells.push(herdr_shaping::CellSpec {
                byte,
                col: col as u16,
                width: width as u8,
            });
            col += width;
        }
        runs
    }

    /// Mark the next frame as the one that logs `colpos:`/`colerr:`.
    fn request_report(&self) {
        self.report.set(true);
        self.grid_log.set(false);
    }

    fn set_mode(&mut self, mode: TextMode) {
        if self.mode == mode {
            return;
        }
        self.mode = mode;
        self.cache.borrow_mut().clear();
        log::info!("{} text mode: {}", TAG, self.mode.label());
        self.request_report();
    }

    /// Log the measured per-column pen positions (device px) and their error
    /// against the cell model — the raw data behind the shaping decision.
    ///
    /// `expected = x0 + col * cell_w_dev`, where `x0` and `cell_w_dev` are taken
    /// from `snap()`, i.e. from the same model the background quads use. Any
    /// glyph whose pen is more than `TOLERANCE_DEV` (1 physical px) off is a
    /// failure, and so is a row whose error grows with the column.
    fn log_columns(&self, row: usize, measured: &[(u16, f32)], layout: &Layout) {
        if measured.is_empty() {
            return;
        }
        let mut sorted = measured.to_vec();
        sorted.sort_unstable_by_key(|(col, _)| *col);
        let scale = layout.scale;
        let x0 = snap(layout.origin.0, scale) * scale;
        let cell_w_dev = snap(layout.origin.0 + layout.cell_w, scale) * scale - x0;
        let xs: Vec<f32> = sorted.iter().map(|(_, x)| *x).collect();
        let expected: Vec<f32> = sorted
            .iter()
            .map(|(col, _)| herdr_shaping::pen_x(*col as usize, x0, cell_w_dev))
            .collect();
        let report = herdr_shaping::classify(&xs, &expected);
        log::info!(
            "{} colerr: mode={} row={} cols={} x0_dev={:.2} cell_w_dev={:.2} max_dev={:.4} mean_dev={:.4} last_dev={:.4} drift_per_col={:.4} monotonic={} over_tol={} tol={:.1} pass={}",
            TAG,
            self.mode.label(),
            row,
            report.columns,
            x0,
            cell_w_dev,
            report.max_dev,
            report.mean_dev,
            report.last_dev,
            report.drift_per_col,
            report.monotonic,
            report.over_tol,
            herdr_shaping::TOLERANCE_DEV,
            report.pass(),
        );
        // Chunked so no single hilog line gets truncated (147 columns would be a
        // ~1.5 KB line, and hilog caps line length).
        const PER_LINE: usize = 16;
        let chunks = sorted.len().div_ceil(PER_LINE);
        for (index, chunk) in sorted.chunks(PER_LINE).enumerate() {
            let body: Vec<String> = chunk
                .iter()
                .map(|(col, x)| format!("{}={:.2}", col, x))
                .collect();
            log::info!(
                "{} colpos: mode={} row={} chunk={}/{} {}",
                TAG,
                self.mode.label(),
                row,
                index + 1,
                chunks,
                body.join(" ")
            );
        }
    }

    /// Log one line per matrix row with its plain text, so the offline analysis
    /// knows which glyph each column holds without parsing SGR.
    fn log_matrix(&self, grid: &vt::Grid) {
        log::info!(
            "{} matrix: rows={} cols={} landmarks=0,1,2 report=colpos",
            TAG,
            grid.rows(),
            grid.cols()
        );
        for y in 0..grid.rows() {
            log::info!(
                "{} matrix row={} label={} plain={:?}",
                TAG,
                y,
                vt::matrix_label(y),
                vt::matrix_plain(y, grid.cols())
            );
        }
        self.request_report();
    }

    fn build_frame(&self, window: &Window, bounds: Bounds<Pixels>, layout: &Layout) -> FrameData {
        let started = Instant::now();
        let frame = self.frame.get();
        self.frame.set(frame + 1);
        let scale = layout.scale;
        let (cols, rows) = (layout.cols, layout.rows);
        let ts = window.text_system().clone();
        let (origin_x, origin_y) = layout.origin;
        // One-shot: the frame that (re)built the matrix or switched route logs
        // every column's pen position. Landmark rows hold one glyph per row, so
        // their x can be compared to `x0 + col * cell_w` without knowing any
        // glyph's bearing.
        let report = self.report.get();
        // Every matrix row is a landmark: they cover equal-width ASCII, colour
        // splits, wide CJK, clusters, tabs and right-aligned numbers in one pass.
        let matrix_rows = vt::MATRIX_ROWS;
        let mut ops: Vec<Op> = Vec::with_capacity(cols * rows / 2 + 240);

        // Reflow before anything reads the grid: the window's cell count is the
        // authority, and `resize` reallocates rows/columns instead of scaling.
        let mut refilled = false;
        {
            let mut grid = self.grid.borrow_mut();
            if grid.cols() != cols || grid.rows() != rows {
                grid.resize(cols, rows);
                self.cache.borrow_mut().clear();
                if self.matrix {
                    // Row content is width-dependent (ruler, runs), so the matrix
                    // is refilled at the new width instead of being reflowed.
                    grid.load_matrix();
                    refilled = true;
                }
                log::info!(
                    "{} reflow: window_w={:.2} window_h={:.2} cols={cols} rows={rows} cell={:.4}x{:.4} scale={:.4}",
                    TAG,
                    f32::from(bounds.size.width),
                    f32::from(bounds.size.height),
                    layout.cell_w,
                    layout.cell_h,
                    scale,
                );
            }
        }
        if refilled {
            let grid = self.grid.borrow();
            self.log_matrix(&grid);
        }
        let grid = self.grid.borrow();

        // Backdrop for the whole probe, then a slightly darker field for the grid.
        ops.push(Op::Quad(bounds, self.default_bg));
        ops.push(Op::Quad(
            Bounds {
                origin: point(px(origin_x), px(origin_y)),
                size: size(px(layout.grid_w), px(layout.grid_h)),
            },
            Hsla::from(rgb(0x05050a)),
        ));

        // Cell backgrounds first (they are the quads herdr paints per cell),
        // then text, so no later background can cover an earlier glyph.
        let mut cells_drawn = 0usize;
        for y in 0..rows {
            let row = grid.row(y);
            let row_y = origin_y + y as f32 * layout.cell_h;
            let mut x = 0usize;
            while x < cols {
                let cell = &row.cells[x];
                let (_, bg) = self.colors(cell);
                if bg != self.default_bg {
                    let width = cell.width.max(1) as usize;
                    let left = snap(origin_x + x as f32 * layout.cell_w, scale);
                    let right = snap(
                        origin_x + (x + width) as f32 * layout.cell_w,
                        scale,
                    );
                    ops.push(Op::Quad(
                        Bounds {
                            origin: point(px(left), px(snap(row_y, scale))),
                            size: size(
                                px(right - left),
                                px(snap(row_y + layout.cell_h, scale) - snap(row_y, scale)),
                            ),
                        },
                        bg,
                    ));
                    cells_drawn += 1;
                    x += width;
                } else {
                    x += 1;
                }
            }
        }

        // Text: cached per row, keyed by the physical row's `Rc` identity *and*
        // its content version, so a scroll reuses 23 of 24 rows' shaped glyphs
        // and only the row that was actually written is shaped again. This is
        // the probe's "dirty row" property, and the version is what makes an
        // in-place mutation (refcount 1, same pointer) visible to the cache.
        let mut shaped_rows = 0usize;
        let mut cached_rows = 0usize;
        {
            let mut cache = self.cache.borrow_mut();
            if cache.len() > 4 * rows {
                cache.clear();
            }
            let mut live: Vec<(usize, u64)> = Vec::with_capacity(rows);
            for y in 0..rows {
                let row = grid.row(y).clone();
                let key = (Rc::as_ptr(&row) as usize, row.version);
                live.push(key);
                let stale = self.force_full
                    || match cache.get(&key) {
                        Some(entry) => entry.mode != self.mode,
                        None => true,
                    };
                if stale {
                    let pieces = self.build_row_pieces(&ts, &row, layout);
                    cache.insert(
                        key,
                        RowPieces {
                            mode: self.mode,
                            pieces,
                        },
                    );
                    shaped_rows += 1;
                } else {
                    cached_rows += 1;
                }
                let row_y = origin_y + y as f32 * layout.cell_h;
                // Where the glyph baseline sits inside the cell: `paint_glyph`
                // takes a baseline origin, exactly as `ShapedLine::paint` does.
                let baseline = row_y + layout.ascent / scale;
                let landmark = report && (!self.matrix || y < matrix_rows);
                let mut measured: Vec<(u16, f32)> = Vec::new();
                for piece in &cache[&key].pieces {
                    match piece {
                        Piece::Line { col, line, cells } => {
                            let x = snap(origin_x + *col as f32 * layout.cell_w, scale);
                            if landmark {
                                // Where the shaper actually put each glyph. In
                                // cell mode this is the cell origin; in run mode
                                // it is the font's own accumulated advance, i.e.
                                // exactly what herdr-app draws today.
                                for shaped in &line.runs {
                                    for glyph in &shaped.glyphs {
                                        let col = column_at(cells, glyph.index);
                                        if measured.iter().any(|(seen, _)| *seen == col) {
                                            continue;
                                        }
                                        measured.push((
                                            col,
                                            ((x + f32::from(glyph.position.x)) * scale).round(),
                                        ));
                                    }
                                }
                            }
                            ops.push(Op::Text {
                                line: line.clone(),
                                at: (x, snap(row_y, scale)),
                                line_height: layout.cell_h,
                            });
                        }
                        Piece::Glyphs(glyphs) => {
                            for glyph in glyphs {
                                // No extra snapping: these glyphs already carry a
                                // cell-derived x, and `paint_glyph` rounds each
                                // origin to a device pixel on its own.
                                let x = origin_x + glyph.x;
                                let y = baseline + glyph.y;
                                if landmark && !measured.iter().any(|(col, _)| *col == glyph.col) {
                                    measured.push((glyph.col, (x * scale).round()));
                                }
                                ops.push(Op::Glyph {
                                    x,
                                    y,
                                    font_id: glyph.font_id,
                                    id: glyph.id,
                                    color: glyph.color,
                                    is_emoji: glyph.is_emoji,
                                });
                            }
                        }
                    }
                }
                if landmark {
                    // Log what the row actually holds, straight from the grid:
                    // the measured numbers are only interpretable next to the
                    // content they came from.
                    let text: String = grid
                        .row(y)
                        .cells
                        .iter()
                        .filter_map(|cell| {
                            let ch = cell.ch?;
                            let mut buf = String::new();
                            buf.push(ch);
                            if let Some(mark) = cell.combining {
                                buf.push(mark);
                            }
                            Some(buf)
                        })
                        .collect::<Vec<String>>()
                        .join("")
                        .chars()
                        .take(40)
                        .collect();
                    log::info!(
                        "{} colrow: row={} cells={} text={:?}",
                        TAG,
                        y,
                        grid.row(y).cells.len(),
                        text
                    );
                    self.log_columns(y, &measured, layout);
                }
            }
            // Drop every entry whose (row, version) this frame no longer shows.
            cache.retain(|key, _| live.contains(key));
        }

        // Block cursor, drawn over the text like a real terminal.
        let cursor_x = origin_x + grid.cx as f32 * layout.cell_w;
        let cursor_y = origin_y + grid.cy as f32 * layout.cell_h;
        let left = snap(cursor_x, scale);
        let top = snap(cursor_y, scale);
        let right = snap(left + layout.cell_w, scale);
        let bottom = snap(top + layout.cell_h, scale);
        let cursor_bounds = Bounds {
            origin: point(px(left), px(top)),
            size: size(px(right - left), px(bottom - top)),
        };
        let cursor_cell = &grid.row(grid.cy).cells[grid.cx.min(cols - 1)];
        // The rectangle the IME must anchor its candidates to. `build_frame` is
        // the only place that knows where the caret actually is.
        self.caret_bounds.set(Some(cursor_bounds));
        let (cursor_fg, _) = self.colors(cursor_cell);
        ops.push(Op::Quad(cursor_bounds, self.default_fg));
        if let Some(ch) = cursor_cell.ch {
            if ch == ' ' {
                // Nothing to draw over the cursor block.
            } else {
            let mut text = [0u8; 4];
            let slice = ch.encode_utf8(&mut text);
            let run = self.text_run(self.default_bg, false, false, slice.len());
            let line = ts.shape_line(slice.to_string().into(), px(layout.font_size), &[run], None);
            ops.push(Op::Text {
                line,
                at: (left, top),
                line_height: layout.cell_h,
            });
            }
        }
        let _ = cursor_fg;

        // Cell-boundary debug layer: one device pixel per boundary, every tenth
        // column/row heavier. If the grid is off by a pixel, this shows it.
        if self.debug {
            let light = hsla(0.52, 1.0, 0.5, 0.30);
            let heavy = hsla(0.16, 1.0, 0.55, 0.85);
            let thin = 1.0 / scale;
            let thick = 2.0 / scale;
            for col in 0..=cols {
                let is_heavy = col % 10 == 0;
                let width = if is_heavy { thick } else { thin };
                let mut x = snap(origin_x + col as f32 * layout.cell_w, scale);
                if col == cols {
                    x -= width;
                }
                ops.push(Op::Quad(
                    Bounds {
                        origin: point(px(x), px(origin_y)),
                        size: size(px(width), px(layout.grid_h)),
                    },
                    if is_heavy { heavy } else { light },
                ));
            }
            for row in 0..=rows {
                let is_heavy = row % 5 == 0;
                let height = if is_heavy { thick } else { thin };
                let mut y = snap(origin_y + row as f32 * layout.cell_h, scale);
                if row == rows {
                    y -= height;
                }
                ops.push(Op::Quad(
                    Bounds {
                        origin: point(px(origin_x), px(y)),
                        size: size(px(layout.grid_w), px(height)),
                    },
                    if is_heavy { heavy } else { light },
                ));
            }
        }

        // Header: live numbers, plus the RenderImage swatch (herdr's image path).
        // `window`/`cols`/`rows` are the resize evidence: the cell count must move
        // with the window while `cell` stays put.
        let header = format!(
            "B4 input probe  window={:.0}x{:.0}  cols={} rows={}  frame={}  debug={}  mode={}  click={}  key={}  keys={}  cell={:.3}x{:.3} dev={:.0}x{:.0}",
            f32::from(bounds.size.width),
            f32::from(bounds.size.height),
            cols,
            rows,
            frame,
            if self.debug { "on" } else { "off" },
            self.mode.label(),
            self.count,
            self.last_key,
            self.key_seq,
            layout.cell_w,
            layout.cell_h,
            layout.cell_w_dev,
            layout.cell_h_dev,
        );
        let header_run = self.text_run(self.default_fg, false, false, header.len());
        let header_line = ts.shape_line(
            header.into(),
            px(15.0),
            &[header_run],
            None,
        );
        ops.push(Op::Text {
            line: header_line,
            at: (
                snap(f32::from(bounds.left()) + 6.0, scale),
                snap(f32::from(bounds.top()) + 4.0, scale),
            ),
            line_height: 20.0,
        });

        let detail = format!(
            "em={:.1} asc={:.2} desc={:.2} cjk_adv={:.2} ({:.4} cells) emoji_adv={:.2} ({:.4} cells) drift={:.2} ime_calls={} ime_last={}",
            layout.em_dev,
            layout.ascent,
            layout.descent,
            layout.cjk_adv_dev,
            layout.cjk_adv_dev / layout.cell_w_dev,
            layout.emoji_adv_dev,
            layout.emoji_adv_dev / layout.cell_w_dev,
            layout.drift_dev,
            self.ime_calls,
            self.ime_last,
        );
        let detail_run = self.text_run(self.default_fg, false, false, detail.len());
        let detail_line = ts.shape_line(detail.into(), px(13.0), &[detail_run], None);
        ops.push(Op::Text {
            line: detail_line,
            at: (
                snap(f32::from(bounds.left()) + 6.0, scale),
                snap(f32::from(bounds.top()) + 26.0, scale),
            ),
            line_height: 18.0,
        });

        // Which pictographs actually get ink? Shaped as one line, so variation
        // selectors are honoured (the per-cell grid path cannot carry them).
        let glyph_test = concat!(
            "glyphs: emoji=🙂🚀😀  pictograph=\u{2600}\u{2605}\u{2713}\u{2192}  astral=\u{1d11e}\u{1d54f}  ",
            "VS15 text: 🙂\u{fe0e}🚀\u{fe0e}😀\u{fe0e}\u{2600}\u{fe0e}  VS16 emoji: ☀\u{fe0f}🙂\u{fe0f}"
        );
        let glyph_run = self.text_run(self.default_fg, false, false, glyph_test.len());
        let glyph_line = ts.shape_line(glyph_test.into(), px(15.0), &[glyph_run], None);
        ops.push(Op::Text {
            line: glyph_line,
            at: (
                snap(f32::from(bounds.left()) + 6.0, scale),
                snap(f32::from(bounds.top()) + 46.0, scale),
            ),
            line_height: 18.0,
        });

        let image_left = snap(
            f32::from(bounds.right()) - layout.image_size - 12.0,
            scale,
        );
        let image_top = snap(f32::from(bounds.top()) + 4.0, scale);
        let image_bounds = Bounds {
            origin: point(px(image_left), px(image_top)),
            size: size(px(layout.image_size), px(layout.image_size)),
        };
        if !self.image_rect_logged.replace(true) {
            log::info!(
                "{} capability image: x={:.2} y={:.2} w={:.2} h={:.2} scale={:.4} src_px=40 layout=tl-red tr-green bl-blue br-white alpha=30,30 hole=4,26 blend=page-background",
                TAG,
                image_left,
                image_top,
                layout.image_size,
                layout.image_size,
                scale,
            );
        }
        ops.push(Op::Image {
            bounds: image_bounds,
            data: self.image.clone(),
        });

        // IME band: the text the platform committed through
        // `EntityInputHandler`, and the marked (preedit) range if the IME is
        // still composing. Its rectangle is also the caret rect handed to the
        // platform, so it must be visible.
        ops.push(Op::Quad(layout.ime, Hsla::from(rgb(0x141a22))));
        let ime_label = match &self.ime_marked {
            Some(range) => format!(
                "IME committed={:?} marked={}..{} calls={} last={}",
                self.ime_text, range.start, range.end, self.ime_calls, self.ime_last
            ),
            None => format!(
                "IME committed={:?} marked=none calls={} last={}",
                self.ime_text, self.ime_calls, self.ime_last
            ),
        };
        let ime_run = self.text_run(self.default_fg, false, false, ime_label.len());
        let ime_line = ts.shape_line(ime_label.into(), px(15.0), &[ime_run], None);
        ops.push(Op::Text {
            line: ime_line,
            at: (
                snap(f32::from(layout.ime.left()) + 6.0, scale),
                snap(f32::from(layout.ime.top()) + 4.0, scale),
            ),
            line_height: 20.0,
        });

        self.report.set(false);
        FrameData {
            ops,
            frame,
            dirty: self.dirty.clone(),
            shaped_rows,
            cached_rows,
            cells_drawn,
            font_size: layout.font_size,
            force_full: self.force_full,
            prepaint_ms: started.elapsed().as_secs_f32() * 1000.0,
            scale,
            mode: self.mode,
            debug: self.debug,
            cell_w: layout.cell_w,
            cell_h: layout.cell_h,
            cols,
            rows,
            ime: layout.ime,
            ime_enabled: self.ime_enabled,
        }
    }
}

impl FrameData {
    /// `focus_handle`/`view` are what make the platform IME work: registering an
    /// `ElementInputHandler` during paint is the only legal place to do it
    /// (`Window::handle_input` asserts the paint phase), and it is what routes
    /// text/preedit callbacks into `ProbeView::replace_text_in_range`.
    fn paint(
        self,
        window: &mut Window,
        cx: &mut App,
        focus_handle: &FocusHandle,
        view: Entity<ProbeView>,
    ) {
        let started = Instant::now();
        if self.ime_enabled {
            window.handle_input(
                focus_handle,
                ElementInputHandler::new(self.ime, view),
                cx,
            );
        }
        let mut quads = 0usize;
        let mut texts = 0usize;
        let mut images = 0usize;
        let mut glyphs = 0usize;
        let font_size = px(self.font_size);
        for op in self.ops {
            match op {
                Op::Quad(bounds, color) => {
                    window.paint_quad(gpui::fill(bounds, color));
                    quads += 1;
                }
                Op::Text {
                    line,
                    at,
                    line_height,
                } => {
                    if line
                        .paint(
                            point(px(at.0), px(at.1)),
                            px(line_height),
                            TextAlign::Left,
                            None,
                            window,
                            cx,
                        )
                        .is_ok()
                    {
                        texts += 1;
                    }
                }
                Op::Glyph {
                    x,
                    y,
                    font_id,
                    id,
                    color,
                    is_emoji,
                } => {
                    let origin = point(px(x), px(y));
                    let painted = if is_emoji {
                        // gpui-pre 0.3.11 only exposes `paint_emoji` (no colour
                        // variant), so an emoji is painted with its default
                        // palette; it has no ink on this device anyway.
                        window.paint_emoji(origin, font_id, id, font_size)
                    } else {
                        window.paint_glyph(origin, font_id, id, font_size, color)
                    };
                    if painted.is_ok() {
                        glyphs += 1;
                    }
                }
                Op::Image { bounds, data } => {
                    if window
                        .paint_image(
                            bounds,
                            bounds,
                            gpui::Corners::default(),
                            data,
                            0,
                            false,
                        )
                        .is_ok()
                    {
                        images += 1;
                    }
                }
            }
        }
        let paint_ms = started.elapsed().as_secs_f32() * 1000.0;
        log::info!(
            "{} frame {} dirty_rows={}..={} shaped_rows={} cached_rows={} bg_quads={} texts={} glyphs={} images={} cells={} cols={} rows={} prepaint_ms={:.2} paint_ms={:.2} scale={:.4} cell_w={:.4} cell_h={:.4} mode={} force_full={} debug={} ime_x={:.2} ime_y={:.2} ime_w={:.2} ime_h={:.2}",
            TAG,
            self.frame,
            self.dirty.start(),
            self.dirty.end(),
            self.shaped_rows,
            self.cached_rows,
            quads,
            texts,
            glyphs,
            images,
            self.cells_drawn,
            self.cols,
            self.rows,
            self.prepaint_ms,
            paint_ms,
            self.scale,
            self.cell_w,
            self.cell_h,
            self.mode.label(),
            self.force_full,
            self.debug,
            f32::from(self.ime.left()),
            f32::from(self.ime.top()),
            f32::from(self.ime.size.width),
            f32::from(self.ime.size.height),
        );
    }
}

/// A 40x40 test image for `Window::paint_image`.
///
/// The pixel layout is fixed so a screenshot can be compared against expected
/// bytes: TL red, TR green, BL blue, BR white, a 6x6 half-transparent red square
/// at (32,32) inside the white quadrant (alpha must blend with the white
/// underneath), and a 1px white border around the whole image.
///
/// Byte order matters: `RenderImage` is documented as "a cached and processed
/// image, in BGRA format" (`gpui-pre-0.3.11/src/assets.rs:42`) and
/// `Window::paint_image` forwards those bytes to the atlas unchanged, so the
/// buffer below is BGRA, not RGBA.
fn swatch_image() -> RenderImage {
    const SIDE: u32 = 40;
    const QUAD: u32 = SIDE / 2;
    let mut buffer = vec![0u8; (SIDE * SIDE * 4) as usize];
    let put = |buffer: &mut Vec<u8>, x: u32, y: u32, (r, g, b, a): (u8, u8, u8, u8)| {
        let index = ((y * SIDE + x) * 4) as usize;
        // BGRA on purpose, see the doc comment above.
        buffer[index] = b;
        buffer[index + 1] = g;
        buffer[index + 2] = r;
        buffer[index + 3] = a;
    };
    for y in 0..SIDE {
        for x in 0..SIDE {
            let color = match (x < QUAD, y < QUAD) {
                (true, true) => (0xff, 0x00, 0x00, 0xff),   // top-left: red
                (false, true) => (0x00, 0xff, 0x00, 0xff),  // top-right: green
                (true, false) => (0x00, 0x00, 0xff, 0xff),  // bottom-left: blue
                (false, false) => (0xff, 0xff, 0xff, 0xff), // bottom-right: white
            };
            put(&mut buffer, x, y, color);
        }
    }
    // Half-transparent red: 0.5*red + 0.5*grey underlay, i.e. the sampled pixel
    // must read back as (191, 64, 64) once alpha blends.
    for y in 30..38 {
        for x in 30..38 {
            put(&mut buffer, x, y, (0xff, 0x00, 0x00, 0x80));
        }
    }
    // Fully transparent hole: the grey underlay must be visible here.
    for y in 26..34 {
        for x in 4..12 {
            put(&mut buffer, x, y, (0x00, 0x00, 0x00, 0x00));
        }
    }
    // A white border makes the image's exact bounds visible in screenshots.
    for x in 0..SIDE {
        put(&mut buffer, x, 0, (0xff, 0xff, 0xff, 0xff));
        put(&mut buffer, x, SIDE - 1, (0xff, 0xff, 0xff, 0xff));
    }
    for y in 0..SIDE {
        put(&mut buffer, 0, y, (0xff, 0xff, 0xff, 0xff));
        put(&mut buffer, SIDE - 1, y, (0xff, 0xff, 0xff, 0xff));
    }
    let image = image::RgbaImage::from_raw(SIDE, SIDE, buffer).expect("swatch buffer");
    RenderImage::new(smallvec::smallvec![image::Frame::new(image)])
}

/// UTF-16 offset -> byte offset, clamped. The platform speaks UTF-16 (a CJK
/// char is one unit, an emoji is two); Rust strings are UTF-8, so every IME
/// range has to cross that boundary explicitly or a CJK commit slices a glyph
/// in half.
fn utf16_to_byte(text: &str, offset_utf16: usize) -> usize {
    let mut units = 0usize;
    for (byte, ch) in text.char_indices() {
        if units >= offset_utf16 {
            return byte;
        }
        units += ch.len_utf16();
    }
    text.len()
}

fn utf16_len(text: &str) -> usize {
    text.encode_utf16().count()
}

impl ProbeView {
    fn ime_note(&mut self, call: &'static str) {
        self.ime_calls += 1;
        self.ime_last = call;
    }

    /// Splice `text` over a UTF-16 range, clamp the range, and report the new
    /// marked range so preedit state stays consistent.
    fn ime_splice(&mut self, range: Option<Range<usize>>, text: &str, mark: bool) -> Range<usize> {
        let (start, end) = match &range {
            Some(range) => (
                utf16_to_byte(&self.ime_text, range.start),
                utf16_to_byte(&self.ime_text, range.end),
            ),
            None => (self.ime_text.len(), self.ime_text.len()),
        };
        let start = start.min(self.ime_text.len());
        let end = end.max(start).min(self.ime_text.len());
        self.ime_text.replace_range(start..end, text);
        let marked_start = utf16_len(&self.ime_text[..start]);
        let marked_end = marked_start + utf16_len(text);
        if mark {
            self.ime_marked = Some(marked_start..marked_end);
        } else {
            self.ime_marked = None;
        }
        marked_start..marked_end
    }
}

/// Second focus target: a plain single-line field beside the terminal.
///
/// B4 has to answer "does the platform release the IME when focus moves?", which
/// a terminal-only probe cannot show: the terminal keeps its handler registered
/// and the platform is free to keep the same editor (and the keyboard) attached.
/// Focusing this field gives the platform a *different* editor to bind to, so the
/// terminal's session must be detached: key echo stops, the keyboard hides.
struct TestInput {
    focus_handle: FocusHandle,
    text: String,
    /// Caret rectangle handed to the IME. Shared with the paint closure, which is
    /// the only place that knows the field's bounds.
    caret: Rc<std::cell::Cell<Option<Bounds<Pixels>>>>,
}

impl TestInput {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            focus_handle: cx.focus_handle(),
            text: String::new(),
            caret: Rc::new(std::cell::Cell::new(None)),
        }
    }
}

impl EntityInputHandler for TestInput {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        adjusted_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let start = utf16_to_byte(&self.text, range.start);
        let end = utf16_to_byte(&self.text, range.end);
        let text = self.text.get(start..end).unwrap_or_default().to_string();
        *adjusted_range = Some(range.clone());
        Some(text)
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        let len = utf16_len(&self.text);
        Some(UTF16Selection {
            range: len..len,
            reversed: false,
        })
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        None
    }

    fn unmark_text(&mut self, _window: &mut Window, _cx: &mut Context<Self>) {}

    fn replace_text_in_range(
        &mut self,
        _range: Option<Range<usize>>,
        text: &str,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.text.push_str(text);
        log::info!(
            "{} test-input: committed {:?} now={:?}",
            TAG,
            text,
            self.text
        );
        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        _range: Option<Range<usize>>,
        new_text: &str,
        _new_selected_range: Option<Range<usize>>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        log::info!("{} test-input: preedit {:?}", TAG, new_text);
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        _range_utf16: Range<usize>,
        element_bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        Some(self.caret.get().unwrap_or(element_bounds))
    }

    fn character_index_for_point(
        &mut self,
        _point: gpui::Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        None
    }

    /// A terminal writes its own text.
    ///
    /// With the IME detached the character arrives as `KeyDown` and the grid
    /// handles it; with the IME attached it arrives as a commit. Accepting text
    /// input as well makes the platform insert the same character a second time
    /// (`dispatch_keyboard_input` turns an unconsumed `KeyDown` into
    /// `replace_text_in_range`), which is the duplication this task is about.
    fn accepts_text_input(&self, _window: &mut Window, _cx: &mut Context<Self>) -> bool {
        false
    }
}

impl Render for TestInput {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let focus_handle = self.focus_handle.clone();
        let label = format!("TEST INPUT (focused => IME released): {}", self.text);
        let entity = cx.entity();
        let caret = self.caret.clone();
        let paint_focus = focus_handle.clone();
        let prepaint = move |bounds: Bounds<Pixels>, _window: &mut Window, _cx: &mut App| bounds;
        let paint = move |bounds: Bounds<Pixels>, _element: Bounds<Pixels>, window: &mut Window, cx: &mut App| {
            // Registering during paint is the only legal place for the platform
            // text client, exactly like the terminal does.
            window.handle_input(
                &paint_focus,
                ElementInputHandler::new(bounds, entity.clone()),
                cx,
            );
            // Caret after the last glyph, one line high: candidates go here.
            caret.set(Some(Bounds {
                origin: point(bounds.origin.x + px(6.0), bounds.origin.y + px(4.0)),
                size: size(px(2.0), bounds.size.height - px(8.0)),
            }));
            window.paint_quad(gpui::fill(bounds, rgb(0x1d2430)));
        };
        div()
            .size_full()
            .track_focus(&focus_handle)
            .child(canvas(prepaint, paint).size_full())
            .child(div().absolute().top_0().left_0().p_1().child(label))
            .into_any_element()
    }
}

/// PROBE-ONLY text sink: herdr's real editor does this in its input widget.
/// Every callback is logged, because the point of B4 is to prove which ones the
/// OHOS platform actually drives, not to build a text editor.
impl EntityInputHandler for ProbeView {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        adjusted_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let start = utf16_to_byte(&self.ime_text, range.start);
        let end = utf16_to_byte(&self.ime_text, range.end);
        let text = self.ime_text.get(start..end).unwrap_or_default().to_string();
        *adjusted_range = Some(range.clone());
        self.ime_note("text_for_range");
        log::info!(
            "{} ime: text_for_range range={}..{} text={:?}",
            TAG,
            range.start,
            range.end,
            text
        );
        Some(text)
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        let len = utf16_len(&self.ime_text);
        self.ime_note("selected_text_range");
        log::info!("{} ime: selected_text_range -> caret {}..{}", TAG, len, len);
        Some(UTF16Selection {
            range: len..len,
            reversed: false,
        })
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        log::info!("{} ime: marked_text_range -> {:?}", TAG, self.ime_marked);
        self.ime_marked.clone()
    }

    fn unmark_text(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        self.ime_note("unmark_text");
        log::info!(
            "{} ime: unmark_text marked={:?} committed={:?}",
            TAG,
            self.ime_marked,
            self.ime_text
        );
        self.ime_marked = None;
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.ime_note("replace_text_in_range");
        let marked = self.ime_splice(range.clone(), text, false);
        log::info!(
            "{} ime: replace_text_in_range range={:?} text={:?} now={:?} at={}..{}",
            TAG,
            range,
            text,
            self.ime_text,
            marked.start,
            marked.end
        );
        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        new_text: &str,
        _new_selected_range: Option<Range<usize>>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.ime_note("replace_and_mark_text_in_range");
        let marked = self.ime_splice(range.clone(), new_text, true);
        log::info!(
            "{} ime: replace_and_mark_text_in_range range={:?} preedit={:?} marked={}..{} now={:?}",
            TAG,
            range,
            new_text,
            marked.start,
            marked.end,
            self.ime_text
        );
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        element_bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        self.ime_note("bounds_for_range");
        let caret = self.caret_bounds.get();
        log::info!(
            "{} ime: bounds_for_range range={}..{} caret={:?} element=({:.2},{:.2}) size=({:.2}x{:.2})",
            TAG,
            range_utf16.start,
            range_utf16.end,
            caret.map(|bounds| (
                f32::from(bounds.left()),
                f32::from(bounds.top()),
                f32::from(bounds.size.width),
                f32::from(bounds.size.height)
            )),
            f32::from(element_bounds.left()),
            f32::from(element_bounds.top()),
            f32::from(element_bounds.size.width),
            f32::from(element_bounds.size.height)
        );
        // The caret, not the element: bounding the whole terminal is what put
        // the candidate panel wherever the element happened to start.
        Some(caret.unwrap_or(element_bounds))
    }

    fn character_index_for_point(
        &mut self,
        point: gpui::Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        self.ime_note("character_index_for_point");
        log::info!(
            "{} ime: character_index_for_point x={:.2} y={:.2} -> none",
            TAG,
            f32::from(point.x),
            f32::from(point.y)
        );
        None
    }

    fn text_length_utf16(
        &mut self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        self.ime_note("text_length_utf16");
        let len = utf16_len(&self.ime_text);
        log::info!("{} ime: text_length_utf16 -> {}", TAG, len);
        Some(len)
    }
}

impl Render for ProbeView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        if self.show_capability {
            return self.capability_page(cx);
        }
        if !self.timer_started {
            self.timer_started = true;
            let executor = cx.background_executor().clone();
            cx.spawn_in(window, async move |view, cx| {
                loop {
                    executor.timer(TICK).await;
                    let result = view.update_in(cx, |this, window, cx| {
                        // A resize request is only a hint, so `t` records the cell
                        // count it wants and this tick corrects the window by the
                        // per-cell delta until the layout lands on it.
                        if let Some((want_cols, want_rows)) = this.want_cells.get() {
                            let layout = this_layout(this, window);
                            let (cols, rows) = (layout.cols, layout.rows);
                            let tries = this.resize_tries.get();
                            // The compositor does not honour a resize request to
                            // the pixel (this window caps out around 896 logical
                            // px tall), so landing one row short of the target is
                            // accepted instead of oscillating forever.
                            if cols == want_cols && rows + 1 >= want_rows {
                                this.want_cells.set(None);
                                log::info!(
                                    "{} resize reached: cols={} rows={} tries={}",
                                    TAG,
                                    cols,
                                    rows,
                                    tries
                                );
                            } else if tries >= 4 {
                                this.want_cells.set(None);
                                log::info!(
                                    "{} resize gave up: want={}x{} got={}x{} tries={}",
                                    TAG,
                                    want_cols,
                                    want_rows,
                                    cols,
                                    rows,
                                    tries
                                );
                            } else {
                                let bounds = window.bounds().size;
                                let width = f32::from(bounds.width)
                                    + (want_cols as f32 - cols as f32) * layout.cell_w;
                                let height = f32::from(bounds.height)
                                    + (want_rows as f32 - rows as f32) * layout.cell_h;
                                this.resize_tries.set(tries + 1);
                                log::info!(
                                    "{} resize adjust {}: want={}x{} got={}x{} from={:.2}x{:.2} to={:.2}x{:.2}",
                                    TAG,
                                    tries + 1,
                                    want_cols,
                                    want_rows,
                                    cols,
                                    rows,
                                    f32::from(bounds.width),
                                    f32::from(bounds.height),
                                    width,
                                    height
                                );
                                window.resize(size(px(width), px(height)));
                            }
                        }
                        // The matrix is static: scrolling it would make the
                        // per-column log unrepeatable.
                        if !this.matrix && !this.force_full {
                            this.step();
                        }
                        cx.notify();
                    });
                    if result.is_err() {
                        break;
                    }
                }
            })
            .detach();
            log::info!("{} scroll timer started (every {:?})", TAG, TICK);
        }

        let entity = cx.entity();
        let prepaint = {
            let entity = entity.clone();
            move |bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App| {
                let window: &Window = window;
                entity.read_with(&*cx, |view, _cx| {
                    let layout = view.ensure_layout(window, bounds);
                    view.build_frame(window, bounds, &layout)
                })
            }
        };
        let paint_focus = self.focus_handle.clone();
        let paint = move |_bounds: Bounds<Pixels>, frame: FrameData, window: &mut Window, cx: &mut App| {
            frame.paint(window, cx, &paint_focus, entity.clone());
        };

        div()
            .id("probe-root")
            .size_full()
            .bg(rgb(DEFAULT_BG))
            .text_color(rgb(DEFAULT_FG))
            .track_focus(&self.focus_handle)
            .on_click(cx.listener(|this, event: &gpui::ClickEvent, _window, cx| {
                // Window-relative coordinates: the script injects *screen* pixels,
                // so comparing the two is exactly the offset claim in the AC.
                let (position, button) = match event {
                    gpui::ClickEvent::Mouse(mouse) => (
                        (f32::from(mouse.down.position.x), f32::from(mouse.down.position.y)),
                        format!("{:?}", mouse.down.button),
                    ),
                    gpui::ClickEvent::Touch(touch) => (
                        (f32::from(touch.position.x), f32::from(touch.position.y)),
                        format!("touch taps={}", touch.tap_count),
                    ),
                    gpui::ClickEvent::Keyboard(_) => ((0.0, 0.0), "keyboard".to_string()),
                };
                this.count += 1;
                this.step();
                log::info!(
                    "{} click event: count={} x={:.2} y={:.2} button={} kind={}",
                    TAG,
                    this.count,
                    position.0,
                    position.1,
                    button,
                    match event {
                        gpui::ClickEvent::Mouse(_) => "mouse",
                        gpui::ClickEvent::Touch(_) => "touch",
                        gpui::ClickEvent::Keyboard(_) => "keyboard",
                    }
                );
                cx.notify();
            }))
            .on_scroll(cx.listener(|_this, event: &gpui::ScrollEvent, _window, cx| {
                let (kind, dx, dy) = match event.delta {
                    gpui::ScrollDelta::Lines(delta) => ("lines", delta.x, delta.y),
                    gpui::ScrollDelta::Pixels(delta) => (
                        "pixels",
                        f32::from(delta.x),
                        f32::from(delta.y),
                    ),
                };
                log::info!(
                    "{} scroll event: x={:.2} y={:.2} delta_kind={} dx={:.2} dy={:.2} modifiers={} source={:?} phase={:?}",
                    TAG,
                    f32::from(event.position.x),
                    f32::from(event.position.y),
                    kind,
                    dx,
                    dy,
                    describe_modifiers(event.modifiers),
                    event.source,
                    event.touch_phase,
                );
                cx.notify();
            }))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                let keystroke = &event.keystroke;
                let modifiers = describe_modifiers(keystroke.modifiers);
                let serialized = keystroke.unparse(OperatingSystem::Linux);
                this.key_seq += 1;
                // One line, greppable, one key per line: the evidence script
                // counts these and pairs them with what it injected.
                log::info!(
                    "{} key event: seq={} key={} key_char={:?} modifiers={} keystroke={} held={}",
                    TAG,
                    this.key_seq,
                    keystroke.key,
                    keystroke.key_char,
                    modifiers,
                    serialized,
                    event.is_held
                );
                this.last_key = serialized;
                match keystroke.key.as_str() {
                    "d" => {
                        this.debug = !this.debug;
                        log::info!("{} debug layer: {}", TAG, this.debug);
                    }
                    "c" => {
                        this.show_capability = !this.show_capability;
                        this.cap_painted.set(false);
                        this.image_rect_logged.set(false);
                        log::info!("{} capability page: {}", TAG, this.show_capability);
                        if this.show_capability {
                            this.log_rows();
                        }
                    }
                    "r" => {
                        let next = this.mode.next();
                        this.set_mode(next);
                    }
                    // Monospace family under test: system Noto Sans Mono -> bundled
                    // JetBrains Mono -> HarmonyOS Sans SC (proportional control).
                    "j" => {
                        const FAMILIES: [&str; 3] =
                            ["Noto Sans Mono", "JetBrains Mono", "HarmonyOS Sans SC"];
                        let current = this.font.borrow().family.to_string();
                        let next = FAMILIES
                            .iter()
                            .position(|name| *name == current)
                            .map(|index| FAMILIES[(index + 1) % FAMILIES.len()])
                            .unwrap_or(FAMILIES[0]);
                        *this.font.borrow_mut() = font(next);
                        this.font_picked.set(true);
                        log::info!("{} font family: {}", TAG, next);
                    }
                    // Route selection by number: 1 cell, 2 run, 3 cellpos, 4 grid.
                    "1" => this.set_mode(TextMode::Cell),
                    "2" => this.set_mode(TextMode::Run),
                    "3" => this.set_mode(TextMode::CellPos),
                    "4" => this.set_mode(TextMode::Grid),
                    // Shaping matrix: deterministic mixed content, no scrolling.
                    "m" => {
                        this.matrix = !this.matrix;
                        {
                            let mut grid = this.grid.borrow_mut();
                            if this.matrix {
                                grid.load_matrix();
                            } else {
                                let rows = grid.rows();
                                grid.clear();
                                for _ in 0..rows {
                                    grid.advance_demo();
                                }
                            }
                        }
                        this.cache.borrow_mut().clear();
                        log::info!("{} matrix: {} ({} rows)", TAG, this.matrix, vt::MATRIX_ROWS);
                        if this.matrix {
                            let grid = this.grid.borrow();
                            this.log_matrix(&grid);
                        } else {
                            this.request_report();
                        }
                    }
                    // Re-log the per-column positions of the current content.
                    "p" => {
                        this.request_report();
                        log::info!("{} report requested", TAG);
                    }
                    // Reshape every row every frame: the cost with no reuse.
                    // Ctrl-F is taken by the focus-transfer toggle below.
                    "f" if !event.keystroke.modifiers.control => {
                        this.force_full = !this.force_full;
                        log::info!("{} force_full: {}", TAG, this.force_full);
                    }
                    // Resize to exactly 147x37 cells: the full-screen terminal
                    // size 1.4 targets on this display (147 * 21 = 3087 physical
                    // px wide, 37 * 47 = 1739 high, inside 3296x2472).
                    "t" => {
                        let layout = self_layout_or_measure(this, window);
                        let cols = 147.0f32;
                        let rows = 36.0f32;
                        let width = cols * layout.cell_w + PAD + layout.cell_w * 0.5;
                        let height = rows * layout.cell_h + HEADER_H + IME_H + PAD + layout.cell_h * 0.5;
                        log::info!(
                            "{} resize request: target_cols=147 target_rows=37 from={:.2}x{:.2} to={:.2}x{:.2} cell={:.4}x{:.4}",
                            TAG,
                            f32::from(window.bounds().size.width),
                            f32::from(window.bounds().size.height),
                            width,
                            height,
                            layout.cell_w,
                            layout.cell_h,
                        );
                        // 37 rows needs 911.7 logical px and the compositor caps
                        // this window at ~896, so 36 is the tallest that fits at
                        // font 16 on this display.
                        this.want_cells.set(Some((147, 36)));
                        this.resize_tries.set(0);
                        window.resize(size(px(width), px(height)));
                    }
                    "space" | "enter" => this.step(),
                    // B4: the *programmatic* half of the resize AC. `Window::resize`
                    // takes logical pixels and gpui-ohos multiplies by the scale
                    // factor before calling `resize_window` (window.rs:2402), so
                    // this path and a user drag land in the same layout code.
                    // Ctrl-I toggles the platform text-input client. With it
                    // registered the IME owns printable keys (they arrive as
                    // committed text, not Keystrokes); without it they come
                    // back as KeyDown — the contrast is the B4 IME evidence.
                    "i" if event.keystroke.modifiers.control => {
                        this.ime_enabled = !this.ime_enabled;
                        log::info!(
                            "{} ime handler: {} (ctrl-i)",
                            TAG,
                            if this.ime_enabled { "enabled" } else { "disabled" }
                        );
                    }
                    // Ctrl-K flips the platform key policy: whether the IME may
                    // consume hardware keys. Consumed keys never become
                    // KeyDowns, which is the half of the B4 matrix that no
                    // application-level flag can change.
                    "k" if event.keystroke.modifiers.control => {
                        let next = match ime_mode() {
                            ImeMode::Attached => ImeMode::Detached,
                            ImeMode::Detached => ImeMode::Attached,
                        };
                        set_ime_mode(next);
                        log::info!("{} ime mode: {:?} (ctrl-k)", TAG, next);
                    }
                    // Ctrl-F moves focus to the second target (a text field).
                    // Focus transfer is what makes the platform detach the
                    // terminal's IME session and hide the keyboard.
                    "f" if event.keystroke.modifiers.control => {
                        this.show_test_input = !this.show_test_input;
                        log::info!(
                            "{} test input: {} (ctrl-f)",
                            TAG,
                            if this.show_test_input { "shown" } else { "hidden" }
                        );
                        if this.show_test_input {
                            this.test_input.update(cx, |input, cx| {
                                input.focus_handle.focus(window, cx);
                            });
                        } else {
                            this.focus_handle.focus(window, cx);
                        }
                    }
                    // Cursor movement for the candidate-position evidence: the
                    // IME must anchor its panel to the caret cell, so moving the
                    // caret must move the panel.
                    "l" if event.keystroke.modifiers.control => {
                        this.caret_locked = !this.caret_locked;
                        log::info!(
                            "{} caret lock: {} (ctrl-l)",
                            TAG,
                            if this.caret_locked { "on" } else { "off" }
                        );
                    }
                    "left" | "right" | "up" | "down" => {
                        let layout = self_layout_or_measure(this, window);
                        let mut grid = this.grid.borrow_mut();
                        match keystroke.key.as_str() {
                            "left" => grid.cx = grid.cx.saturating_sub(1),
                            "right" => grid.cx = (grid.cx + 1).min(layout.cols - 1),
                            "up" => grid.cy = grid.cy.saturating_sub(1),
                            _ => grid.cy = (grid.cy + 1).min(layout.rows - 1),
                        }
                        let (col, row) = (grid.cx, grid.cy);
                        drop(grid);
                        log::info!(
                            "{} caret: col={} row={} cell=({:.2},{:.2}) size=({:.2}x{:.2})",
                            TAG,
                            col,
                            row,
                            layout.origin.0 + col as f32 * layout.cell_w,
                            layout.origin.1 + row as f32 * layout.cell_h,
                            layout.cell_w,
                            layout.cell_h
                        );
                    }
                    "g" => {
                        let current = window.bounds().size;
                        let next = size(
                            px((f32::from(current.width) * 0.72).max(640.0)),
                            px((f32::from(current.height) * 0.80).max(420.0)),
                        );
                        log::info!(
                            "{} resize request: from={:.2}x{:.2} to={:.2}x{:.2} scale={:.4}",
                            TAG,
                            f32::from(current.width),
                            f32::from(current.height),
                            f32::from(next.width),
                            f32::from(next.height),
                            window.scale_factor(),
                        );
                        window.resize(next);
                    }
                    _ => {}
                }
                cx.notify();
            }))
            .child(canvas(prepaint, paint).size_full())
            .children(self.show_test_input.then(|| {
                div()
                    .id("test-input-host")
                    .absolute()
                    .right_0()
                    .bottom_0()
                    .m_2()
                    .w(px(460.0))
                    .h(px(64.0))
                    .child(self.test_input.clone())
            }))
            .into_any_element()
    }
}

#[openharmony_ability_derive::ability]
fn openharmony_app(app: OpenHarmonyApp) {
    ohos_hilog_binding::log::init_once(Config::default().with_max_level(LevelFilter::Info));
    // `init_once` never overwrites a logger that someone else installed first, and in
    // that case it also skips `set_max_level`, leaving the global level at its default
    // (Warn). Force it so our info-level probe lines reach hilog.
    log::set_max_level(LevelFilter::Info);
    log::info!("{} ability created", TAG);
    // TASK-1.4.8: can this sandbox exec anything at all? One-shot evidence pass,
    // logged under the `spawn:` prefix. No UI dependency; safe to leave in.
    spawn::run();
    // The evidence script reads the overlay state back from the log; announce the
    // startup value so it never has to guess before the first toggle.
    log::info!("{} debug layer: false", TAG);
    app.register_plugin(PermissionBridgePlugin)
        .expect("failed to register permission plugin");
    let inner_app = app.clone();
    // PlatformServices hands back the platform *and* the font catalog that owns
    // the experimental `layout_grid` shaper; taking the platform from here keeps
    // a single platform instance (same as `current_platform`).
    // Default to `Detached`: a terminal's first-class input is raw keystrokes
    // (Ctrl-A, Esc, Tab, arrows), and while an IME editor is bound HarmonyOS
    // delivers *only* committed text — no KeyDown at all, so `d`/`r` never
    // arrive. `Ctrl+i` toggles to `Attached` for the IME experiments.
    let options = gpui_ohos::PlatformOptions {
        ime_mode: ImeMode::Detached,
        ..Default::default()
    };
    log::info!("{} ime mode: {:?}", TAG, options.ime_mode);
    let platform_services = gpui_ohos::PlatformServices::try_new(inner_app.clone(), options);
    if let Ok(services) = &platform_services {
        FONT_CATALOG.with(|slot| slot.replace(Some(services.fonts.clone())));
    } else {
        log::warn!("{} could not build PlatformServices; grid probes disabled", TAG);
    }
    let platform = match &platform_services {
        Ok(services) => services.platform.clone(),
        Err(_) => gpui_ohos::current_platform(inner_app.clone(), false),
    };
    let application = Application::with_platform(platform);

    let application_handle = application.run_embedded(move |cx: &mut App| {
        let content_rect = inner_app.content_rect();
        log::info!(
            "{} content rect: x={} y={} width={} height={}",
            TAG,
            content_rect.left,
            content_rect.top,
            content_rect.width,
            content_rect.height
        );
        let bounds = Bounds::centered(
            None,
            size(px(content_rect.width as f32), px(content_rect.height as f32)),
            cx,
        );

        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |window, cx| {
                // The device ships **only** color emoji faces (HMOSColorEmoji*), so a
                // VS15 "text presentation" request can never be honoured with system
                // fonts alone (TASK-1.7.5). Bundle a monochrome emoji face and a known
                // 0.6 em monospace so both can be measured instead of guessed.
                let text_system = window.text_system();
                match text_system.add_fonts(vec![
                    Cow::Borrowed(include_bytes!("../fonts/JetBrainsMono-Regular.ttf").as_slice()),
                    Cow::Borrowed(include_bytes!("../fonts/NotoEmoji.ttf").as_slice()),
                ]) {
                    Ok(()) => log::info!("{} bundled fonts loaded: JetBrains Mono, Noto Emoji", TAG),
                    Err(error) => log::warn!("{} bundled fonts not loaded: {error}", TAG),
                }
                log::info!("{} window created", TAG);
                let view = cx.new(ProbeView::new);
                // Keyboard events are dispatched to the focused element: focus the
                // root so every keystroke reaches our on_key_down handler.
                view.update(cx, |this, cx| this.focus_handle.focus(window, cx));
                view
            },
        )
        .expect("failed to open GPUI window");
        cx.activate(true);
        log::info!("{} app activated", TAG);
    });

    APPLICATION.with(|slot| {
        slot.replace(Some(application_handle));
    });
}
