#![cfg(feature = "office")]

mod common;

use common::{error_text, normalized, text};
use fastctx::read_tool::{ReadRequest, read_file};
use serde_json::json;
use std::fs::File;
use std::io::Write;
use std::path::Path;
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

fn package(path: &Path, parts: &[(&str, &str)]) {
    let mut zip = ZipWriter::new(File::create(path).unwrap());
    for &(name, content) in parts {
        zip.start_file(name, SimpleFileOptions::default()).unwrap();
        zip.write_all(content.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
}

fn request(path: &Path) -> ReadRequest {
    serde_json::from_value(json!({"file_path": normalized(path)})).unwrap()
}

#[test]
fn docx_keeps_chinese_runs_breaks_and_table_columns_with_line_paging() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("正文.DOCX");
    let document = r#"<w:document xmlns:w="urn:word"><w:body>
        <w:p><w:r><w:t>中&#25991; &amp; &#x1F680;</w:t></w:r><w:r><w:t>Rust</w:t><w:tab/><w:t>工具</w:t>
        <w:br/><w:t><![CDATA[<next>]]></w:t></w:r></w:p>
        <w:tbl><w:tr>
        <w:tc><w:p><w:r><w:t>甲</w:t></w:r></w:p></w:tc>
        <w:tc><w:p><w:r><w:t>乙</w:t></w:r></w:p></w:tc>
        </w:tr></w:tbl></w:body></w:document>"#;
    package(
        &path,
        &[
            ("word/document.xml", document),
            ("word/media/unused.png", "ignored"),
        ],
    );
    let output = text(read_file(request(&path)));
    assert!(
        output.contains("1\t中文 & 🚀Rust\t工具\n2\t<next>\n3\t甲\t乙"),
        "{output}"
    );
    assert!(!output.contains("ignored"));
    let mut page = request(&path);
    page.offset = Some(2);
    page.limit = Some(1);
    let output = text(read_file(page));
    assert!(
        output.contains("2\t<next>") && output.contains("Complete: requested range"),
        "{output}"
    );
    assert!(!output.contains("甲"));
}

#[test]
fn pptx_follows_presentation_order_and_excludes_unlisted_slides() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("slides.pptx");
    package(
        &path,
        &[
            (
                "ppt/presentation.xml",
                r#"<p:presentation xmlns:p="urn:p" xmlns:r="urn:r">
          <p:sldIdLst><p:sldId id="256" r:id="second"/><p:sldId id="257" r:id="first"/></p:sldIdLst>
          </p:presentation>"#,
            ),
            (
                "ppt/_rels/presentation.xml.rels",
                r#"<Relationships>
          <Relationship Id="first" Target="slides/slide1.xml"/>
          <Relationship Id="second" Target="/ppt/slides/slide10.xml"/>
          <Relationship Id="url" TargetMode="External" Target="https://example.invalid/"/>
          </Relationships>"#,
            ),
            (
                "ppt/slides/slide1.xml",
                "<sld><p><r><t>末页</t></r></p></sld>",
            ),
            (
                "ppt/slides/slide2.xml",
                "<sld><p><r><t>隐藏副本</t></r></p></sld>",
            ),
            (
                "ppt/slides/slide10.xml",
                "<sld><p><r><t>首页</t></r></p></sld>",
            ),
        ],
    );
    let output = text(read_file(request(&path)));
    assert!(
        output.contains("1\t[Slide 1]\n2\t首页\n3\t[Slide 2]\n4\t末页"),
        "{output}"
    );
    assert!(!output.contains("隐藏副本"));
}

const WORKBOOK: &str = r#"<workbook xmlns:r="urn:r"><sheets>
    <sheet name="第一 &amp; 二" sheetId="2" r:id="b"/>
    <sheet name="数据" sheetId="1" r:id="a"/>
    </sheets></workbook>"#;
const RELS: &str = r#"<Relationships>
    <Relationship Id="a" Target="/xl/worksheets/sheet1.xml"/>
    <Relationship Id="b" Target="worksheets/sheet2.xml"/>
    </Relationships>"#;

#[test]
fn xlsx_orders_sheets_handles_rich_and_inline_text_and_shows_sparse_cell_addresses() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("tables.xlsx");
    package(
        &path,
        &[
            ("xl/workbook.xml", WORKBOOK),
            ("xl/_rels/workbook.xml.rels", RELS),
            (
                "xl/sharedStrings.xml",
                r#"<sst><si><r><t>快</t></r><r><t>速</t></r><rPh><t>pinyin</t></rPh></si></sst>"#,
            ),
            (
                "xl/worksheets/sheet1.xml",
                r#"<worksheet><sheetData><row r="4">
             <c r="D4" t="inlineStr"><is><t>行内</t></is></c><c r="E4" t="b"><v>1</v></c>
             </row></sheetData></worksheet>"#,
            ),
            (
                "xl/worksheets/sheet2.xml",
                r#"<worksheet><sheetData><row r="1">
             <c r="A1" t="s"><v>0</v></c><c r="C1"><f>6*7</f><v>42</v></c><c r="D1"><f>C1+1</f></c>
             </row></sheetData></worksheet>"#,
            ),
        ],
    );
    let output = text(read_file(request(&path)));
    assert!(
        output.contains(
            "1\t[Sheet 第一 & 二]\n2\tA1=快速\tC1=42\tD1=C1+1\n3\t[Sheet 数据]\n4\tD4=行内\tE4=TRUE"
        ),
        "{output}"
    );
    assert!(!output.contains("pinyin") && !output.contains("6*7"));
}

