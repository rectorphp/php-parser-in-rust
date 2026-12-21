/// Offsets just past each line break the lexer has consumed, in increasing order.
#[derive(Debug, Default)]
pub(crate) struct NewLines {
    data: Vec<usize>,
}

impl NewLines {
    pub(crate) fn new() -> Self {
        NewLines {
            data: Vec::with_capacity(128),
        }
    }

    /// Record a line break ending at `position`; offsets not past the last one are ignored.
    #[inline]
    pub(crate) fn append(&mut self, position: usize) {
        if self.data.last().is_none_or(|&last| last < position) {
            self.data.push(position);
        }
    }

    /// 1-based line of the byte at `position` (`-1` counts as the first line).
    #[inline]
    pub(crate) fn get_line(&self, position: isize) -> i32 {
        let count = if position < 0 {
            0
        } else {
            let position = position as usize;
            // usually asked about one of the last few lines, e.g. the start of
            // a whitespace token that ends with line breaks, so walk back first
            let data = &self.data;
            let mut count = data.len();
            for _ in 0..8 {
                if count == 0 || data[count - 1] <= position {
                    return count as i32 + 1;
                }
                count -= 1;
            }
            data[..count].partition_point(|&line_end| line_end <= position)
        };
        count as i32 + 1
    }
}
