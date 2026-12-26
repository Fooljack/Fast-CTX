//! Strict incremental decoding, line collection, and budget closure for text reads.

use super::{MAX_LINE_CHARS, TOTAL_COUNT_SIZE_LIMIT, UNBOUNDED_LINE_LIMIT, binary_error_message};
use crate::budget::{LineTokenCounter, TokenBudget, assemble_text, estimate_tokens};
use crate::encoding::{EncodingDecision, StreamDecodeFailure, validate_file_encoding};
use crate::model::ToolResponse;
use crate::paths::io_error_message;
use std::fs;
use std::path::Path;

#[derive(Clone, Copy)]
pub(super) struct TextWindow {
    pub(super) offset: usize,
    pub(super) limit: Option<usize>,
    pub(super) character: Option<usize>,
}

impl TextWindow {
    pub(super) fn new(
        offset: Option<usize>,
        limit: Option<usize>,
        character: Option<usize>,
    ) -> Self {
        Self {
            offset: offset.unwrap_or(1),
            limit,
            character,
        }
    }

    pub(super) fn validate(self) -> Result<(), String> {
        for (name, value) in [
            ("offset", Some(self.offset)),
            ("limit", self.limit),
            ("character", self.character),
        ] {
            if value == Some(0) {
                return Err(format!(
                    "Invalid {name} value: 0. Expected an integer >= 1."
                ));
            }
        }
        Ok(())
    }

    fn arguments(self, encoding: Option<&str>) -> String {
        let mut args = format!("offset={}", self.offset);
        if let Some(character) = self.character {
            args.push_str(&format!(", character={character}"));
        }
        if let Some(limit) = self.limit {
            args.push_str(&format!(", limit={limit}"));
        }
        if let Some(encoding) = encoding {
            args.push_str(&format!(", encoding={}", serde_json::json!(encoding)));
        }
        args
    }
}

pub(super) fn read_text_file(
    path: &Path,
    path_display: &str,
    window: TextWindow,
    explicit_encoding: Option<&str>,
    binary_type: Option<&str>,
    budget: TokenBudget,
) -> ToolResponse {
    match read_text_page(
        path,
        path_display,
        window,
        explicit_encoding,
        binary_type,
        budget.value,
    ) {
        Ok(page) => page.into_response(explicit_encoding, budget),
        Err(TextIssue::Warning(message)) => ToolResponse::text(message),
        Err(TextIssue::Error(message)) => ToolResponse::error(message),
    }
}

pub(super) enum TextIssue {
    Warning(String),
    Error(String),
}

impl From<String> for TextIssue {
    fn from(message: String) -> Self {
        Self::Error(message)
    }
}

pub(super) fn read_text_page(
    path: &Path,
    path_display: &str,
    window: TextWindow,
    explicit_encoding: Option<&str>,
    binary_type: Option<&str>,
    collection_budget: usize,
) -> Result<TextPage, TextIssue> {
    window.validate()?;
    #[cfg(feature = "office")]
    if super::office::supports(path) {
        if explicit_encoding.is_some() {
            return Err(TextIssue::Error(
                "The encoding parameter does not apply to Office documents.".to_string(),
            ));
        }
        let bytes = super::office::extract(path)?;
        let text = std::str::from_utf8(&bytes)
            .map_err(|_| "Office extraction produced invalid UTF-8.".to_string())?;
        let total =
            text.bytes().filter(|&byte| byte == b'\n').count() + usize::from(!text.is_empty());
        let mut collector = LineCollector::new(window, collection_budget, total, true, None)?;
        let exhausted = collector.push(text);
        return collector.finish(exhausted);
    }

    let file_size = fs::metadata(path)
        .map_err(|error| io_error_message(path, &error))?
        .len();
    let validated = match validate_file_encoding(path, explicit_encoding) {
        Ok(EncodingDecision::Text(validated)) => validated,
        Ok(EncodingDecision::Binary) => {
            return Err(binary_error_message(path_display, binary_type).into());
        }
        Ok(EncodingDecision::Rejected(rejection)) => {
            return Err(rejection.message(path_display).into());
        }
        Err(error) => return Err(io_error_message(path, &error).into()),
    };
    let mut collector = LineCollector::new(
        window,
        collection_budget,
        validated.total_lines,
        file_size <= TOTAL_COUNT_SIZE_LIMIT,
        validated.transcoding_note(),
    )?;
    let exhausted = match validated.stream_text(path, |chunk| collector.push(chunk)) {
        Ok(exhausted) => exhausted,
        Err(StreamDecodeFailure::Io(error)) => return Err(io_error_message(path, &error).into()),
        Err(StreamDecodeFailure::Malformed) => {
            return Err(validated.malformed_rejection().message(path_display).into());
        }
    };
    collector.finish(exhausted)
}

pub(super) struct TextPage {
    pub(super) window: TextWindow,
    pub(super) lines: Vec<String>,
    pub(super) total_lines: usize,
    pub(super) total_is_known: bool,
    pub(super) transcoding_note: Option<String>,
    // Only the final stored line can be incomplete. If the budget later
    // removes that line, the next request resumes at its beginning.
    next_character: Option<usize>,
}

