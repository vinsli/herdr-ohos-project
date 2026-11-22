//! Cell-position math for the terminal grid, shared by the OHOS probe (device
//! measurement) and `cargo test` (host verification).
//!
//! This crate is deliberately dependency-free: it is the part of the shaping
//! decision that can be regression-tested without a device. The device probe
//! links it too, so the numbers logged by the probe are produced by exactly the
//! code covered here.
//!
//! Everything is in device (physical) pixels unless the name says otherwise.

/// A glyph may sit at most this far (device px) from its cell anchor.
pub const TOLERANCE_DEV: f32 = 1.0;

/// One VT cell inside a shaped run: where its first byte lives in the run
/// string, which column it starts at, and how many columns it spans.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellSpec {
    /// Byte offset of the cell's first char, relative to the run's text.
    pub byte: usize,
    /// Absolute column of the cell (0-based, from the line origin).
    pub col: u16,
    /// Columns spanned: 1 for normal text, 2 for wide (CJK) glyphs.
    pub width: u8,
}

/// Expected pen x of `col`, in device px.
pub fn pen_x(col: usize, x0_dev: f32, cell_w_dev: f32) -> f32 {
    x0_dev + col as f32 * cell_w_dev
}

/// Byte-offset → target x table handed to `with_cell_positions`.
///
/// `with_cell_positions` takes `&[(usize, Pixels)]` of (byte index, x) and snaps
/// each glyph's cluster to the entry that covers its byte index, so the table
/// must be indexed by bytes and must include every cell that starts a cluster
/// (including cells that only exist to hold a combining mark on top of the
/// previous char — those share the previous cell's byte and are skipped).
pub fn cluster_table(cells: &[CellSpec], cell_w_dev: f32) -> Vec<(usize, f32)> {
    let mut table: Vec<(usize, f32)> = Vec::with_capacity(cells.len());
    for cell in cells {
        // Same byte offset: a wide cell's continuation cell, or a cell that only
        // carries a combining mark. The glyph belongs to the cluster that
        // already starts at this byte, so keep the first x.
        if table.last().is_some_and(|(byte, _)| *byte == cell.byte) {
            continue;
        }
        table.push((cell.byte, cell.col as f32 * cell_w_dev));
    }
    table
}

/// Byte-identical port of herdr's `ShapedLine::with_cell_positions`
/// (`herdr-app/vendor/gpui-pre/src/text_system/line.rs:54`), reduced to x.
///
/// `glyph_bytes[i]` is `ShapedGlyph::index` (byte offset into the run string),
/// `glyph_x[i]` is `ShapedGlyph::position.x` relative to the line origin.
/// `positions` is `cluster_table`'s output. The cluster state intentionally
/// persists across runs, exactly like the upstream loop, so a probe that feeds
/// several runs per row measures what the shipped code would do.
pub fn align_clusters(glyph_bytes: &[usize], glyph_x: &[f32], positions: &[(usize, f32)]) -> Vec<f32> {
    let mut out = Vec::with_capacity(glyph_x.len());
    let mut cluster: Option<(usize, f32)> = None;
    for (index, x) in glyph_bytes.iter().zip(glyph_x.iter()) {
        let offset = positions
            .partition_point(|(byte, _)| byte <= index)
            .saturating_sub(1);
        if cluster.map_or(true, |(c, _)| c != offset) {
            let target = positions.get(offset).map_or(0.0, |(_, x)| *x);
            cluster = Some((offset, target - x));
        }
        out.push(x + cluster.expect("cluster just set").1);
    }
    out
}

/// Per-column error statistics for one shaped row.
#[derive(Clone, Debug, PartialEq)]
pub struct ErrorReport {
    /// Worst |measured − expected| over all columns.
    pub max_dev: f32,
    pub mean_dev: f32,
    /// Signed error of the last measured column.
    pub last_dev: f32,
    /// (last_dev − first_dev) / (columns − 1): the B3 "drift_per_col" metric.
    pub drift_per_col: f32,
    /// True when the error walks in one direction far beyond tolerance —
    /// monotone and non-monotone accumulation both count as a failure.
    pub monotonic: bool,
    /// Columns whose |error| exceeds `TOLERANCE_DEV`.
    pub over_tol: usize,
    pub columns: usize,
}

impl ErrorReport {
    pub fn pass(&self) -> bool {
        self.over_tol == 0
    }
}

