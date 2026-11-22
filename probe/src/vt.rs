//! A hand-written VT grid — the thing this probe measures.
//!
//! Why not herdr-core's `ghostty-vt`: it is a `links = "ghostty-vt"` C binding whose
//! `build.rs` shells out to Zig against the `vendor/ghostty` submodule. In this
//! clone the submodule is empty (`vendor/ghostty/` has no files) and there is no
//! Zig on the machine (`which zig` is empty), so a cross build for
//! `aarch64-unknown-linux-ohos` is not available. The probe therefore drives an
//! equivalent, hand-written grid: same cell model (16 colours, reverse video,
//! wide CJK/emoji cells), same row-reuse property (the ring keeps `Rc` identity
//! across a scroll, exactly like libghostty's row reuse). See
//! `backlog/docs/device/b3-notes.md` §2.
//!
//! Content is driven by real SGR byte sequences through [`Grid::feed`], never by
//! hand-filled colour constants.

use std::rc::Rc;

/// The grid herdr opens with, and the size the first layout asks for before a
/// window size is known.
pub const INITIAL_COLS: usize = 80;
pub const INITIAL_ROWS: usize = 24;

/// Sanity clamps for a size derived from a window: a terminal that reports 0
/// columns or 5000 rows is a bug in the caller, not a real window.
pub const MIN_COLS: usize = 20;
pub const MIN_ROWS: usize = 4;
pub const MAX_COLS: usize = 400;
pub const MAX_ROWS: usize = 200;

/// Colour sentinel for "the terminal default" (0..=15 are the ANSI colours).
pub const DEFAULT_COLOR: u8 = 16;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Cell {
    /// `None` for a blank cell and for the right half of a wide cell.
    pub ch: Option<char>,
    /// Columns this cell occupies: 1, or 2 for CJK / emoji.
    pub width: u8,
    /// One combining mark that follows `ch` in the stream (e.g. U+0301 after
    /// `e`). It shares the cell's column and must be shaped in the same cluster
    /// as the base: a shaper that treats it as its own cell puts ink on the
    /// wrong column.
    pub combining: Option<char>,
    pub fg: u8,
    pub bg: u8,
    pub bold: bool,
    pub reverse: bool,
    pub underline: bool,
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            ch: None,
            width: 1,
            combining: None,
            fg: DEFAULT_COLOR,
            bg: DEFAULT_COLOR,
            bold: false,
            reverse: false,
            underline: false,
        }
    }
}

#[derive(Clone)]
pub struct Row {
    /// One entry per column, so a resize reallocates this instead of copying a
    /// fixed array.
    pub cells: Vec<Cell>,
    /// Bumped on every mutation. The paint cache keys on this together with the
    /// row's `Rc` pointer: mutating a row in place (refcount 1) keeps the
    /// pointer identical, so the version is what makes the cache notice.
    pub version: u64,
}

impl Row {
    pub fn blank(cols: usize) -> Self {
        Self {
            cells: vec![Cell::default(); cols],
            version: 0,
        }
    }
}

#[derive(Clone, Copy)]
struct Pen {
    fg: u8,
    bg: u8,
    bold: bool,
    reverse: bool,
    underline: bool,
}

impl Default for Pen {
    fn default() -> Self {
        Self {
            fg: DEFAULT_COLOR,
            bg: DEFAULT_COLOR,
            bold: false,
            reverse: false,
            underline: false,
        }
    }
}

/// A `cols x rows` screen with a physical row ring.
///
/// Logical row `y` is `ring[(top + y) % rows]`, so scrolling only moves `top`
/// and replaces the one row that falls off: the other rows keep their `Rc`
/// identity and a paint cache keyed by `Rc::ptr_eq` can reuse their shaped text.
///
/// `cols`/`rows` are not constants: a terminal's size comes from the window, so
/// the grid is resized (cells kept at a fixed size, count re-derived) instead of
/// being stretched.
pub struct Grid {
    ring: Vec<Rc<Row>>,
    cols: usize,
    rows: usize,
    top: usize,
    pub cx: usize,
    pub cy: usize,
    pen: Pen,
    pub scrolls: u64,
    pub lines_written: u64,
}

