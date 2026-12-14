//! With `editor.inline-diff` on, the lines a diff removed are shown right in the document as
//! virtual lines above the text that replaced them. That way a change can be read in place while
//! the buffer stays editable. This module works out where the removed lines go and how many rows
//! they take up; `helix-term` draws them.

use std::ops::Range;

use helix_core::line_ending::line_without_line_ending;
use helix_core::text_annotations::LineAnnotation;
use helix_core::unicode::width::UnicodeWidthChar;
use helix_core::{Position, Rope};

use crate::Document;

/// A run of removed lines and where they're drawn.
pub struct RemovedLines {
    /// The document line the removed lines are drawn below.
    pub anchor: usize,
    /// The removed lines, as line numbers in the diff base.
    pub lines: Range<usize>,
}

pub struct InlineDiff {
    base: Rope,
    /// Sorted by anchor.
    pub removed: Vec<RemovedLines>,
    /// Document lines that are new or changed, in order.
    pub added: Vec<Range<usize>>,
    /// The width removed lines wrap at, or `None` when soft wrap is off and they get cut off at
    /// the edge of the view like any other long line.
    wrap_width: Option<usize>,
    tab_width: usize,
}

impl InlineDiff {
    /// Snapshots the document's diff. Returns `None` when inline diffs are off or there's nothing
    /// to show.
    pub fn new(doc: &Document, viewport_width: u16) -> Option<InlineDiff> {
        if !doc.config.load().inline_diff {
            return None;
        }
        let diff = doc.diff_handle()?.load();
        if diff.is_empty() {
            return None;
        }

        let base = diff.diff_base().clone();
        let base_lines = base.len_lines();
        let mut removed = Vec::new();
        let mut added = Vec::new();
        for idx in 0..diff.len() {
            let hunk = diff.nth_hunk(idx);
            let after = hunk.after.start as usize..hunk.after.end as usize;
            if !after.is_empty() {
                added.push(after.clone());
            }
            let before = (hunk.before.start as usize).min(base_lines)
                ..(hunk.before.end as usize).min(base_lines);
            if before.is_empty() {
                continue;
            }
            // Virtual lines can only go below a line, so removed lines are hung off the line just
            // above their replacement. Nothing is above a change at the top of the file, so there
            // they go below the replacement instead.
            let anchor = after
                .start
                .checked_sub(1)
                .unwrap_or(after.end.saturating_sub(1));
            removed.push(RemovedLines {
                anchor,
                lines: before,
            });
        }
        // Only the top of file case is ever out of order. The sort is stable, so removed lines
        // that share an anchor keep their order from the diff.
        removed.sort_by_key(|block| block.anchor);

        let text_fmt = doc.text_format(viewport_width, None);
        Some(InlineDiff {
            base,
            removed,
            added,
            wrap_width: text_fmt
                .soft_wrap
                .then_some(text_fmt.viewport_width.max(1) as usize),
            tab_width: doc.tab_width().max(1),
        })
    }

    /// Index of the first run of removed lines anchored at or below `doc_line`.
    pub fn first_removed_from(&self, doc_line: usize) -> usize {
        self.removed
            .partition_point(|block| block.anchor < doc_line)
    }

    /// The rows a removed line takes up on screen, with tabs expanded.
    pub fn rows(&self, base_line: usize) -> Vec<String> {
        let base = self.base.slice(..);
        let line = line_without_line_ending(&base, base_line);
        let mut text = String::new();
        let mut col = 0;
        for ch in line.chars() {
            if ch == '\t' {
                let width = self.tab_width - col % self.tab_width;
                text.extend(std::iter::repeat_n(' ', width));
                col += width;
            } else if ch.is_control() {
                text.push(' ');
                col += 1;
            } else {
                text.push(ch);
                col += ch.width().unwrap_or(0);
            }
        }
        match self.wrap_width {
            Some(width) => wrap(&text, width),
            None => vec![text],
        }
    }

    pub fn height(&self, block: &RemovedLines) -> usize {
        match self.wrap_width {
            Some(_) => block.lines.clone().map(|line| self.rows(line).len()).sum(),
            None => block.lines.len(),
        }
    }

    /// Reserves the rows that removed lines are drawn into.
    pub fn line_annotation(self, text: Rope) -> Box<dyn LineAnnotation> {
        Box::new(InlineDiffAnnotation {
            diff: self,
            text,
            next: 0,
        })
    }
}

/// Splits `text` into rows at most `width` columns wide. Always returns at least one row.
fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut rows = vec![String::new()];
    let mut col = 0;
    for ch in text.chars() {
        let ch_width = ch.width().unwrap_or(0);
        if col + ch_width > width && col > 0 {
            rows.push(String::new());
            col = 0;
        }
        rows.last_mut().unwrap().push(ch);
        col += ch_width;
    }
    rows
}

struct InlineDiffAnnotation {
    diff: InlineDiff,
    text: Rope,
    /// Index into `diff.removed` of the next run that hasn't been passed yet.
    next: usize,
}

impl LineAnnotation for InlineDiffAnnotation {
    fn reset_pos(&mut self, char_idx: usize) -> usize {
        let line = self.text.char_to_line(char_idx.min(self.text.len_chars()));
        self.next = self.diff.first_removed_from(line);
        usize::MAX
    }

    fn insert_virtual_lines(
        &mut self,
        _line_end_char_idx: usize,
        _line_end_visual_pos: Position,
        doc_line: usize,
    ) -> Position {
        let mut height = 0;
        while let Some(block) = self.diff.removed.get(self.next) {
            if block.anchor > doc_line {
                break;
            }
            if block.anchor == doc_line {
                height += self.diff.height(block);
            }
            self.next += 1;
        }
        Position::new(height, 0)
    }
}

#[cfg(test)]
mod test {
    use super::wrap;

    #[test]
    fn wrap_splits_on_width() {
        assert_eq!(wrap("", 4), vec![""]);
        assert_eq!(wrap("abcd", 4), vec!["abcd"]);
        assert_eq!(wrap("abcdef", 4), vec!["abcd", "ef"]);
        // A wide char that doesn't fit moves to the next row whole.
        assert_eq!(wrap("abc你", 4), vec!["abc", "你"]);
    }
}
