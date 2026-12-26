//! Request-ordered text batching with one shared token budget and exact continuations.

use super::text_file::{TextIssue, TextPage, TextWindow};
use super::{BatchReadEntry, ReadRequest, image_file, pdf, text_file};
use crate::binary::detect_binary_type;
use crate::budget::{
    ExactPrefixCounter, READ_TOKEN_BUDGET_ENV, TokenBudget, estimate_tokens, tool_token_budget,
};
use crate::encoding::canonical_encoding_label;
use crate::model::ToolResponse;
use crate::paths::{
    canonical_existing, display_path, io_error_message, missing_read_file_message, parse_input_path,
};
use serde::Serialize;
use std::fs;
use std::io::Read;

const MAX_BATCH_FILES: usize = 32;

#[derive(Clone, Debug, Serialize)]
struct ContinuationEntry {
    path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    offset: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    character: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    limit: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    encoding: Option<String>,
}

struct PreparedEntry {
    path: String,
    outcome: PreparedOutcome,
}

enum PreparedOutcome {
    Content(TextPage),
    Message(String),
}

pub(super) fn read_text_files(mut request: ReadRequest) -> ToolResponse {
    let mut entries = request
        .files
        .take()
        .expect("batch shape was validated by read_file");
    if !(1..=MAX_BATCH_FILES).contains(&entries.len()) {
        return ToolResponse::error(format!(
            "Invalid files value: expected 1 to 32 entries, got {}.",
            entries.len()
        ));
    }
    for (parameter, present) in [
        ("offset", request.offset.is_some()),
        ("character", request.character.is_some()),
        ("encoding", request.encoding.is_some()),
    ] {
        if present {
            return ToolResponse::error(format!(
                "The top-level {parameter} parameter cannot be combined with files; set it inside the files entries instead."
            ));
        }
    }
    for (parameter, present) in [
        ("pages", request.pages.is_some()),
        ("pdf_mode", request.pdf_mode.is_some()),
        ("view", request.view.is_some()),
    ] {
        if present {
            return ToolResponse::error(format!(
                "The {parameter} parameter cannot be combined with files; PDFs, images, and hex view are single-file reads."
            ));
        }
    }
    if request.limit == Some(0) {
        return ToolResponse::error("Invalid limit value: 0. Expected an integer >= 1.");
    }
    for entry in &mut entries {
        entry.limit = entry.limit.or(request.limit);
    }
    if let Err(error) = validate_entries(&entries) {
        return ToolResponse::error(error);
    }
    let budget = match tool_token_budget(READ_TOKEN_BUDGET_ENV) {
        Ok(budget) => budget,
        Err(error) => return ToolResponse::error(error),
    };
    pack_entries(entries, budget)
}

fn validate_entries(entries: &[BatchReadEntry]) -> Result<(), String> {
    for entry in entries {
        TextWindow::new(entry.offset, entry.limit, entry.character).validate()?;
        if let Some(encoding) = entry.encoding.as_deref()
            && let Err(rejection) = canonical_encoding_label(encoding)
        {
            return Err(rejection.message(""));
        }
    }
    Ok(())
}

fn pack_entries(entries: Vec<BatchReadEntry>, budget: TokenBudget) -> ToolResponse {
    let total = entries.len();
    let mut progress = entries
        .iter()
        .map(ContinuationEntry::from_request)
        .map(Some)
        .collect::<Vec<_>>();
    let mut packed = PackedText::default();

    for (index, entry) in entries.iter().enumerate() {
        let prepared = prepare_entry(entry, budget.value);
        match prepared.outcome {
            PreparedOutcome::Message(message) => {
                let segment = format!("=== {} ===\n{message}", prepared.path);
                let mut proposed = progress.clone();
                proposed[index] = None;
                if !packed.fits(&segment, &proposed, total, budget.value) {
                    if packed.body.is_empty() {
                        return budget_too_small(budget);
                    }
                    break;
                }
                packed.push(&segment);
                progress = proposed;
            }
            PreparedOutcome::Content(mut content) => {
                let mut shown = largest_fitting_prefix(
                    &mut packed,
                    &prepared.path,
                    entry,
                    &content,
                    &progress,
                    index,
                    total,
                    budget.value,
                );
                if shown == 0 {
                    if !packed.body.is_empty() {
                        break;
                    }
                    if !content.fit_first_fragment(|page| {
                        let mut proposed = progress.clone();
                        proposed[index] = progress_after(entry, page, 1);
                        let segment = content_segment(&prepared.path, page, 1);
                        packed.fits(&segment, &proposed, total, budget.value)
                    }) {
                        return budget_too_small(budget);
                    }
                    shown = 1;
                }
                let proposed = progress_after(entry, &content, shown);
                let segment = content_segment(&prepared.path, &content, shown);
                progress[index] = proposed;
                packed.push(&segment);
                if progress[index].is_some() {
                    break;
                }
            }
        }
    }

    packed.body.push_str(&batch_terminal(&progress, total));
    if packed.body.len() > budget.value && estimate_tokens(&packed.body) > budget.value {
        return budget_too_small(budget);
    }
    ToolResponse::text(packed.body)
}