impl TextPage {
    pub(super) fn continuation(&self, shown: usize) -> Option<TextWindow> {
        let character = if shown == self.lines.len() {
            self.next_character
        } else {
            None
        };
        let finished = shown - usize::from(character.is_some());
        let offset = self.window.offset.saturating_add(finished);
        if offset > self.total_lines || self.window.limit.is_some_and(|limit| finished >= limit) {
            return None;
        }
        Some(TextWindow {
            offset,
            character,
            limit: self.window.limit.map(|limit| limit - finished),
        })
    }

    fn output(&self, shown: usize, encoding: Option<&str>) -> String {
        let first = self.window.offset;
        let last = first + (shown - 1);
        let total = self.total_lines;
        let mut span = line_span(first, last);
        let next = self.continuation(shown);
        if self.total_is_known || (next.is_none() && last == total) {
            span.push_str(&format!(" of {total}"));
        }
        let mut notes = Vec::new();
        if let Some(note) = &self.transcoding_note {
            notes.push(note.clone());
        }
        notes.push(match next {
            Some(cursor) => format!(
                "(Partial: {span} shown. Continue with {}.)",
                cursor.arguments(encoding)
            ),
            None if last == total => format!("(Complete: reached end of file; {span} shown.)"),
            None => format!("(Complete: requested range; {span} shown.)"),
        });
        assemble_text(&self.lines[..shown], &notes)
    }

    fn into_response(mut self, encoding: Option<&str>, budget: TokenBudget) -> ToolResponse {
        let fits =
            |output: &str| output.len() <= budget.value || estimate_tokens(output) <= budget.value;
        for shown in (1..=self.lines.len()).rev() {
            let output = self.output(shown, encoding);
            if fits(&output) {
                return ToolResponse::text(output);
            }
        }
        if self.fit_first_fragment(|page| fits(&page.output(1, encoding))) {
            return ToolResponse::text(self.output(1, encoding));
        }
        ToolResponse::error(format!(
            "{}={} is too small to return the required continuation note. Increase it and retry.",
            budget.variable, budget.value
        ))
    }

    /// Fall back to a nonempty scalar prefix only when no complete line (or
    /// capped fragment) fits. The probe includes each caller's exact footer.
    pub(super) fn fit_first_fragment(&mut self, mut fits: impl FnMut(&Self) -> bool) -> bool {
        self.lines.truncate(1);
        let line = std::mem::take(&mut self.lines[0]);
        let (_, content) = line.split_once('\t').expect("numbered line");
        let prefix_len = line.len() - content.len();
        let boundaries = content
            .char_indices()
            .map(|(index, _)| index)
            .collect::<Vec<_>>();
        let first = self.window.character.unwrap_or(1);
        let probe = |page: &mut Self, count: usize| {
            page.lines[0].clear();
            page.lines[0].push_str(&line[..prefix_len + boundaries[count]]);
            page.next_character = Some(first + count);
        };
        let mut low = 1;
        let mut high = boundaries.len();
        let mut best = 0;
        while low < high {
            let count = low + (high - low) / 2;
            probe(self, count);
            if fits(self) {
                best = count;
                low = count + 1;
            } else {
                high = count;
            }
        }
        if best == 0 {
            return false;
        }
        probe(self, best);
        true
    }
}

struct LineCollector {
    page: TextPage,
    budget: usize,
    line_number: usize,
    current_prefix: String,
    current_chars: usize,
    current_ends_with_cr: bool,
    body_bytes: usize,
    body_tokens: Option<LineTokenCounter>,
    invalid_character: bool,
}

impl LineCollector {
    fn new(
        window: TextWindow,
        budget: usize,
        total_lines: usize,
        total_is_known: bool,
        transcoding_note: Option<String>,
    ) -> Result<Self, TextIssue> {
        if total_lines == 0 {
            return Err(TextIssue::Warning(
                "Warning: the file exists but is empty.".to_string(),
            ));
        }
        if total_lines < window.offset {
            let noun = if total_lines == 1 { "line" } else { "lines" };
            return Err(TextIssue::Warning(format!(
                "Warning: the file has only {total_lines} {noun}, but offset={} was requested.",
                window.offset
            )));
        }
        Ok(Self {
            page: TextPage {
                window,
                lines: Vec::new(),
                total_lines,
                total_is_known,
                transcoding_note,
                next_character: None,
            },
            budget,
            line_number: 1,
            current_prefix: String::new(),
            current_chars: 0,
            current_ends_with_cr: false,
            body_bytes: 0,
            body_tokens: None,
            invalid_character: false,
        })
    }

    fn skip_chars(&self) -> usize {
        if self.line_number == self.page.window.offset {
            self.page.window.character.unwrap_or(1) - 1
        } else {
            0
        }
    }

