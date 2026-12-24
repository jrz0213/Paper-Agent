use crate::model::*;
use serde_json::Value;
use std::{
    fs,
    io::{Cursor, Write},
    path::Path,
};

pub fn parse_pdf(bytes: &[u8], title: &str) -> Result<Paper, String> {
    if bytes.len() > 64 * 1024 * 1024 {
        return Err("PDF 超过 64 MB".into());
    }
    let d = lopdf::Document::load_mem(bytes).map_err(|_| "PDF 损坏或格式不支持")?;
    if d.is_encrypted() {
        return Err("请先解除 PDF 密码".into());
    }
    let mut pages = Vec::new();
    for i in d.get_pages().keys() {
        let text = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut s = String::new();
            let _ = pdf_extract::output_doc_page(
                &d,
                &mut pdf_extract::PlainTextOutput::new(&mut s),
                *i,
            );
            clean(&s)
        }))
        .unwrap_or_default();
        pages.push(if text.is_empty() {
            clean(&d.extract_text(&[*i]).unwrap_or_default())
        } else {
            text
        })
    }
    if pages.iter().all(|p| p.is_empty()) {
        return Err("未读到文字层。扫描件请先进行 OCR".into());
    }
    Ok(Paper {
        digest: cache(bytes)?,
        pages,
        title: title.into(),
        source: "本地 PDF".into(),
        ..Default::default()
    })
}
pub fn import(path: &Path) -> Result<Paper, String> {
    let title = path
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();
    if fs::metadata(path).map_err(|e| e.to_string())?.len() > 64 * 1024 * 1024 {
        return Err("每份文件最多 64 MB".into());
    }
    let bytes = fs::read(path).map_err(|e| e.to_string())?;
    if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("pdf"))
    {
        parse_pdf(&bytes, &title)
    } else {
        let text = String::from_utf8(bytes).map_err(|_| "请使用 UTF-8 文本")?;
        if text.trim().is_empty() {
            return Err("文档为空".into());
        }
        Ok(Paper {
            title,
            pages: vec![text],
            source: "本地文本".into(),
            ..Default::default()
        })
    }
}
fn strval(v: &Value) -> String {
    if v.is_number() {
        v.to_string()
    } else if let Some(a) = v.as_array() {
        a.iter().map(strval).collect::<Vec<_>>().join("；")
    } else {
        v.as_str().unwrap_or_default().into()
    }
}
pub fn legacy(path: &Path) -> Result<Vec<Paper>, String> {
    if fs::metadata(path).map_err(|e| e.to_string())?.len() > 64 * 1024 * 1024 {
        return Err("每份文件最多 64 MB".into());
    }
    let v: Value = serde_json::from_slice(&fs::read(path).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    let note = &v["result"]["note"];
    let list = if let Some(a) = v["selected_papers"].as_array() {
        a.clone()
    } else {
        vec![v["result"]["paper"].clone()]
    };
    let mut items = vec![];
    for r in list {
        if !r["title"].is_string() {
            continue;
        }
        items.push(Paper {
            title: strval(&r["title"]),
            authors: strval(&r["authors"]),
            year: strval(&r["year"]),
            venue: strval(&r["venue"]),
            doi: strval(&r["doi"]),
            url: strval(&r["url"]),
            pdf_url: strval(&r["pdf_url"]),
            source: format!("2.2 · {}", strval(&r["source"])),
            summary: strval(&r["abstract"]),
            notes: [
                "main_question",
                "methods",
                "datasets",
                "main_results",
                "limitations",
            ]
            .map(|s| strval(&note[s])),
            ..Default::default()
        });
    }
    if items.is_empty() {
        Err("请选择 V2.2 的 search_ranked_results.json 或 note.json".into())
    } else {
        Ok(items)
    }
}
fn xml(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_control() || *c == '\t')
        .collect::<String>()
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
pub fn docx(text: &str) -> Result<Vec<u8>, String> {
    let mut w = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let mut body = String::new();
    for line in text.lines() {
        let (size, s) = if let Some(s) = line.strip_prefix("# ") {
            (38, s)
        } else if let Some(s) = line.strip_prefix("## ") {
            (30, s)
        } else {
            (23, line)
        };
        if s.is_empty() {
            continue;
        }
        let bold = if size > 23 {
            "<w:b/><w:color w:val=\"31365E\"/>"
        } else {
            ""
        };
        body += &format!(
            r#"<w:p><w:pPr><w:spacing w:after="160" w:line="360"/></w:pPr><w:r><w:rPr><w:rFonts w:ascii="Calibri" w:eastAsia="微软雅黑"/>{bold}<w:sz w:val="{size}"/></w:rPr><w:t xml:space="preserve">{}</w:t></w:r></w:p>"#,
            xml(s)
        )
    }
    let document = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>{body}</w:body></w:document>"#
    );
    for (name, data) in [
        (
            "[Content_Types].xml",
            r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#,
        ),
        (
            "_rels/.rels",
            r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#,
        ),
        ("word/document.xml", document.as_str()),
    ] {
        w.start_file(name, zip::write::SimpleFileOptions::default())
            .map_err(|e| e.to_string())?;
        w.write_all(data.as_bytes()).map_err(|e| e.to_string())?;
    }
    Ok(w.finish().map_err(|e| e.to_string())?.into_inner())
}
fn csv(s: &str) -> String {
    let v = clean(s).replace('"', "\"\"");
    let guard = if v.starts_with(['=', '-', '+', '@']) {
        "'"
    } else {
        ""
    };
    format!("\"{guard}{v}\"")
}
pub fn export(p: &Project, kind: &str) -> Result<Vec<u8>, String> {
    match kind {
        "md" | "docx" if p.sections.iter().all(|s| s.text.trim().is_empty()) => {
            return Err("暂无正文，可先在大纲编辑页导出研究大纲".into())
        }
        "docx" => return docx(&p.report()),
        "md" => return Ok(p.render_report(true).into_bytes()),
        "outline" | "sources" | "library" | "matrix" => {
            return markdown(p, kind).map(String::into_bytes)
        }
        "csv" | "ris" | "bib" => {}
        _ => return Err("不支持的文件格式".into()),
    }
    let mut text = String::new();
    if kind == "csv" {
        text = format!(
            "\u{feff}题名,作者,年份,DOI,来源,{},证据编号与出处\r\n",
            COLS.join(",")
        )
    }
    let selected = p.selected();
    if selected.is_empty() {
        return Err("请先选择文献".into());
    }
    for i in selected {
        let a = &p.papers[i];
        if kind == "csv" {
            let links = a
                .links
                .iter()
                .flatten()
                .filter_map(|id| {
                    p.evidence(*id)
                        .map(|e| format!("E{} {} {}", id, location(e.page), e.quote))
                })
                .collect::<Vec<_>>()
                .join(" / ");
            let row = [&a.title, &a.authors, &a.year, &a.doi, &a.source]
                .into_iter()
                .chain(a.notes.iter())
                .chain([&links])
                .map(|v| csv(v))
                .collect::<Vec<_>>()
                .join(",");
            text += &format!("{row}\r\n");
        } else if kind == "ris" {
            text += "TY  - GEN\r\n";
            for (k, v) in [
                ("TI", &a.title),
                ("PY", &a.year),
                ("DO", &a.doi),
                ("UR", &a.url),
                ("JO", &a.venue),
            ] {
                if !v.is_empty() {
                    text += &format!("{k}  - {}\r\n", clean(v))
                }
            }
            for author in a
                .authors
                .split([';', '；'])
                .filter(|s| !s.trim().is_empty())
            {
                text += &format!("AU  - {}\r\n", clean(author))
            }
            text += "ER  -\r\n\r\n"
        } else if kind == "bib" {
            text += &format!("@misc{{paper{},\n", i + 1);
            for (k, v) in [
                ("title", &a.title),
                ("year", &a.year),
                ("doi", &a.doi),
                ("url", &a.url),
                ("author", &a.authors),
                ("howpublished", &a.venue),
            ] {
                if v.is_empty() {
                    continue;
                }
                let mut val = clean(v).replace(['{', '}', '\\'], "");
                if k == "author" {
                    val = val.replace([';', '；'], " and ")
                }
                for c in ['&', '%', '#', '_', '$'] {
                    val = val.replace(c, &format!("\\{c}"))
                }
                text += &format!("  {k} = {{{val}}},\n")
            }
            text += "}\n\n"
        }
    }
    Ok(text.into_bytes())
}
pub fn table_md(p: &Project) -> String {
    fn cell(t: &str) -> String {
        clean(t).replace('|', "\\|")
    }
    let mut md = format!(
        "# {} · 文献对比矩阵\n\n|文献|{}|\n|---|---|---|---|---|---|\n",
        cell(p.title()),
        COLS.join("|")
    );
    let mut refs = String::new();
    for i in p.selected() {
        let a = &p.papers[i];
        md += &format!("|{}|", cell(&a.reference()));
        for c in 0..5 {
            md += &cell(&a.notes[c]);
            for n in &a.links[c] {
                if let Some(e) = p.evidence(*n) {
                    md += &format!(" [E{n}](#e{n})");
                    refs += &format!(
                        "### E{n}\n\n{} · {} · {}\n\n> {}\n\n",
                        clean(&a.title),
                        location(e.page),
                        COLS[c],
                        e.quote.replace('\n', "\n> ")
                    )
                }
            }
            md += "|"
        }
        md += "\n"
    }
    if refs.is_empty() {
        md
    } else {
        format!("{md}\n## 引用原文\n\n{refs}")
    }
}