impl Grid {
    pub fn new(cols: usize, rows: usize) -> Self {
        let cols = cols.clamp(MIN_COLS, MAX_COLS);
        let rows = rows.clamp(MIN_ROWS, MAX_ROWS);
        Self {
            ring: (0..rows).map(|_| Rc::new(Row::blank(cols))).collect(),
            cols,
            rows,
            top: 0,
            cx: 0,
            cy: 0,
            pen: Pen::default(),
            scrolls: 0,
            lines_written: 0,
        }
    }

    pub fn cols(&self) -> usize {
        self.cols
    }

    pub fn rows(&self) -> usize {
        self.rows
    }

    /// Resize the screen: the top-left `min(old, new)` rectangle is kept, every
    /// cell keeps its logical position, and the cursor is clamped. This is the
    /// operation a terminal emulator runs on SIGWINCH — nothing is scaled.
    pub fn resize(&mut self, cols: usize, rows: usize) {
        let cols = cols.clamp(MIN_COLS, MAX_COLS);
        let rows = rows.clamp(MIN_ROWS, MAX_ROWS);
        if cols == self.cols && rows == self.rows {
            return;
        }
        let keep_cols = cols.min(self.cols);
        let keep_rows = rows.min(self.rows);
        let mut ring: Vec<Rc<Row>> = Vec::with_capacity(rows);
        for y in 0..keep_rows {
            let source = self.row(y).clone();
            let mut cells = vec![Cell::default(); cols];
            cells[..keep_cols].copy_from_slice(&source.cells[..keep_cols]);
            ring.push(Rc::new(Row {
                cells,
                version: source.version.wrapping_add(1),
            }));
        }
        for _ in keep_rows..rows {
            ring.push(Rc::new(Row::blank(cols)));
        }
        self.ring = ring;
        self.cols = cols;
        self.rows = rows;
        self.top = 0;
        self.cx = self.cx.min(cols - 1);
        self.cy = self.cy.min(rows - 1);
    }

    pub fn row(&self, y: usize) -> &Rc<Row> {
        &self.ring[(self.top + y) % self.rows]
    }

    fn row_mut(&mut self, y: usize) -> &mut Row {
        let index = (self.top + y) % self.rows;
        let row = Rc::make_mut(&mut self.ring[index]);
        row.version = row.version.wrapping_add(1);
        row
    }

    /// Scroll one line; the row that leaves the top becomes the new bottom row
    /// and gets a fresh `Rc` (its old identity stays with the paint cache).
    pub fn scroll_up(&mut self) {
        self.top = (self.top + 1) % self.rows;
        let bottom = (self.top + self.rows - 1) % self.rows;
        self.ring[bottom] = Rc::new(Row::blank(self.cols));
        self.scrolls += 1;
    }

    pub fn linefeed(&mut self) {
        if self.cy + 1 < self.rows {
            self.cy += 1;
        } else {
            self.scroll_up();
        }
    }

    pub fn clear(&mut self) {
        for index in 0..self.rows {
            self.ring[index] = Rc::new(Row::blank(self.cols));
        }
        self.top = 0;
        self.cx = 0;
        self.cy = 0;
    }

    fn put(&mut self, ch: char) {
        // A combining mark belongs to the cell before the cursor: it must not
        // take a column of its own, and the shaper must see base+mark as one
        // cluster (see `Cell::combining`).
        if is_combining_mark(ch) && self.cx > 0 {
            let cy = self.cy.min(self.rows - 1);
            let mut col = self.cx - 1;
            if col > 0 && self.row(cy).cells[col].ch.is_none() {
                col -= 1; // right half of a wide cell
            }
            let row = self.row_mut(cy);
            let cell = &mut row.cells[col];
            if cell.combining.is_none() {
                cell.combining = Some(ch);
            }
            return;
        }
        let width = char_width(ch);
        if self.cx + width > self.cols {
            self.cy = self.cy.min(self.rows - 1);
            self.cx = 0;
            self.linefeed();
        }
        let (fg, bg, bold, reverse, underline) = (
            self.pen.fg,
            self.pen.bg,
            self.pen.bold,
            self.pen.reverse,
            self.pen.underline,
        );
        let (cy, cx) = (self.cy.min(self.rows - 1), self.cx);
        let cols = self.cols;
        {
            let row = self.row_mut(cy);
            row.cells[cx] = Cell {
                ch: Some(ch),
                width: width as u8,
                combining: None,
                fg,
                bg,
                bold,
                reverse,
                underline,
            };
            if width == 2 && cx + 1 < cols {
                row.cells[cx + 1] = Cell {
                    ch: None,
                    combining: None,
                    width: 1,
                    fg,
                    bg,
                    bold,
                    reverse,
                    underline,
                };
            }
        }
        self.cx = (self.cx + width).min(self.cols);
    }

