use helix_core::doc_formatter::FormattedGrapheme;
use helix_core::line_ending::line_end_char_index;
use helix_core::{Position, Rope};
use helix_view::annotations::inline_diff::InlineDiff;
use helix_view::theme::Style;

use crate::ui::document::{LinePos, TextRenderer};
use crate::ui::text_decorations::Decoration;

/// Tints the lines a diff added or changed. Kept apart from [`RemovedLines`] so it can be added
/// before the cursorline, which then wins on the line the cursor is on.
pub struct AddedLines<'a> {
    pub diff: &'a InlineDiff,
    pub style: Style,
}

impl Decoration for AddedLines<'_> {
    fn decorate_line(&mut self, renderer: &mut TextRenderer, pos: LinePos) {
        let added = &self.diff.added;
        let idx = added.partition_point(|lines| lines.end <= pos.doc_line);
        if added
            .get(idx)
            .is_some_and(|lines| lines.contains(&pos.doc_line))
        {
            renderer.set_row_style(pos.visual_line, self.style);
        }
    }
}

/// Draws removed lines into the rows reserved for them by the diff's line annotation.
pub struct RemovedLines<'a> {
    diff: &'a InlineDiff,
    text: &'a Rope,
    style: Style,
    /// Index into `diff.removed` of the next run that hasn't been passed yet.
    next: usize,
    /// The runs to draw below the line just rendered.
    pending: std::ops::Range<usize>,
}

impl<'a> RemovedLines<'a> {
    pub fn new(diff: &'a InlineDiff, text: &'a Rope, style: Style) -> Self {
        RemovedLines {
            diff,
            text,
            style,
            next: 0,
            pending: 0..0,
        }
    }

    /// The line ending of the next run's anchor line. Virtual lines are inserted when that line
    /// ending is passed.
    fn next_anchor(&self) -> usize {
        let Some(block) = self.diff.removed.get(self.next) else {
            return usize::MAX;
        };
        // The last line has no line ending, so nothing can be drawn below it.
        if block.anchor + 1 >= self.text.len_lines() {
            return usize::MAX;
        }
        line_end_char_index(&self.text.slice(..), block.anchor)
    }
}

impl Decoration for RemovedLines<'_> {
    fn reset_pos(&mut self, pos: usize) -> usize {
        let line = self.text.char_to_line(pos.min(self.text.len_chars()));
        self.next = self.diff.first_removed_from(line);
        self.pending = 0..0;
        self.next_anchor()
    }

    fn decorate_grapheme(
        &mut self,
        _renderer: &mut TextRenderer,
        _grapheme: &FormattedGrapheme,
    ) -> usize {
        let start = self.next;
        let anchor = self.diff.removed[start].anchor;
        while self
            .diff
            .removed
            .get(self.next)
            .is_some_and(|block| block.anchor == anchor)
        {
            self.next += 1;
        }
        self.pending = start..self.next;
        self.next_anchor()
    }

    fn render_virt_lines(
        &mut self,
        renderer: &mut TextRenderer,
        pos: LinePos,
        virt_off: Position,
    ) -> Position {
        let first_row = pos.visual_line + virt_off.row as u16;
        let mut row = first_row;
        for block in &self.diff.removed[std::mem::take(&mut self.pending)] {
            for line in block.lines.clone() {
                for text in self.diff.rows(line) {
                    renderer.draw_virtual_row(row, &text, self.style);
                    row = row.saturating_add(1);
                }
            }
        }
        Position::new((row - first_row) as usize, 0)
    }
}