fn prepare_entry(entry: &BatchReadEntry, collection_budget: usize) -> PreparedEntry {
    let parsed = parse_input_path(&entry.path);
    let input_display = display_path(&parsed);
    if !parsed.is_absolute() {
        return PreparedEntry {
            path: input_display,
            outcome: PreparedOutcome::Message(missing_read_file_message(&entry.path)),
        };
    }
    let metadata = match fs::metadata(&parsed) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return PreparedEntry {
                path: input_display,
                outcome: PreparedOutcome::Message(missing_read_file_message(&entry.path)),
            };
        }
        Err(error) => {
            return PreparedEntry {
                path: input_display,
                outcome: PreparedOutcome::Message(io_error_message(&parsed, &error)),
            };
        }
    };
    let path = canonical_existing(&parsed).unwrap_or(parsed);
    let path_display = display_path(&path);
    if metadata.is_dir() {
        return PreparedEntry {
            path: path_display.clone(),
            outcome: PreparedOutcome::Message(format!(
                "{path_display} is a directory, not a file. Use the glob tool to list its contents."
            )),
        };
    }
    if !metadata.is_file() {
        return PreparedEntry {
            path: path_display.clone(),
            outcome: PreparedOutcome::Message(format!(
                "Cannot read non-regular file: {path_display}. Only regular files are supported."
            )),
        };
    }
    let mut prefix = Vec::new();
    if let Err(error) =
        fs::File::open(&path).and_then(|file| file.take(8 * 1024).read_to_end(&mut prefix))
    {
        return PreparedEntry {
            path: path_display,
            outcome: PreparedOutcome::Message(io_error_message(&path, &error)),
        };
    }
    if pdf::is_pdf(&path, &prefix) {
        return PreparedEntry {
            path: path_display,
            outcome: PreparedOutcome::Message(
                "PDF files cannot be included in files. Read this file separately with file_path and optional pages/pdf_mode."
                    .to_string(),
            ),
        };
    }
    if image_file::detect_image_mime(&path, &prefix).is_some() {
        return PreparedEntry {
            path: path_display,
            outcome: PreparedOutcome::Message(
                "Image files cannot be included in files. Read this file separately with file_path."
                    .to_string(),
            ),
        };
    }
    let outcome = match text_file::read_text_page(
        &path,
        &path_display,
        TextWindow::new(entry.offset, entry.limit, entry.character),
        entry.encoding.as_deref(),
        detect_binary_type(&prefix),
        collection_budget,
    ) {
        Ok(content) => PreparedOutcome::Content(content),
        Err(TextIssue::Warning(message) | TextIssue::Error(message)) => {
            PreparedOutcome::Message(message)
        }
    };
    PreparedEntry {
        path: path_display,
        outcome,
    }
}