    /// Feed VT input: printable text, CR/LF, and CSI sequences (`m`, `H`, `J`, `K`).
    pub fn feed(&mut self, data: &str) {
        let bytes = data.as_bytes();
        let mut index = 0;
        while index < bytes.len() {
            let byte = bytes[index];
            if byte == 0x1b && bytes.get(index + 1) == Some(&b'[') {
                let mut end = index + 2;
                while end < bytes.len() && !(0x40..=0x7e).contains(&bytes[end]) {
                    end += 1;
                }
                if end < bytes.len() {
                    let params = &data[index + 2..end];
                    self.csi(bytes[end], params);
                    index = end + 1;
                    continue;
                }
            }
            match byte {
                b'\r' => self.cx = 0,
                b'\n' => self.linefeed(),
                // Tab stops every 8 columns, like a real terminal.
                b'\t' => self.cx = (((self.cx / 8) + 1) * 8).min(self.cols - 1),
                0x1b => {}
                _ => {
                    let Some(ch) = data[index..].chars().next() else {
                        break;
                    };
                    self.put(ch);
                    index += ch.len_utf8();
                    continue;
                }
            }
            index += 1;
        }
    }

    fn csi(&mut self, final_byte: u8, params: &str) {
        let numbers: Vec<u16> = params
            .split(';')
            .filter(|part| !part.is_empty())
            .map(|part| part.parse().unwrap_or(0))
            .collect();
        match final_byte {
            b'm' => self.sgr(&numbers),
            b'H' | b'f' => {
                let row = numbers.first().copied().unwrap_or(1).max(1) as usize;
                let column = numbers.get(1).copied().unwrap_or(1).max(1) as usize;
                self.cy = (row - 1).min(self.rows - 1);
                self.cx = (column - 1).min(self.cols - 1);
            }
            b'J' => match numbers.first().copied().unwrap_or(0) {
                2 | 3 => self.clear(),
                _ => {
                    for y in self.cy..self.rows {
                        let row = self.row_mut(y);
                        for cell in row.cells.iter_mut() {
                            *cell = Cell::default();
                        }
                    }
                }
            },
            b'K' => {
                let (cy, cx) = (self.cy.min(self.rows - 1), self.cx);
                let cols = self.cols;
                let row = self.row_mut(cy);
                for cell in row.cells[cx.min(cols)..].iter_mut() {
                    *cell = Cell::default();
                }
            }
            _ => {}
        }
    }

    fn sgr(&mut self, numbers: &[u16]) {
        if numbers.is_empty() {
            self.pen = Pen::default();
            return;
        }
        for &number in numbers {
            match number {
                0 => self.pen = Pen::default(),
                1 => self.pen.bold = true,
                4 => self.pen.underline = true,
                7 => self.pen.reverse = true,
                22 => self.pen.bold = false,
                24 => self.pen.underline = false,
                27 => self.pen.reverse = false,
                30..=37 => self.pen.fg = (number - 30) as u8,
                39 => self.pen.fg = DEFAULT_COLOR,
                40..=47 => self.pen.bg = (number - 40) as u8,
                49 => self.pen.bg = DEFAULT_COLOR,
                90..=97 => self.pen.fg = (number - 90 + 8) as u8,
                100..=107 => self.pen.bg = (number - 100 + 8) as u8,
                _ => {}
            }
        }
    }