    fn push(&mut self, mut text: &str) -> bool {
        // The validation pass already counted the entire file. Skip preceding
        // lines bytewise, and stop the second decoding pass once the page ends.
        let offset = self.page.window.offset;
        if self.line_number < offset {
            let skip = offset - self.line_number;
            let breaks = text.bytes().filter(|&byte| byte == b'\n').count();
            if breaks < skip {
                self.line_number += breaks;
                return true;
            }
            let (end, _) = text
                .match_indices('\n')
                .nth(skip - 1)
                .expect("counted LF exists");
            self.line_number = offset;
            text = &text[end + 1..];
        }
        for ch in text.chars() {
            if ch == '\n' {
                if !self.finish_line() {
                    return false;
                }
                continue;
            }
            self.current_chars += 1;
            self.current_ends_with_cr = ch == '\r';
            let count = self.current_chars.saturating_sub(self.skip_chars());
            if (1..=MAX_LINE_CHARS).contains(&count) {
                self.current_prefix.push(ch);
            } else if count > MAX_LINE_CHARS + usize::from(self.current_ends_with_cr) {
                // One extra CR may be the start of CRLF. Any more data proves
                // the fragment is partial, even at a decoder chunk boundary.
                return self.finish_line();
            }
        }
        true
    }

    fn finish_line(&mut self) -> bool {
        let skip = self.skip_chars();
        let length = self.current_chars - usize::from(self.current_ends_with_cr);
        if skip > 0 && skip >= length {
            self.invalid_character = true;
            return false;
        }
        let available = length - skip;
        if available > MAX_LINE_CHARS {
            self.page.next_character = Some(skip + MAX_LINE_CHARS + 1);
        } else if self.current_ends_with_cr && available < MAX_LINE_CHARS {
            self.current_prefix.pop();
        }
        let rendered = format!("{}\t{}", self.line_number, self.current_prefix);
        // o200k is byte-based. Only initialize the tokenizer if bytes alone
        // can no longer prove the assembled body fits.
        self.body_bytes = self
            .body_bytes
            .saturating_add(rendered.len())
            .saturating_add(usize::from(!self.page.lines.is_empty()));
        let over_budget = self.body_bytes > self.budget && {
            let counter = self.body_tokens.get_or_insert_with(|| {
                let mut counter = LineTokenCounter::default();
                for previous in &self.page.lines {
                    counter.push(previous);
                }
                counter
            });
            counter.push(&rendered) > self.budget
        };
        self.page.lines.push(rendered);
        self.line_number += 1;
        self.current_prefix.clear();
        self.current_chars = 0;
        self.current_ends_with_cr = false;
        !over_budget
            && self.page.next_character.is_none()
            && self.page.lines.len() < self.page.window.limit.unwrap_or(UNBOUNDED_LINE_LIMIT)
    }

    fn finish(mut self, exhausted: bool) -> Result<TextPage, TextIssue> {
        if exhausted {
            if self.line_number != self.page.total_lines {
                return Err(TextIssue::Error(
                    "The file changed while it was being read. Retry.".to_string(),
                ));
            }
            // A final LF creates an empty last line, including when offset
            // skips directly to that line.
            self.finish_line();
        }
        if self.invalid_character {
            return Err(TextIssue::Error(format!(
                "Invalid character value: {}. Position exceeds the length of line {}.",
                self.page.window.character.unwrap_or(1),
                self.page.window.offset
            )));
        }
        debug_assert!(!self.page.lines.is_empty());
        Ok(self.page)
    }
}

fn line_span(first: usize, last: usize) -> String {
    if first == last {
        format!("line {first}")
    } else {
        format!("lines {first}-{last}")
    }
}

#[cfg(test)]
mod tests {
    use super::{TextWindow, read_text_file};
    use crate::ToolContent;
    use crate::budget::TokenBudget;
    use std::fs;

    #[test]
    fn budget_stops_at_a_unicode_line_boundary() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("budget.txt");
        fs::write(
            &path,
            ["界".repeat(20), "文".repeat(20), "字".repeat(20)].join("\n"),
        )
        .unwrap();
        let response = read_text_file(
            &path,
            "budget.txt",
            TextWindow::new(None, None, None),
            None,
            None,
            TokenBudget {
                value: 50,
                variable: "FASTCTX_TOKEN_BUDGET",
            },
        );
        assert!(!response.is_error);
        let ToolContent::Text(output) = &response.content[0] else {
            panic!("expected text");
        };
        assert_eq!(
            output,
            &format!(
                "1\t{}\n\n(Partial: line 1 of 3 shown. Continue with offset=2.)",
                "界".repeat(20)
            )
        );
        assert!(output.is_char_boundary(output.len()));
    }

    #[test]
    fn budget_too_small_for_one_line_returns_an_actionable_error() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("tiny-budget.txt");
        fs::write(&path, "content\nmore").unwrap();
        let response = read_text_file(
            &path,
            "tiny-budget.txt",
            TextWindow::new(None, None, None),
            None,
            None,
            TokenBudget {
                value: 1,
                variable: "FASTCTX_TOKEN_BUDGET",
            },
        );
        assert!(response.is_error);
        assert_eq!(
            response.content,
            vec![ToolContent::Text(
                "FASTCTX_TOKEN_BUDGET=1 is too small to return the required continuation note. Increase it and retry."
                    .to_string()
            )]
        );
    }
}