#[allow(clippy::too_many_arguments)]
fn largest_fitting_prefix(
    packed: &mut PackedText,
    path: &str,
    entry: &BatchReadEntry,
    content: &TextPage,
    progress: &[Option<ContinuationEntry>],
    index: usize,
    total: usize,
    budget: usize,
) -> usize {
    let maximum = content.lines.len();
    let mut fits = |shown: usize| {
        let mut proposed = progress.to_vec();
        proposed[index] = progress_after(entry, content, shown);
        let segment = content_segment(path, content, shown);
        packed.fits(&segment, &proposed, total, budget)
    };

    // Probing the whole slice first is what makes the search sound: dropping the last line
    // can also drop this file from the continuation array, so `fits` is only monotonic
    // below `maximum`. Returning here also keeps the common all-fits entry at one probe
    // instead of a full binary search that re-tokenizes the whole response each step.
    if fits(maximum) {
        return maximum;
    }
    if maximum <= 1 {
        return 0;
    }
    let mut best = 0;
    let mut low = 1;
    let mut high = maximum - 1;
    while low <= high {
        let shown = low + (high - low) / 2;
        if fits(shown) {
            best = best.max(shown);
            low = shown.saturating_add(1);
        } else if shown == 1 {
            break;
        } else {
            high = shown - 1;
        }
    }
    best
}

fn progress_after(
    entry: &BatchReadEntry,
    content: &TextPage,
    shown: usize,
) -> Option<ContinuationEntry> {
    let next = content.continuation(shown)?;
    Some(ContinuationEntry {
        path: continuation_path(&entry.path),
        offset: Some(next.offset),
        character: next.character,
        limit: next.limit,
        encoding: entry.encoding.clone(),
    })
}

fn content_segment(path: &str, content: &TextPage, shown: usize) -> String {
    let first = content.window.offset;
    let last = first.saturating_add(shown.saturating_sub(1));
    let header = if content.total_is_known {
        format!(
            "=== {path} (lines {first}-{last} of {}) ===",
            content.total_lines
        )
    } else {
        format!("=== {path} (lines {first}-{last}) ===")
    };
    let mut segment = header;
    if let Some(note) = &content.transcoding_note {
        segment.push('\n');
        segment.push_str(note);
    }
    for line in &content.lines[..shown] {
        segment.push('\n');
        segment.push_str(line);
    }
    segment
}

/// Accepted file segments never change. Count each accepted prefix once;
/// only the proposed segment and its continuation vary between probes.
#[derive(Default)]
struct PackedText {
    body: String,
    counted: usize,
    tokens: ExactPrefixCounter,
}

impl PackedText {
    fn push(&mut self, segment: &str) {
        self.body.push_str(segment);
        self.body.push_str("\n\n");
    }

    fn fits(
        &mut self,
        candidate: &str,
        progress: &[Option<ContinuationEntry>],
        total: usize,
        budget: usize,
    ) -> bool {
        let suffix = format!("{candidate}\n\n{}", batch_terminal(progress, total));
        if self.body.len().saturating_add(suffix.len()) <= budget {
            return true;
        }
        if self.counted < self.body.len() {
            if self
                .tokens
                .append(&self.body[self.counted..], None)
                .is_err()
            {
                self.counted = 0;
                self.tokens = ExactPrefixCounter::default();
                return estimate_tokens(&format!("{}{suffix}", self.body)) <= budget;
            }
            self.counted = self.body.len();
        }
        let checkpoint = self.tokens.checkpoint();
        self.tokens
            .count_with_suffix(&checkpoint, &suffix, None)
            .unwrap_or_else(|_| estimate_tokens(&format!("{}{suffix}", self.body)))
            <= budget
    }
}

fn batch_terminal(progress: &[Option<ContinuationEntry>], total: usize) -> String {
    let pending = progress.iter().flatten().collect::<Vec<_>>();
    if pending.is_empty() {
        let noun = if total == 1 { "file" } else { "files" };
        return format!("(Complete: {total} {noun} processed.)");
    }
    let json = serde_json::to_string(&pending).expect("continuation entries serialize");
    let processed = total - pending.len();
    format!("(Partial: {processed} of {total} files processed. Continue with files={json}.)")
}

fn budget_too_small(budget: TokenBudget) -> ToolResponse {
    ToolResponse::error(format!(
        "{}={} is too small to return the required continuation note. Increase it and retry.",
        budget.variable, budget.value
    ))
}

fn continuation_path(input: &str) -> String {
    display_path(&parse_input_path(input))
}

impl ContinuationEntry {
    fn from_request(entry: &BatchReadEntry) -> Self {
        Self {
            path: continuation_path(&entry.path),
            offset: entry.offset,
            character: entry.character,
            limit: entry.limit,
            encoding: entry.encoding.clone(),
        }
    }
}