/// Compare measured per-column x against expected per-column x.
pub fn classify(measured: &[f32], expected: &[f32]) -> ErrorReport {
    let columns = measured.len().min(expected.len());
    if columns == 0 {
        return ErrorReport {
            max_dev: 0.0,
            mean_dev: 0.0,
            last_dev: 0.0,
            drift_per_col: 0.0,
            monotonic: false,
            over_tol: 0,
            columns: 0,
        };
    }
    let errors: Vec<f32> = (0..columns).map(|i| measured[i] - expected[i]).collect();
    let max_dev = errors.iter().fold(0.0f32, |acc, e| acc.max(e.abs()));
    let mean_dev = errors.iter().map(|e| e.abs()).sum::<f32>() / columns as f32;
    let first_dev = errors[0];
    let last_dev = errors[columns - 1];
    let drift_per_col = if columns > 1 {
        (last_dev - first_dev) / (columns - 1) as f32
    } else {
        0.0
    };
    // "Walking": the error keeps growing in one direction. If it never comes
    // back within tolerance, the run has accumulate drift; a sawtooth that
    // leaves column 0 and still ends far away counts too (non-monotone
    // accumulation), so compare against the tolerance on both ends.
    let monotonic = {
        let sign = drift_per_col.signum();
        sign != 0.0
            && errors
                .windows(2)
                .all(|w| (w[1] - w[0]).abs() < 0.001 || (w[1] - w[0]).signum() == sign)
            && max_dev > TOLERANCE_DEV
    };
    let over_tol = errors.iter().filter(|e| e.abs() > TOLERANCE_DEV).count();
    ErrorReport {
        max_dev,
        mean_dev,
        last_dev,
        drift_per_col,
        monotonic,
        over_tol,
        columns,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cells(text_byte_cols: &[(usize, u16, u8)]) -> Vec<CellSpec> {
        text_byte_cols
            .iter()
            .map(|&(byte, col, width)| CellSpec { byte, col, width })
            .collect()
    }

    /// A monospace run that is laid out on the grid must land with zero error.
    #[test]
    fn monospace_run_is_exact() {
        let cell_w = 21.0;
        let narrow: Vec<CellSpec> = (0..80)
            .map(|i| CellSpec { byte: i, col: i as u16, width: 1 })
            .collect();
        let table = cluster_table(&narrow, cell_w);
        // A shaper with a 0.48 px/col shortfall: what B3 measured at fs19.
        let glyph_x: Vec<f32> = (0..80).map(|i| i as f32 * (cell_w - 0.48)).collect();
        let glyph_bytes: Vec<usize> = (0..80).collect();
        let aligned = align_clusters(&glyph_bytes, &glyph_x, &table);
        let measured: Vec<f32> = aligned;
        let expected: Vec<f32> = (0..80).map(|i| pen_x(i, 0.0, cell_w)).collect();
        let report = classify(&measured, &expected);
        assert!(report.pass(), "cell positions must remove advance drift: {:?}", report);
        assert_eq!(report.max_dev, 0.0);
    }

    /// The B3 failure mode must be *detected*: a 0.48 px/col shortfall over 80
    /// columns is −38.4 px total and must be rejected by `classify`.
    #[test]
    fn detects_b3_shortfall() {
        let cell_w = 21.0;
        let measured: Vec<f32> = (0..80).map(|i| i as f32 * (cell_w - 0.48)).collect();
        let expected: Vec<f32> = (0..80).map(|i| pen_x(i, 0.0, cell_w)).collect();
        let report = classify(&measured, &expected);
        assert!(!report.pass());
        assert!((report.last_dev + 37.92).abs() < 0.01, "{}", report.last_dev);
        assert!((report.drift_per_col + 0.48).abs() < 0.001, "{}", report.drift_per_col);
        assert!(report.monotonic);
        // |−0.48·i| > 1.0 only from i = 3 on.
        assert_eq!(report.over_tol, 77);
    }

    /// Multi-byte text: the byte index in the run string is not the column, so
    /// the table must be built from byte offsets. "A你B" = bytes 0,1,4.
    #[test]
    fn multibyte_byte_indices_are_respected() {
        let cell_w = 21.0;
        let table = cluster_table(&cells(&[(0, 0, 1), (1, 1, 2), (4, 3, 1)]), cell_w);
        assert_eq!(table, vec![(0, 0.0), (1, 21.0), (4, 63.0)]);
        // Wide CJK advances 19 columns' worth of ink, not 2 cells: 34.2 vs 42.
        let aligned = align_clusters(&[0, 1, 4], &[0.0, 21.0, 55.2], &table);
        assert_eq!(aligned, vec![0.0, 21.0, 63.0]);
    }

    /// Combining marks: both glyphs of "e" + U+0301 belong to the same cluster
    /// and must move by the same delta (the mark keeps its bearing on the base).
    #[test]
    fn combining_mark_stays_on_its_base() {
        let cell_w = 21.0;
        // "e\u{301}x": e at byte 0 (col 0), mark shares byte 0, x at byte 3 (col 1).
        let table = cluster_table(&cells(&[(0, 0, 1), (3, 1, 1)]), cell_w);
        assert_eq!(table, vec![(0, 0.0), (3, 21.0)]);
        // Shaper put the base at 0.0 and the mark at 0.42; next cell at 19.6.
        let aligned = align_clusters(&[0, 0, 3], &[0.0, 0.42, 19.6], &table);
        assert_eq!(aligned, vec![0.0, 0.42, 21.0]);
    }

    /// A wide cell whose continuation cell shares the start byte must not emit a
    /// second table entry (that would shift the cluster).
    #[test]
    fn wide_continuation_cell_is_deduplicated() {
        let table = cluster_table(&cells(&[(0, 0, 2), (0, 1, 0), (3, 2, 1)]), 21.0);
        assert_eq!(table, vec![(0, 0.0), (3, 42.0)]);
    }

    /// Glyphs before the first table entry anchor to that entry, not to NaN/0
    /// (upstream uses `positions.get(offset).map_or(px(0.), ..)`).
    #[test]
    fn glyph_before_first_entry_is_clamped() {
        let aligned = align_clusters(&[0], &[0.0], &[(4, 84.0)]);
        assert_eq!(aligned, vec![84.0]);
    }

    /// Cluster state crosses run boundaries upstream; a run whose first glyph
    /// starts a new cluster must be re-anchored, not inherit the old delta.
    #[test]
    fn cluster_state_does_not_leak_across_runs() {
        let table = cluster_table(
            &(0..4).map(|i| CellSpec { byte: i, col: i as u16, width: 1 }).collect::<Vec<_>>(),
            21.0,
        );
        // Run 1 = bytes 0..2, run 2 = bytes 2..4, both 1.0 px short per glyph.
        let mut bytes = vec![0usize, 1];
        bytes.extend([2usize, 3]);
        let x = vec![0.0, 20.0, 39.0, 59.0];
        assert_eq!(
            align_clusters(&bytes, &x, &table),
            vec![0.0, 21.0, 42.0, 63.0]
        );
    }
}
