use std::ops::Range;

#[derive(Debug, PartialEq)]
pub struct Span {
    pub file: usize,
    pub file_offset: u64,
    pub range: Range<usize>,
}

pub fn spans(file_lengths: &[u64], offset: u64, len: usize) -> Vec<Span> {
    let end = offset.saturating_add(len as u64);

    file_lengths
        .iter()
        .enumerate()
        .scan(0u64, |next_start, (file, &length)| {
            let start = *next_start;
            *next_start = start.saturating_add(length);
            Some((file, start, *next_start))
        })
        .take_while(|&(_, start, _)| start < end)
        .filter_map(|(file, start, file_end)| {
            let overlap_start = offset.max(start);
            let overlap_end = end.min(file_end);

            (overlap_start < overlap_end).then(|| Span {
                file,
                file_offset: overlap_start - start,
                range: (overlap_start - offset) as usize..(overlap_end - offset) as usize,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_piece_inside_one_file_is_one_span() {
        assert_eq!(
            spans(&[10, 10], 2, 4),
            vec![Span {
                file: 0,
                file_offset: 2,
                range: 0..4
            }]
        );
    }

    #[test]
    fn a_piece_crossing_a_boundary_is_split() {
        assert_eq!(
            spans(&[10, 10], 8, 4),
            vec![
                Span {
                    file: 0,
                    file_offset: 8,
                    range: 0..2
                },
                Span {
                    file: 1,
                    file_offset: 0,
                    range: 2..4
                },
            ]
        );
    }

    #[test]
    fn zero_length_files_are_skipped() {
        assert_eq!(
            spans(&[3, 0, 5], 1, 6),
            vec![
                Span {
                    file: 0,
                    file_offset: 1,
                    range: 0..2
                },
                Span {
                    file: 2,
                    file_offset: 0,
                    range: 2..6
                },
            ]
        );
    }

    #[test]
    fn the_ragged_final_piece_ends_at_the_last_byte() {
        assert_eq!(
            spans(&[3, 5], 4, 4),
            vec![Span {
                file: 1,
                file_offset: 1,
                range: 0..4
            }]
        );
    }

    #[test]
    fn spans_always_cover_the_whole_piece() {
        let covered: usize = spans(&[1, 2, 3, 4, 5], 0, 15)
            .iter()
            .map(|s| s.range.len())
            .sum();
        assert_eq!(covered, 15);
    }
}