#[test]
fn office_participates_in_mixed_batches_and_hex_still_reads_raw_bytes() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("notes.docx");
    let note = temp.path().join("note.txt");
    std::fs::write(&note, "plain").unwrap();
    package(
        &path,
        &[(
            "word/document.xml",
            "<document><p><t>one</t></p><p><t>two</t></p></document>",
        )],
    );
    let batch = serde_json::from_value(json!({"files":[
        {"path":normalized(&path), "limit":1}, {"path":normalized(&note)}
    ]}))
    .unwrap();
    let output = text(read_file(batch));
    assert!(
        output.contains("1\tone")
            && output.contains("1\tplain")
            && output.contains("Complete: 2 files processed"),
        "{output}"
    );
    assert!(!output.contains("2\ttwo"));
    let mut hex = request(&path);
    hex.view = Some("hex".into());
    hex.limit = Some(1);
    let dump = text(read_file(hex));
    assert!(dump.to_ascii_lowercase().contains("50 4b 03 04"), "{dump}");
    let mut encoded = request(&path);
    encoded.encoding = Some("gbk".into());
    assert!(error_text(read_file(encoded)).contains("encoding"));
    let mut pdf = request(&path);
    pdf.pages = Some("1".into());
    assert!(error_text(read_file(pdf)).contains("PDF"));
}

#[test]
fn docx_resumes_long_paragraphs_at_a_unicode_character_boundary() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("long.docx");
    let document = format!(
        "<document><p><t>{}末尾</t></p></document>",
        "汉".repeat(2000)
    );
    package(&path, &[("word/document.xml", &document)]);
    let first = text(read_file(request(&path)));
    assert!(
        first.contains("offset=1, character=2001") && !first.contains("末尾"),
        "{first}"
    );
    let mut continuation = request(&path);
    continuation.character = Some(2001);
    let second = text(read_file(continuation));
    assert!(
        second.contains("1\t末尾") && second.contains("line 1 of 1"),
        "{second}"
    );
}

#[test]
fn invalid_archives_and_malformed_or_unbounded_xml_are_explicit_errors() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("bad.docx");
    std::fs::write(&path, b"not a package").unwrap();
    assert!(error_text(read_file(request(&path))).contains("ZIP"));
    package(&path, &[("other.xml", "<document/>")]);
    assert!(error_text(read_file(request(&path))).contains("word/document.xml"));
    for xml in [
        "<document><p><t>truncated",
        "<document><p></document>",
        "<!DOCTYPE document><document/>",
        "<document><t>&unknown;</t></document>",
        "<document/>&amp;",
        "<![CDATA[unexpected]]><document/>",
        "<wrong/>",
    ] {
        package(&path, &[("word/document.xml", xml)]);
        assert!(error_text(read_file(request(&path))).contains("XML"));
    }
    let deep = format!(
        "<document>{}{}</document>",
        "<p>".repeat(257),
        "</p>".repeat(257)
    );
    package(&path, &[("word/document.xml", &deep)]);
    assert!(error_text(read_file(request(&path))).contains("nesting"));
}

#[test]
fn spreadsheet_rejects_external_sheet_targets_and_dangling_shared_strings() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("bad.xlsx");
    let external = RELS.replace(
        r#"Target="worksheets/sheet2.xml""#,
        r#"TargetMode="External" Target="https://example.invalid/sheet.xml""#,
    );
    package(
        &path,
        &[
            ("xl/workbook.xml", WORKBOOK),
            ("xl/_rels/workbook.xml.rels", &external),
        ],
    );
    assert!(error_text(read_file(request(&path))).contains("relationship"));
    package(
        &path,
        &[
            ("xl/workbook.xml", WORKBOOK),
            ("xl/_rels/workbook.xml.rels", RELS),
            (
                "xl/worksheets/sheet2.xml",
                r#"<worksheet><row><c t="s"><v>999</v></c></row></worksheet>"#,
            ),
        ],
    );
    assert!(error_text(read_file(request(&path))).contains("shared string"));
}

#[test]
fn shared_string_repetition_cannot_expand_past_the_output_bound() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("large.xlsx");
    let shared = format!("<sst><si><t>{}</t></si></sst>", "x".repeat(32_000));
    let sheet = format!(
        "<worksheet><row>{}</row></worksheet>",
        r#"<c t="s"><v>0</v></c>"#.repeat(530)
    );
    package(
        &path,
        &[
            ("xl/workbook.xml", WORKBOOK),
            ("xl/_rels/workbook.xml.rels", RELS),
            ("xl/sharedStrings.xml", &shared),
            ("xl/worksheets/sheet2.xml", &sheet),
        ],
    );
    assert!(error_text(read_file(request(&path))).contains("16 MiB"));
}
