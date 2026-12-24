use super::*;
use std::{
    fs,
    io::{Cursor, Read, Write},
    net::TcpListener,
};

#[test]
fn merge_keeps_edited_notes_and_ids() {
    let mut p = demo();
    p.papers[0].doi = "10.123/x".into();
    p.papers[0].notes[0] = "自定义".into();
    p.papers[0].archived = true;
    let i = p.add(Paper {
        title: "another title".into(),
        doi: " https://doi.org/10.123/X ".into(),
        venue: "A".into(),
        ..Default::default()
    });
    assert_eq!(i, 0);
    assert_eq!(p.papers.len(), 3);
    assert_eq!(p.papers[i].venue, "A");
    assert_eq!(p.papers[i].notes[0], "自定义");
    assert!(p.selected().contains(&i));
    assert_eq!(p.evidence(1).unwrap().paper, 0);
}

#[test]
fn require_source_and_correct_page() {
    let mut p = demo();
    let quote = p.evidence(1).unwrap().quote.clone();
    assert_eq!(p.pin(0, 1, 0, &quote), Ok(1));
    assert_eq!(p.evidence.len(), 15);
    assert!(p.pin(0, 0, 0, &quote).is_err());
    assert!(p.pin(0, 1, 0, "  ").is_err());
    assert!(p.pin(0, 2, 0, "made up").is_err());
    assert!(p.pin(0, 1, 6, &quote).is_err());
    let mut p = Project::new(1);
    p.add(Paper {
        summary: "Our study found a difference between the groups.".into(),
        ..Default::default()
    });
    assert_eq!(p.extract(0, false), 1);
    assert_eq!(p.evidence(1).unwrap().page, 0);
}

#[test]
fn references_follow_first_use() {
    let mut p = demo();
    p.sections.truncate(1);
    p.sections[0].text = "甲[E6] 乙[E1] 丙[E7] 再[E6] [E0] [E200] [Example](test)".into();
    let md = p.render_report(true);
    assert!(md.contains("甲[1]〔[E6](#e6)〕 乙[2]〔[E1](#e1)〕 丙[1]"));
    assert_eq!(md.matches("### E6\n").count(), 1);
    assert!(
        md.contains("E0 待核实") && md.contains("E200 待核实") && md.contains("[Example](test)")
    );
    assert!(md.contains("[1] 示例作者 2") && md.contains("[2] 示例作者 1"));
    assert!(!md.contains("示例作者 3"));
}

fn export_text(p: &Project, k: &str) -> String {
    String::from_utf8(files::export(p, k).unwrap()).unwrap()
}
#[test]
fn compact_adjacent_citations() {
    let mut p = demo();
    p.sections[0].text = "[E1][E2][E3][E6]".into();
    assert!(p
        .render_report(true)
        .contains("[1]〔[E1](#e1)、[E2](#e2)、[E3](#e3)〕[2]"));
}
#[test]
fn page_exports() {
    let mut p = demo();
    p.papers[1].selected = false;
    p.papers[0].notes[0] = "a|b\nc".into();
    let matrix = export_text(&p, "matrix");
    assert!(matrix.contains("a\\|b c"));
    assert!(
        !matrix.contains("概念图辅助阅读")
            && !export_text(&p, "library").contains("概念图辅助阅读")
    );
    assert!(export_text(&p, "sources").contains("引用章节　1. 研究背景与问题"));
    assert_eq!(files::markdown_target(&p, 5).0, "md");
    p.outline();
    p.sections.swap(0, 1);
    assert_eq!(files::markdown_target(&p, 0).0, "outline");
    let outline = export_text(&p, "outline");
    assert!(
        outline.contains("## 1. 研究方法与数据")
            && outline.contains("界定范围")
            && outline.contains("**E1**")
    );
    assert_eq!(p.history.len(), 1);
    assert!(files::export(&p, "md").is_err());
    for kind in ["md", "matrix", "sources", "library", "outline"] {
        assert!(files::export(&Project::new(1), kind).is_err());
    }
}

#[test]
fn docx_and_metadata() {
    let mut p = demo();
    p.papers[0].title = "=a,\"x&b\"".into();
    let bytes = files::export(&p, "docx").unwrap();
    let mut doc = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut xml = String::new();
    doc.by_name("word/document.xml")
        .unwrap()
        .read_to_string(&mut xml)
        .unwrap();
    roxmltree::Document::parse(&xml).unwrap();
    assert!(xml.contains("&amp;") && !xml.contains("](#e1)"));
    assert!(export_text(&p, "csv").contains("'=a,"));
    assert_eq!(export_text(&p, "ris").matches("ER  -").count(), 3);
    assert_eq!(export_text(&p, "bib").matches("@misc{").count(), 3);
}

