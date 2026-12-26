//! Bounded line-oriented storage for foreground command output.

use crate::shell::normalize::NormalizedLine;
use crate::shell::normalize::StreamEncoding;
use std::collections::VecDeque;
use std::mem::size_of;

/// Maximum in-memory payload retained for one foreground command.
pub(crate) const OUTPUT_BUFFER_BYTES: usize = 8 * 1024 * 1024;

/// One normalized line stored with a stable, job-local sequence number.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct BufferedLine {
    pub(crate) seq: u64,
    pub(crate) bytes: Vec<u8>,
    pub(crate) total_bytes: u64,
    pub(crate) stream_encoding: Option<StreamEncoding>,
    pub(crate) raw_truncated: bool,
}

impl BufferedLine {
    fn storage_bytes(&self) -> usize {
        size_of::<Self>()
            .saturating_add(self.bytes.len())
            .saturating_add(1)
    }
}

/// An eight-megabyte ring that evicts only complete lines and never controls process life.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct LineRing {
    // Reserve the first eighth for a stable prefix. The rest rolls over in FIFO order.
    head: Vec<BufferedLine>,
    lines: VecDeque<BufferedLine>,
    dropped_bytes: u64,
    storage_bytes: usize,
    limit_bytes: usize,
    next_seq: u64,
    had_truncation: bool,
    had_drop: bool,
}

impl LineRing {
    pub(crate) fn new() -> Self {
        Self::with_limit(OUTPUT_BUFFER_BYTES)
    }

    pub(crate) fn with_limit(limit_bytes: usize) -> Self {
        Self {
            head: Vec::new(),
            lines: VecDeque::new(),
            dropped_bytes: 0,
            storage_bytes: 0,
            limit_bytes,
            next_seq: 1,
            had_truncation: false,
            had_drop: false,
        }
    }

    /// Adds a line and returns its monotonically increasing sequence number.
    pub(crate) fn push(&mut self, line: NormalizedLine) -> u64 {
        let seq = self.next_seq;
        self.next_seq = self.next_seq.saturating_add(1);
        self.had_truncation |= line.raw_truncated;

        let buffered = BufferedLine {
            seq,
            bytes: line.bytes,
            total_bytes: line.total_bytes,
            stream_encoding: line.stream_encoding,
            raw_truncated: line.raw_truncated,
        };
        let required = buffered.storage_bytes();
        if seq == self.head.len() as u64 + 1
            && self.storage_bytes.saturating_add(required) <= self.limit_bytes / 8
        {
            self.storage_bytes += required;
            self.head.push(buffered);
            return seq;
        }

        while self.storage_bytes.saturating_add(required) > self.limit_bytes {
            let Some(removed) = self.lines.pop_front() else {
                break;
            };
            self.dropped_bytes = self.dropped_bytes.saturating_add(removed.total_bytes);
            self.storage_bytes = self.storage_bytes.saturating_sub(removed.storage_bytes());
            self.had_drop = true;
        }

        // A raw line prefix is bounded, but a deliberately tiny test ring can still
        // be smaller than one record. Treat it as lost rather than violating the limit.
        if self.storage_bytes.saturating_add(required) > self.limit_bytes {
            self.dropped_bytes = self.dropped_bytes.saturating_add(buffered.total_bytes);
            self.had_drop = true;
            return seq;
        }

        self.storage_bytes = self.storage_bytes.saturating_add(required);
        self.lines.push_back(buffered);
        seq
    }

    pub(crate) fn total_lines(&self) -> u64 {
        self.next_seq.saturating_sub(1)
    }

    pub(crate) fn dropped_lines(&self) -> u64 {
        self.total_lines()
            .saturating_sub((self.head.len() + self.lines.len()) as u64)
    }

    #[cfg(test)]
    pub(crate) fn had_truncation(&self) -> bool {
        self.had_truncation
    }

    /// Borrow contiguous ends only. No middle lines are cloned or decoded after overflow.
    pub(crate) fn sample(&self, budget: usize) -> (Vec<&BufferedLine>, usize) {
        if !self.had_drop {
            return (
                self.head.iter().chain(self.lines.iter()).collect(),
                self.head.len(),
            );
        }
        let bytes = budget.saturating_mul(32).saturating_add(64 * 1024);
        let mut prefix = Vec::new();
        let mut size = 0usize;
        for line in &self.head {
            prefix.push(line);
            size = size.saturating_add(line.storage_bytes());
            if size >= bytes {
                break;
            }
        }
        let split = prefix.len();
        size = 0;
        for line in self.lines.iter().rev() {
            prefix.push(line);
            size = size.saturating_add(line.storage_bytes());
            if size >= bytes {
                break;
            }
        }
        prefix[split..].reverse();
        (prefix, split)
    }

    pub(crate) fn dropped_bytes(&self) -> u64 {
        self.dropped_bytes
    }
}

impl Default for LineRing {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::LineRing;
    use crate::shell::normalize::NormalizedLine;

    fn line(text: &str, truncated: bool) -> NormalizedLine {
        NormalizedLine {
            bytes: text.as_bytes().to_vec(),
            total_bytes: text.len() as u64,
            terminated: true,
            stream_encoding: None,
            raw_truncated: truncated,
        }
    }

    #[test]
    fn ring_evicts_only_whole_lines_and_preserves_sequence_numbers() {
        let single_line_bytes = std::mem::size_of::<super::BufferedLine>() + "one".len() + 1;
        let mut ring = LineRing::with_limit(single_line_bytes * 2);
        assert_eq!(ring.push(line("one", false)), 1);
        assert_eq!(ring.push(line("two", false)), 2);
        assert_eq!(ring.push(line("six", false)), 3);

        assert_eq!(
            ring.sample(100)
                .0
                .into_iter()
                .cloned()
                .map(|line| (line.seq, String::from_utf8(line.bytes).unwrap()))
                .collect::<Vec<_>>(),
            [(2, "two".to_string()), (3, "six".to_string())]
        );
        assert_eq!(ring.total_lines(), 3);
        assert_eq!(ring.dropped_lines(), 1);
        assert!(ring.had_drop);
    }

    #[test]
    fn bounded_sample_keeps_both_ends_and_counts_evicted_content() {
        let bytes = std::mem::size_of::<super::BufferedLine>() + 4;
        let mut ring = LineRing::with_limit(bytes * 16);
        for _ in 0..100 {
            ring.push(line("abc", false));
        }
        let (sample, split) = ring.sample(100);
        assert_eq!(split, 2);
        assert_eq!(sample[0].seq, 1);
        assert_eq!(sample[1].seq, 2);
        assert_eq!(sample[2].seq, 87);
        assert_eq!(sample.last().unwrap().seq, 100);
        assert_eq!(ring.dropped_bytes(), 84 * 3);
        assert!(ring.storage_bytes <= ring.limit_bytes);
    }

    #[test]
    fn truncation_is_a_lifetime_loss_even_without_eviction() {
        let mut ring = LineRing::new();
        ring.push(line("short", true));
        assert!(ring.had_truncation());
        assert!(!ring.had_drop);
    }
}