pub fn markdown_target(p: &Project, view: usize) -> (&'static str, &'static str) {
    match view {
        1 => ("library", "导出文献 MD"),
        2 => ("matrix", "导出矩阵 MD"),
        3 => ("sources", "导出证据 MD"),
        4 => ("outline", "导出大纲 MD"),
        _ if p.sections.iter().any(|s| !s.text.trim().is_empty()) => ("md", "导出综述 MD"),
        _ if !p.sections.is_empty() => ("outline", "导出大纲 MD"),
        _ if !p.evidence.is_empty() => ("sources", "导出证据 MD"),
        _ if !p.papers.is_empty() => ("library", "导出文献 MD"),
        _ => ("md", "导出 Markdown"),
    }
}

fn markdown(p: &Project, kind: &str) -> Result<String, String> {
    let mut out = String::new();
    match kind {
        "matrix" | "library" => {
            let selected = p.selected();
            if selected.is_empty() {
                return Err("请先在文献库勾选文献".into());
            }
            if kind == "matrix" {
                return Ok(table_md(p));
            }
            out += &format!("# {} · 文献库\n\n", p.title());
            for (n, i) in selected.into_iter().enumerate() {
                let a = &p.papers[i];
                out += &format!(
                    "## {}. {}\n\n{}\n\n",
                    n + 1,
                    clean(&a.title),
                    clean(&a.reference())
                );
                for (label, s) in [("来源", &a.source), ("标签", &a.tags), ("摘要", &a.summary)]
                {
                    if !s.trim().is_empty() {
                        out += &format!("**{label}**　{s}\n\n")
                    }
                }
            }
        }
        "sources" => {
            if p.evidence.is_empty() {
                return Err("暂无原文证据，请先提取或手动摘录".into());
            }
            out += &format!("# {} · 引用溯源\n\n", p.title());
            let cited: Vec<_> = p.sections.iter().map(|s| ids(&s.text)).collect();
            for (i, e) in p.evidence.iter().enumerate() {
                let id = i + 1;
                out += &format!(
                    "## E{id}\n\n{}\n\n{} · {}\n\n> {}\n\n",
                    clean(&p.papers[e.paper].reference()),
                    COLS[e.col],
                    location(e.page),
                    e.quote.replace('\n', "\n> ")
                );
                let sections = cited
                    .iter()
                    .enumerate()
                    .filter_map(|(j, ns)| {
                        ns.contains(&id)
                            .then(|| format!("{}. {}", j + 1, p.sections[j].name))
                    })
                    .collect::<Vec<_>>();
                if !sections.is_empty() {
                    out += &format!("引用章节　{}\n\n", sections.join("、"))
                }
            }
        }
        "outline" => {
            if p.sections.is_empty() {
                return Err("请先添加章节".into());
            }
            out += &format!("# {} · 研究大纲\n\n", p.title());
            for (i, s) in p.sections.iter().enumerate() {
                out += &format!("## {}. {}\n\n", i + 1, s.name);
                if !s.instruction.is_empty() {
                    out += &format!("**写作要求**　{}\n\n", s.instruction)
                }
                for id in &s.links {
                    if let Some(e) = p.evidence(*id) {
                        out += &format!(
                            "- **E{id}** · {} · {} · {}\n  > {}\n\n",
                            clean(&p.papers[e.paper].reference()),
                            location(e.page),
                            COLS[e.col],
                            e.quote.replace('\n', "\n  > ")
                        )
                    } else {
                        out += &format!("- E{id} 待核实\n\n")
                    }
                }
            }
        }
        _ => return Err("未知的导出内容".into()),
    }
    Ok(out)
}