#[test]
fn config_skips_secrets() {
    let db = Store {
        projects: vec![demo()],
        cfg: Config {
            oa: "secret1".into(),
            ss: "secret2".into(),
            key: "secret3".into(),
            ..Default::default()
        },
        ..Default::default()
    };
    let data = serde_json::to_string(&db).unwrap();
    assert!(!data.contains("secret"));
    let loaded: Store = serde_json::from_str(&data).unwrap();
    assert_eq!(loaded.projects[0].report(), db.projects[0].report());
}

#[test]
fn old_note_import() {
    let path = std::env::temp_dir().join(format!("pa3-test-{}.json", std::process::id()));
    fs::write(&path,r#"{"result":{"paper":{"title":"test","authors":["A","B"],"year":2024},"note":{"methods":"interview"}}}"#).unwrap();
    let items = files::legacy(&path).unwrap();
    fs::remove_file(path).unwrap();
    assert_eq!(items[0].notes[1], "interview");
    assert_eq!(items[0].authors, "A；B");
}

fn mock_model(content: &str, anthropic: bool) -> Config {
    let server = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/v1", server.local_addr().unwrap());
    let data = if anthropic {
        serde_json::json!({"content":[{"text":content}]})
    } else {
        serde_json::json!({"choices":[{"message":{"content":content}}]})
    }
    .to_string();
    std::thread::spawn(move || {
        let (mut sock, _) = server.accept().unwrap();
        sock.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let mut request = Vec::new();
        let mut buf = [0; 4096];
        loop {
            let n = sock.read(&mut buf).unwrap();
            if n == 0 {
                break;
            }
            request.extend_from_slice(&buf[..n]);
            if let Some(i) = request.windows(4).position(|w| w == b"\r\n\r\n") {
                let head = String::from_utf8_lossy(&request[..i]).to_ascii_lowercase();
                let len = head
                    .lines()
                    .find_map(|l| l.strip_prefix("content-length: "))
                    .unwrap()
                    .parse::<usize>()
                    .unwrap();
                if request.len() >= i + 4 + len {
                    assert!(head.starts_with(if anthropic {
                        "post /v1/messages "
                    } else {
                        "post /v1/chat/completions "
                    }));
                    break;
                }
            }
        }
        write!(sock,"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",data.len(),data).unwrap();
    });
    Config {
        url,
        model: "local-test".into(),
        anthropic,
        ..Default::default()
    }
}
#[test]
fn mock_model_rejects_hallucinated_evidence() {
    let p = demo();
    assert!(net::write(&mock_model("文字 [E2]", false), &p, 0).is_err());
    assert!(net::write(&mock_model("缺少参考依据", true), &p, 0).is_err());
    assert_eq!(
        net::write(&mock_model("文字 [E1]", true), &p, 0).unwrap(),
        "文字 [E1]"
    );
    let c = mock_model(
        r#"{"items":[{"page":1,"col":0,"quote":"完全虚构的证据","note":"bad"},{"page":1,"col":1,"quote":"采用分组对照。","note":"good"}]}"#,
        false,
    );
    let hits = net::matrix(&c, &p.papers[0], true).unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].3, "good");
    let c = mock_model(r#"{"sections":[{"name":"test","links":[1,17]}]}"#, false);
    assert_eq!(net::outline(&c, &p).unwrap()[0].links, vec![1]);
}

#[test]
fn workspace_and_examples() {
    let Some(base) = std::env::var_os("PAPER_TEST_OUTPUT") else {
        return;
    };
    let base = PathBuf::from(base);
    assert_eq!(home(), base.join("workspace"));
    fs::create_dir_all(&base).unwrap();
    let mut db = Store {
        projects: vec![demo()],
        ..Default::default()
    };
    db.save().unwrap();
    db.projects[0].topic = "阅读策略与学习效果（虚构示例）".into();
    db.save().unwrap();
    let loaded = Store::load().unwrap();
    assert!(home().join("workspace.bak").is_file());
    let p = &loaded.projects[0];
    assert_eq!(p.title(), db.projects[0].title());
    for (kind, label) in [
        ("md", "综述"),
        ("matrix", "对比矩阵"),
        ("outline", "大纲"),
        ("library", "文献库"),
        ("sources", "引用溯源"),
    ] {
        let path = base.join(format!("示例{label}.md"));
        atomic(&path, &files::export(p, kind).unwrap()).unwrap();
    }
    if let Some(pdf) = std::env::var_os("PAPER_TEST_PDF") {
        let paper = files::import(std::path::Path::new(&pdf)).unwrap();
        assert!(paper.pages.iter().any(|s| !s.is_empty()));
        assert!(pdf_path(&paper.digest).exists());
        println!("PDF passed • {} pages", paper.pages.len());
    }
}
#[test]
fn historical_project_is_separate() {
    let p = history_example();
    assert!(p.archived_run);
    assert_eq!(p.papers.len(), 39);
    assert_eq!(p.sections.len(), 19);
    assert!(p.sections[0].text.contains("手势"));
    assert!(!Project::new(2).archived_run);
}