    /// Fill the whole screen with the shaping matrix (see [`matrix_line`]),
    /// positioned absolutely so no row can scroll.
    pub fn load_matrix(&mut self) {
        self.clear();
        // Only the landmark rows are filled: writing a full *screen* of rows makes
        // the final wrap scroll the whole grid up by one line, which silently
        // relabels every row.
        for y in 0..MATRIX_ROWS.min(self.rows) {
            let line = matrix_line(y, self.cols);
            self.feed(&format!("\x1b[{};1H", y + 1));
            self.feed(&line);
        }
        self.cx = 0;
        self.cy = 0;
        self.lines_written = 0;
    }

    /// Append the next scripted line of SGR-driven content (the probe's "program").
    pub fn advance_demo(&mut self) {
        let line = demo_line(self.lines_written as usize, self.cols);
        self.lines_written += 1;
        self.feed(&line);
        self.feed("\r\n");
    }
}

/// East Asian Wide / Fullwidth, plus the emoji blocks. A real terminal asks
/// libghostty for this; the probe keeps the table it needs to be honest about
/// the two cases that matter: CJK (wide) and `│`/`─` box drawing (narrow).
pub fn char_width(ch: char) -> usize {
    let code = ch as u32;
    let wide = matches!(
        code,
        0x1100..=0x115F
            | 0x2E80..=0x303E
            | 0x3041..=0x33FF
            | 0x3400..=0x4DBF
            | 0x4E00..=0x9FFF
            | 0xA000..=0xA4CF
            | 0xA960..=0xA97F
            | 0xAC00..=0xD7A3
            | 0xF900..=0xFAFF
            | 0xFE10..=0xFE19
            | 0xFE30..=0xFE6F
            | 0xFF00..=0xFF60
            | 0xFFE0..=0xFFE6
            | 0x1F004
            | 0x1F0CF
            | 0x1F18E
            | 0x1F1E6..=0x1F1FF
            | 0x1F300..=0x1F64F
            | 0x1F650..=0x1F8FF
            | 0x1F900..=0x1F9FF
            | 0x1FA70..=0x1FAFF
            | 0x20000..=0x3FFFD
    );
    if wide { 2 } else { 1 }
}

/// Combining marks the probe emits (U+0300..U+036F, the common diacritics).
pub fn is_combining_mark(ch: char) -> bool {
    matches!(ch as u32, 0x0300..=0x036F | 0x1AB0..=0x1AFF | 0x20D0..=0x20F0)
}

/// Number of rows in the shaping matrix (see [`matrix_line`]).
pub const MATRIX_ROWS: usize = 12;

/// What each matrix row is for, for the log and the decision document.
pub fn matrix_label(index: usize) -> &'static str {
    match index % MATRIX_ROWS {
        0 => "ascii-uniform-one-run",
        1 => "ascii-uniform-color-run-split",
        2 => "cjk-uniform-wide",
        3 => "digits-cycle",
        4 => "mixed-ascii-cjk",
        5 => "combining-mark",
        6 => "emoji",
        7 => "tabs",
        8 => "right-aligned-numbers",
        9 => "herdr-like-highlight",
        10 => "letters-cycle",
        _ => "ruler-reverse-marker",
    }
}

