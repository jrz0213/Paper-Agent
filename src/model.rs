use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

pub const COLS: [&str; 5] = [
    "研究问题",
    "方法与设计",
    "样本与数据",
    "主要发现",
    "局限与展望",
];
pub const SOURCES: [&str; 3] = ["OpenAlex", "arXiv", "Semantic Scholar"];
pub fn short(s: &str, n: usize) -> String {
    let mut chars = s.chars();
    let mut a: String = chars.by_ref().take(n).collect();
    if chars.next().is_some() {
        a.push('…')
    }
    a
}
pub fn clean(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}
pub fn doi(s: &str) -> String {
    let s = s.trim().to_lowercase();
    for prefix in [
        "https://doi.org/",
        "http://doi.org/",
        "https://dx.doi.org/",
        "http://dx.doi.org/",
        "doi:",
    ] {
        if let Some(v) = s.strip_prefix(prefix) {
            return v.trim().into();
        }
    }
    s
}
#[derive(Default, Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Paper {
    pub title: String,
    pub authors: String,
    pub year: String,
    pub venue: String,
    pub doi: String,
    pub url: String,
    pub pdf_url: String,
    pub source: String,
    pub digest: String,
    pub summary: String,
    pub pages: Vec<String>,
    pub tags: String,
    pub star: bool,
    pub selected: bool,
    pub archived: bool,
    pub notes: [String; 5],
    pub links: [Vec<usize>; 5],
}
impl Paper {
    pub fn same(&self, b: &Self) -> bool {
        if !self.digest.is_empty() && self.digest == b.digest {
            return true;
        }
        if !self.doi.is_empty() && !b.doi.is_empty() {
            return doi(&self.doi) == doi(&b.doi);
        }
        if !self.url.is_empty() && self.url == b.url {
            return true;
        }
        clean(&self.title).to_lowercase() == clean(&b.title).to_lowercase()
            && !self.title.is_empty()
            && (self.year == b.year || self.year.is_empty() || b.year.is_empty())
            && (self.digest.is_empty() || b.digest.is_empty())
    }
    pub fn merge(&mut self, b: Self) {
        macro_rules! fill{($($a:ident),*)=>{$(if self.$a.is_empty(){self.$a=b.$a;})*}}
        fill!(authors, year, venue, doi, url, pdf_url, summary, digest, pages);
        if !self.source.contains(&b.source) {
            self.source = format!("{} · {}", self.source, b.source);
        }
        for i in 0..5 {
            if self.notes[i].is_empty() {
                self.notes[i] = b.notes[i].clone()
            }
        }
        self.archived = false;
        self.selected = true;
    }
    pub fn reference(&self) -> String {
        [
            self.authors.clone(),
            self.title.clone(),
            self.venue.clone(),
            self.year.clone(),
            if self.doi.is_empty() {
                self.url.clone()
            } else {
                format!("https://doi.org/{}", self.doi)
            },
        ]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(". ")
    }
    pub fn page(&self, page: usize) -> &str {
        if page == 0 {
            &self.summary
        } else {
            self.pages.get(page - 1).map(String::as_str).unwrap_or("")
        }
    }
}
#[derive(Serialize, Deserialize, Clone)]
pub struct Evidence {
    pub paper: usize,
    pub page: usize,
    pub quote: String,
    pub col: usize,
}
pub fn location(page: usize) -> String {
    if page == 0 {
        "摘要".into()
    } else {
        format!("第 {page} 页")
    }
}
#[derive(Default, Serialize, Deserialize, Clone)]
pub struct Section {
    pub name: String,
    pub instruction: String,
    pub links: Vec<usize>,
    pub text: String,
}
#[derive(Default, Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Project {
    pub archived_run: bool,
    pub name: String,
    pub topic: String,
    pub papers: Vec<Paper>,
    pub evidence: Vec<Evidence>,
    pub sections: Vec<Section>,
    pub demo: bool,
    pub history: Vec<Vec<Section>>,
}
#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Config {
    pub url: String,
    pub model: String,
    pub anthropic: bool,
    pub cap: usize,
    pub deep: usize,
    #[serde(skip)]
    pub key: String,
    #[serde(skip)]
    pub oa: String,
    #[serde(skip)]
    pub ss: String,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            url: "https://api.openai.com/v1".into(),
            model: String::new(),
            anthropic: false,
            cap: 15,
            deep: 5,
            key: String::new(),
            oa: String::new(),
            ss: String::new(),
        }
    }
}
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Store {
    pub projects: Vec<Project>,
    pub active: usize,
    pub cfg: Config,
}
pub fn history_example() -> Project {
    serde_json::from_str(include_str!("../assets/history.json")).expect("embedded research")
}
pub fn home() -> PathBuf {
    std::env::var_os("YANJI_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_else(|| ".".into()))
                .join("Yanji")
                .join("Desktop3")
        })
}
pub fn pdf_path(digest: &str) -> PathBuf {
    home().join("pdf").join(format!("{digest}.pdf"))
}
pub fn cache(bytes: &[u8]) -> Result<String, String> {
    let key = format!("{:x}", Sha256::digest(bytes));
    let path = pdf_path(&key);
    fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
    if !path.exists() {
        atomic(&path, bytes)?
    }
    Ok(key)
}
pub fn atomic(file: &Path, bytes: &[u8]) -> Result<(), String> {
    let tmp = file.with_extension(format!("tmp-{}", std::process::id()));
    fs::write(&tmp, bytes)
        .and_then(|_| fs::rename(&tmp, file))
        .map_err(|e| e.to_string())
}
impl Store {
    pub fn load() -> Result<Self, String> {
        let path = home().join("workspace.json");
        let mut d: Store = if path.exists() {
            serde_json::from_slice(&fs::read(path).map_err(|e| e.to_string())?)
                .map_err(|e| format!("无法读取工作区：{e}"))?
        } else {
            Store::default()
        };
        if d.projects.is_empty() {
            d.projects.push(history_example());
        }
        if d.active >= d.projects.len() {
            d.active = 0
        }
        for p in &d.projects {
            if p.evidence.iter().any(|e| {
                e.col >= COLS.len()
                    || e.quote.trim().is_empty()
                    || !p
                        .papers
                        .get(e.paper)
                        .is_some_and(|a| a.page(e.page).contains(&e.quote))
            }) {
                return Err("原文索引与工作区不一致，请检查 workspace.bak".into());
            }
        }
        Ok(d)
    }
    pub fn save(&self) -> Result<(), String> {
        fs::create_dir_all(home()).map_err(|e| e.to_string())?;
        let p = home().join("workspace.json");
        if p.exists() {
            fs::copy(&p, p.with_extension("bak")).map_err(|e| e.to_string())?;
        }
        atomic(&p, &serde_json::to_vec(self).map_err(|e| e.to_string())?)
    }
}
pub fn snippets(text: &str) -> Vec<String> {
    let mut out = vec![];
    let mut buf = String::new();
    let mut len = 0;
    for c in text.chars() {
        buf.push(c);
        len += 1;
        if (matches!(c, '。' | '？' | '！' | '\n' | '；' | '.' | '!' | '?') && len >= 18)
            || len >= 370
        {
            if !buf.trim().is_empty() {
                out.push(buf.trim().to_owned())
            }
            buf.clear();
            len = 0;
        }
    }
    if !buf.trim().is_empty() {
        out.push(buf.trim().to_owned())
    }
    out
}
pub fn tokens(text: &str) -> Vec<(String, Option<usize>)> {
    let mut s = text;
    let mut out = vec![];
    while let Some(a) = s.find("[E") {
        let rest = &s[a + 2..];
        let Some(z) = rest.find(']') else { break };
        if let Ok(n) = rest[..z].parse::<usize>() {
            out.push((s[..a].into(), None));
            out.push((format!("[E{n}]"), Some(n)));
        } else {
            out.push((s[..a + 2].into(), None));
            s = rest;
            continue;
        }
        s = &rest[z + 1..];
    }
    out.push((s.into(), None));
    out
}
pub fn ids(text: &str) -> BTreeSet<usize> {
    tokens(text).into_iter().filter_map(|(_, id)| id).collect()
}
impl Project {
    pub fn new(n: usize) -> Self {
        Self {
            name: format!("新研究 {n:02}"),
            ..Default::default()
        }
    }
    pub fn title(&self) -> &str {
        if self.topic.trim().is_empty() {
            &self.name
        } else {
            self.topic.trim()
        }
    }
    pub fn add(&mut self, mut paper: Paper) -> usize {
        paper.doi = doi(&paper.doi);
        paper.selected = true;
        if let Some(i) = self.papers.iter().position(|p| p.same(&paper)) {
            self.papers[i].merge(paper);
            return i;
        }
        self.papers.push(paper);
        self.papers.len() - 1
    }
    pub fn selected(&self) -> Vec<usize> {
        self.papers
            .iter()
            .enumerate()
            .filter_map(|(i, p)| (p.selected && !p.archived).then_some(i))
            .collect()
    }
    pub fn evidence(&self, id: usize) -> Option<&Evidence> {
        self.evidence.get(id.checked_sub(1)?)
    }
    pub fn pin(
        &mut self,
        paper: usize,
        page: usize,
        col: usize,
        quote: &str,
    ) -> Result<usize, String> {
        let quote = quote.trim();
        if col >= 5
            || quote.is_empty()
            || !self
                .papers
                .get(paper)
                .is_some_and(|p| p.page(page).contains(quote))
        {
            return Err("原文中未找到这段引文".into());
        }
        let id =
            if let Some(i) = self.evidence.iter().position(|e| {
                e.paper == paper && e.page == page && e.quote == quote && e.col == col
            }) {
                i + 1
            } else {
                self.evidence.push(Evidence {
                    paper,
                    page,
                    quote: quote.into(),
                    col,
                });
                self.evidence.len()
            };
        let p = &mut self.papers[paper];
        if !p.links[col].contains(&id) {
            p.links[col].push(id)
        }
        if p.notes[col].is_empty() {
            p.notes[col] = quote.into()
        }
        Ok(id)
    }
    pub fn extract(&mut self, index: usize, full: bool) -> usize {
        let p = &self.papers[index];
        let patterns = [
            vec![
                "研究目的",
                "研究问题",
                "旨在",
                "探讨",
                "objective",
                "we present",
                "we study",
                "investigate",
                "aim ",
            ],
            vec![
                "随机",
                "方法",
                "采用",
                "模型",
                "method",
                "approach",
                "using",
                "we used",
                "we propose",
            ],
            vec![
                "样本",
                "例患者",
                "数据集",
                "受试者",
                "dataset",
                "sample",
                "participants",
                "subjects",
            ],
            vec![
                "发现", "提高", "结果", "表明", "显著", "results", "found", "show", "improv",
                "increase", "decrease",
            ],
            vec![
                "限制",
                "局限",
                "未来",
                "仍需",
                "limitations",
                "future",
                "further research",
            ],
        ];
        let mut found: [Option<(usize, String)>; 5] = Default::default();
        let pages = if full { p.pages.len() } else { 0 };
        let mut first = None;
        for page in (1..=pages).chain(std::iter::once(0)) {
            for s in snippets(p.page(page)) {
                if s.chars().count() < 12 {
                    continue;
                }
                if first.is_none() {
                    first = Some((page, s.clone()))
                }
                let l = s.to_lowercase();
                for c in [4, 2, 3, 1, 0] {
                    if found[c].is_none() && patterns[c].iter().any(|k| l.contains(k)) {
                        found[c] = Some((page, s.clone()));
                        break;
                    }
                }
                if found.iter().all(Option::is_some) {
                    break;
                }
            }
            if found.iter().all(Option::is_some) {
                break;
            }
        }
        if found.iter().all(Option::is_none) {
            found[0] = first
        }
        let mut count = 0;
        for (c, hit) in found.into_iter().enumerate() {
            if let Some((page, s)) = hit {
                if self.pin(index, page, c, &s).is_ok() {
                    count += 1
                }
            }
        }
        count
    }
    pub fn snapshot(&mut self) {
        if !self.sections.is_empty() {
            self.history.push(self.sections.clone());
            if self.history.len() > 12 {
                self.history.remove(0);
            }
        }
    }
    pub fn outline(&mut self) {
        self.snapshot();
        let sel = self.selected();
        self.sections = [
            "研究背景与问题",
            "研究方法与数据",
            "主要发现与分歧",
            "研究局限与展望",
        ]
        .iter()
        .enumerate()
        .map(|(i, title)| {
            let links = self
                .evidence
                .iter()
                .enumerate()
                .filter(|(_, e)| sel.contains(&e.paper) && [0, 1, 1, 2, 3][e.col] == i)
                .map(|(id, _)| id + 1)
                .collect();
            Section {
                name: title.to_string(),
                instruction: [
                    "界定范围与研究动机",
                    "比较样本、方法与实验设计",
                    "梳理结果，区分共识与差异",
                    "区分已知限制与尚待验证的问题",
                ][i]
                    .into(),
                links,
                text: String::new(),
            }
        })
        .collect()
    }
    pub fn excerpts(&self, i: usize) -> String {
        self.sections[i]
            .links
            .iter()
            .filter_map(|id| {
                self.evidence(*id).map(|e| {
                    format!(
                        "《{}》原文摘录：“{}” [E{}]",
                        self.papers[e.paper].title, e.quote, id
                    )
                })
            })
            .collect::<Vec<_>>()
            .join("\n\n")
    }
    pub fn report(&self) -> String {
        self.render_report(false)
    }
    pub fn render_report(&self, md: bool) -> String {
        let mut text = format!("# {}\n\n", self.title());
        let mut seen = vec![];
        let mut links = BTreeSet::new();
        for (i, s) in self.sections.iter().enumerate() {
            text += &format!("## {}. {}\n\n", i + 1, s.name);
            let mut previous = None;
            for (t, id) in tokens(&s.text) {
                if let Some(n) = id {
                    if let Some(e) = self.evidence(n) {
                        if !seen.contains(&e.paper) {
                            seen.push(e.paper)
                        }
                        links.insert(n);
                        let pos = seen.iter().position(|x| *x == e.paper).unwrap() + 1;
                        let marker = if md {
                            format!("[E{n}](#e{n})")
                        } else {
                            format!("E{n}")
                        };
                        if previous == Some(pos) && text.ends_with('〕') {
                            text.pop();
                            text += &format!("、{marker}〕");
                        } else {
                            text += &format!("[{pos}]〔{marker}〕");
                        }
                        previous = Some(pos);
                    } else {
                        previous = None;
                        text += &format!("〔E{n} 待核实〕")
                    }
                } else {
                    if !t.is_empty() {
                        previous = None;
                    }
                    text += &t
                }
            }
            text += "\n\n"
        }
        if !seen.is_empty() {
            text += "## 参考文献\n\n";
            for (i, id) in seen.iter().enumerate() {
                text += &format!("[{}] {}\n\n", i + 1, self.papers[*id].reference())
            }
            text += "## 引用原文索引\n\n";
            for id in links {
                let e = self.evidence(id).unwrap();
                let pos = seen.iter().position(|x| *x == e.paper).unwrap() + 1;
                if md {
                    text += &format!(
                        "### E{id}\n\n[{pos}] {} · {} · {}\n\n> {}\n\n",
                        clean(&self.papers[e.paper].title),
                        location(e.page),
                        COLS[e.col],
                        e.quote.replace('\n', "\n> ")
                    )
                } else {
                    text += &format!("E{id} · [{pos}] {} · {}\n\n", location(e.page), e.quote)
                }
            }
        }
        text
    }
}