/// The shaping matrix: deterministic rows, one text class each.
///
/// Rows 0..=2 are *landmarks*: every column of the row holds the same glyph, so
/// an offline analysis can compare ink centres against cell centres without
/// knowing the font's advance widths. The other rows are the mix herdr actually
/// paints (wide cells, combining clusters, emoji, several colour runs).
/// Every row stays strictly inside `cols` columns.
pub fn matrix_line(index: usize, cols: usize) -> String {
    let cols = cols.max(1);
    match index % MATRIX_ROWS {
        // Landmark: one glyph, one run.
        0 => "+".repeat(cols),
        // Landmark: one glyph, one run per three columns — the run boundary sits
        // inside a cluster-free stretch, exactly what herdr's highlighter does.
        1 => {
            let mut line = String::new();
            let mut written = 0;
            let mut colour = 1;
            while written < cols {
                let count = 3.min(cols - written);
                line.push_str(&format!("\x1b[3{colour}m"));
                for _ in 0..count {
                    line.push('+');
                }
                line.push_str("\x1b[0m");
                written += count;
                colour = colour % 7 + 1;
            }
            line
        }
        // Landmark: wide cells only, two columns each.
        2 => "\u{4f60}".repeat(cols / 2),
        // Digit cycle: a one-column slip shows up as the wrong digit.
        3 => "0123456789".repeat(cols / 10 + 1),
        // Narrow and wide interleaved.
        4 => "A\u{4f60}B\u{4e2d}C\u{6587}D\u{6c49}|x".repeat(cols / 12 + 1),
        // Combining marks: base + U+0301, then a blank cell.
        5 => {
            let mut line = String::new();
            for _ in 0..(cols / 2 + 1) {
                line.push('e');
                line.push('\u{301}');
                line.push(' ');
            }
            line
        }
        // Emoji: the shaper claims wide (2 cells) but the device paints no ink at
        // all (TASK-1.7.5); the row stays so the geometry is recorded.
        6 => "\u{1f642} ".repeat(cols / 3 + 1),
        // Tabs: tab stops every 8 columns.
        7 => {
            let mut line = String::from("\x1b[0;35m");
            let mut field = 0;
            while line.chars().count() < cols {
                line.push_str(&format!("c{field}\t"));
                field += 1;
            }
            line.push_str("\x1b[0m");
            line
        }
        // Right-aligned numbers: the ink of a `1` is narrow but its cell is not,
        // so this row catches "aligned by advance" instead of "aligned by cell".
        8 => {
            let mut line = String::new();
            let mut field = 0;
            while line.chars().count() + 7 <= cols {
                line.push_str(&format!(
                    "\x1b[3{}m{:>6}\x1b[0m ",
                    field % 7 + 1,
                    (field + 1) * 37
                ));
                field += 1;
            }
            line
        }
        // herdr-like syntax highlighting: ~7 runs per 17 columns.
        9 => {
            let token = "\x1b[36mlet\x1b[0m \x1b[37mx\x1b[0m \x1b[33m=\x1b[0m \
                         \x1b[32mfoo\x1b[0m(\x1b[35m42\x1b[0m); ";
            token.repeat(cols / 17 + 1)
        }
        // Letter cycle: a different glyph per column, no ink-centre assumption.
        10 => "ABCDEFGHIJKLMNOPQRSTUVWXYZ".repeat(cols / 26 + 1),
        // Reverse-video marker every ten columns on a digit field: the text and
        // the background quad must agree on the column.
        _ => {
            let mut line = String::new();
            let mut written = 0;
            while written < cols {
                let count = 9.min(cols - written);
                line.push_str("\x1b[7m");
                for i in 0..count {
                    line.push(char::from(b'0' + (i % 10) as u8));
                }
                line.push_str("\x1b[0m");
                written += count;
                if written < cols {
                    line.push('|');
                    written += 1;
                }
            }
            line
        }
    }
}

/// [`matrix_line`] with its SGR sequences stripped and clipped to `cols`
/// columns: the offline analysis needs the glyph per column, not the escapes.
pub fn matrix_plain(index: usize, cols: usize) -> String {
    let line = matrix_line(index, cols);
    let mut out = String::new();
    let mut width = 0usize;
    let mut chars = line.chars();
    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            // Skip up to the CSI final byte.
            for next in chars.by_ref() {
                if next.is_ascii_alphabetic() {
                    break;
                }
            }
            continue;
        }
        let advance = if ch == '\t' {
            8 - (width % 8)
        } else if is_combining_mark(ch) {
            0
        } else {
            char_width(ch)
        };
        if width + advance > cols {
            break;
        }
        if ch == '\t' {
            out.extend(std::iter::repeat_n(' ', advance));
        } else {
            out.push(ch);
        }
        width += advance;
    }
    out
}

/// The scripted content: every line is driven by real SGR sequences, and the
/// set of them covers everything a terminal row can contain. `cols` is the live
/// screen width, so the ruler and the torture lines really do span the window
/// after a resize (a stretched 80-column line would be a lie).
pub fn demo_line(index: usize, cols: usize) -> String {
    let tag = format!("\x1b[90m#{index:04}\x1b[0m ");
    match index % 14 {
        0 => format!(
            "\x1b[0m\x1b[1mherdr-ohos B4 input probe\x1b[0m {tag}\x1b[90m{cols} columns\x1b[0m"
        ),
        1 => {
            // Column ruler: a digit per column, so a single-column slip is visible.
            let mut line = String::from("\x1b[0;33m");
            for _ in 0..(cols / 10 + 1) {
                line.push_str("0123456789");
            }
            line.push_str("\x1b[0m");
            line
        }
        2 => {
            // All 16 foreground colours, normal then bright.
            let mut line = String::new();
            for colour in 0..8 {
                line.push_str(&format!("\x1b[3{colour}mM{colour}M\x1b[0m "));
            }
            for colour in 0..8 {
                line.push_str(&format!("\x1b[9{colour}mM{colour}M\x1b[0m "));
            }
            line.push_str(&tag);
            line
        }
        3 => {
            // All 16 background colours, four cells each.
            let mut line = String::new();
            for colour in 0..8 {
                line.push_str(&format!("\x1b[4{colour}m    \x1b[0m"));
            }
            for colour in 0..8 {
                line.push_str(&format!("\x1b[10{colour}m    \x1b[0m"));
            }
            line.push_str(" 16 bg ");
            line
        }
        4 => format!(
            "\x1b[7m REVERSE VIDEO \x1b[0m \x1b[7;31m REVERSE RED \x1b[0m \
             \x1b[4;1m BOLD UNDERLINE \x1b[0m \x1b[7;44;97m REV-BG \x1b[0m {tag}"
        ),
        5 => format!(
            "\x1b[46;30m你好世界\x1b[0m|\x1b[45;30m中文字宽\x1b[0m|\x1b[7m宽\x1b[0m|\
             \x1b[44;97m日本語\x1b[0m|\x1b[41;97m漢\x1b[0m| {tag}"
        ),
        6 => format!(
            "\x1b[42m🙂🙂\x1b[0m|\x1b[41m🚀\x1b[0m|🙂😀🙃|\x1b[103m😀\x1b[0m|\
             \x1b[7m🙂\x1b[0m| {tag}"
        ),
        7 => {
            // ASCII torture: a marker every ten columns, as wide as the screen.
            let mut line = String::from("\x1b[0;36m");
            for block in 0..(cols / 10 + 1) {
                line.push('|');
                for position in 0..9 {
                    line.push(char::from(b'A' + ((block * 9 + position) % 26) as u8));
                }
            }
            line.push_str("\x1b[0m");
            line
        }
        // A box whose columns account for double-width cells: every segment is
        // three *cells* wide, so `│` must land on the same column above and below.
        8 => String::from("\x1b[0;37m┌───┬───┬───┬───┬───┬───┐\x1b[0m"),
        9 => String::from("\x1b[0;37m│ A │你 │🙂 │ b │文 │🚀 │\x1b[0m"),
        10 => String::from("\x1b[0;37m└───┴───┴───┴───┴───┴───┘\x1b[0m"),
        11 => {
            // Wide and narrow interleaved: every `|` must land on its column.
            let mut line = String::new();
            for _ in 0..4 {
                line.push_str("A\x1b[43;30m你\x1b[0mB\x1b[45;30m🙂\x1b[0mC\x1b[44;97m中\x1b[0mD|");
            }
            line.push_str(&tag);
            line
        }
        12 => {
            // Reverse-video marker every ten columns on a digit field.
            let mut line = String::new();
            for block in 0..(cols / 10 + 1) {
                line.push_str("\x1b[7m");
                for _ in 0..9 {
                    line.push(char::from(b'0' + (block as u8 % 10)));
                }
                line.push_str("\x1b[0m|");
            }
            line
        }
        _ => format!(
            "\x1b[0m\x1b[1;32mOK\x1b[0m cols={cols} emoji=🙂 cjk=你好 reverse=\x1b[7mX\x1b[0m {tag}"
        ),
    }
}
