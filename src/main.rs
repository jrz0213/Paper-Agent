#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod files;
mod model;
mod net;
mod style;
#[cfg(test)]
mod tests;
mod views;
use eframe::egui::*;
use model::*;
use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, Sender},
        Arc,
    },
    time::{Duration, Instant},
};
use style::*;

const APP_NAME: &str = "研迹 · Research Desk";
const NAV: [(&str, &str); 7] = [
    ("\u{e80f}", "研究工作台"),
    ("\u{e8f1}", "文献库"),
    ("\u{e80a}", "对比矩阵"),
    ("\u{e71b}", "引用溯源"),
    ("\u{e8fd}", "大纲编辑"),
    ("\u{e70f}", "综述写作"),
    ("\u{e713}", "模型与设置"),
];
enum Event {
    Status(String),
    Done(Box<Project>, usize, String),
    Failed(String),
}
struct Work {
    rx: Receiver<Event>,
    cancel: Arc<AtomicBool>,
    label: String,
}
struct Desk {
    brand: TextureHandle,
    db: Store,
    view: usize,
    query: String,
    filter: String,
    sources: [bool; 3],
    years: [String; 2],
    exclude: String,
    advanced: bool,
    tab: usize,
    reader: Option<(usize, usize, Option<usize>)>,
    needle: String,
    col: usize,
    focus_column: Option<usize>,
    sec: usize,
    edit: Option<usize>,
    draft: Paper,
    task: Option<Work>,
    notice: String,
    dirty: Option<Instant>,
    blocked: bool,
    preview: bool,
}
fn main() -> eframe::Result {
    let _lock = if std::env::var_os("PAPER_TEST_SCREEN").is_none() {
        let lock = std::fs::create_dir_all(home())
            .and_then(|_| {
                std::fs::File::options()
                    .read(true)
                    .write(true)
                    .create(true)
                    .truncate(false)
                    .open(home().join("desktop.lock"))
            })
            .and_then(|f| {
                f.try_lock()?;
                Ok(f)
            });
        match lock {
            Ok(f) => Some(f),
            Err(e) => {
                rfd::MessageDialog::new()
                    .set_title(APP_NAME)
                    .set_description(format!(
                        "无法独占打开工作区。请检查是否已打开应用，或检查数据目录的写入权限。\n{e}"
                    ))
                    .show();
                return Ok(());
            }
        }
    } else {
        None
    };
    let size = if std::env::var_os("PAPER_TEST_SCREEN").is_some()
        && std::env::var_os("PAPER_TEST_SMALL").is_some()
    {
        [940., 645.]
    } else {
        if std::env::var_os("PAPER_TEST_SCREEN").is_some() {
            [1466., 730.]
        } else {
            [1360., 820.]
        }
    };
    let vp = ViewportBuilder::default()
        .with_inner_size(size)
        .with_min_inner_size([940., 645.])
        .with_icon(logo());
    eframe::run_native(
        APP_NAME,
        eframe::NativeOptions {
            viewport: vp,
            ..Default::default()
        },
        Box::new(|cc| {
            setup(&cc.egui_ctx);
            Ok(Box::new(Desk::new(&cc.egui_ctx)))
        }),
    )
}
fn logo() -> IconData {
    let img = image::load_from_memory(include_bytes!("../assets/yanji.png"))
        .expect("embedded icon")
        .resize_exact(128, 128, image::imageops::FilterType::Lanczos3)
        .to_rgba8();
    IconData {
        width: img.width(),
        height: img.height(),
        rgba: img.into_raw(),
    }
}
impl Desk {
    fn new(ctx: &Context) -> Self {
        let icon = logo();
        let brand = ctx.load_texture(
            "yanji",
            ColorImage::from_rgba_unmultiplied(
                [icon.width as usize, icon.height as usize],
                &icon.rgba,
            ),
            TextureOptions::LINEAR,
        );
        let initial = if std::env::var_os("PAPER_TEST_SCREEN").is_some() {
            Ok(Store {
                projects: vec![Project::new(1)],
                ..Default::default()
            })
        } else {
            Store::load()
        };
        let (db, notice, blocked) = match initial {
            Ok(db) => (db, String::new(), false),
            Err(e) => (
                Store {
                    projects: vec![Project::new(1)],
                    ..Default::default()
                },
                format!("{e} · 已暂停覆盖保存"),
                true,
            ),
        };
        let mut d = Self {
            brand,
            db,
            notice,
            blocked,
            view: 0,
            query: String::new(),
            filter: String::new(),
            sources: [true; 3],
            years: Default::default(),
            exclude: String::new(),
            advanced: false,
            tab: 0,
            reader: None,
            needle: String::new(),
            col: 0,
            focus_column: None,
            sec: 0,
            edit: None,
            draft: Default::default(),
            task: None,
            dirty: None,
            preview: false,
        };
        if d.db.projects[d.db.active].archived_run {
            d.view = 5;
            d.preview = true;
        }
        if let Ok(v) = std::env::var("PAPER_TEST_SCREEN") {
            d.view = v.parse::<usize>().unwrap_or(0).min(6);
            if d.view > 0 {
                d.db.projects = vec![if d.view == 5 {
                    d.preview = true;
                    history_example()
                } else {
                    demo()
                }];
                d.db.active = 0;
                if d.view == 3 {
                    d.reader = Some((0, 1, Some(1)))
                }
            }
        }
        d
    }
    fn save(&mut self) {
        if !self.blocked && std::env::var_os("PAPER_TEST_SCREEN").is_none() {
            if let Err(e) = self.db.save() {
                self.notice = format!("保存失败 · {e}");
                return;
            }
        }
        self.dirty = None;
    }
    fn switch(&mut self, i: usize) {
        self.db.active = i;
        self.view = if self.db.projects[i].archived_run {
            5
        } else {
            0
        };
        self.sec = 0;
        self.reader = None;
        self.edit = None;
        self.filter.clear();
        self.needle.clear();
        self.tab = 0;
        self.focus_column = None;
        self.query.clear();
        self.preview = self.view == 5;
        self.notice.clear();
        self.dirty = Some(Instant::now())
    }
    fn work(
        &mut self,
        p: &Project,
        label: &str,
        job: impl FnOnce(&mut Project, Config, &Sender<Event>) -> Result<(usize, String), String>
            + Send
            + 'static,
    ) {
        if self.task.is_some() {
            return;
        }
        let (mut copy, cfg) = (p.clone(), self.db.cfg.clone());
        let (tx, rx) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let stop = cancel.clone();
        self.task = Some(Work {
            rx,
            cancel,
            label: label.into(),
        });
        self.notice.clear();
        std::thread::spawn(move || {
            let result =
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| job(&mut copy, cfg, &tx)))
                    .unwrap_or_else(|_| Err("任务出错，未替换原数据".into()));
            if !stop.load(Ordering::Relaxed) {
                let _ = tx.send(match result {
                    Ok((page, n)) => Event::Done(Box::new(copy), page, n),
                    Err(e) => Event::Failed(e),
                });
            }
        });
    }
    fn poll(&mut self, ctx: &Context) {
        let Some(work) = &mut self.task else { return };
        ctx.request_repaint_after(Duration::from_millis(100));
        while let Ok(event) = work.rx.try_recv() {
            match event {
                Event::Status(s) => work.label = s,
                Event::Done(p, page, n) => {
                    self.db.projects[self.db.active] = *p;
                    self.reader = None;
                    self.edit = None;
                    self.notice = n;
                    self.view = page;
                    self.task = None;
                    self.save();
                    return;
                }
                Event::Failed(e) => {
                    self.notice = format!("操作未完成 · {e}");
                    self.task = None;
                    return;
                }
            }
        }
    }
    fn import(&mut self, p: &Project, paths: Vec<PathBuf>) {
        if self.edit.is_some() {
            self.notice = "请先保存或取消正在编辑的文献".into();
            return;
        }
        if paths.is_empty() {
            return;
        }
        self.tab = 0;
        self.filter.clear();
        self.work(p, "导入文献", move |proj, _, tx| {
            let mut errors = vec![];
            let mut count = 0;
            for path in paths {
                tx.send(Event::Status(format!(
                    "正在读取 {}",
                    path.file_name().unwrap_or_default().to_string_lossy()
                )))
                .map_err(|_| "已停止")?;
                let res = if path
                    .extension()
                    .is_some_and(|s| s.eq_ignore_ascii_case("json"))
                {
                    files::legacy(&path)
                } else {
                    files::import(&path).map(|x| vec![x])
                };
                match res {
                    Ok(items) => {
                        for item in items {
                            proj.add(item);
                            count += 1
                        }
                    }
                    Err(e) => errors.push(format!(
                        "{} · {}",
                        path.file_name().unwrap_or_default().to_string_lossy(),
                        e
                    )),
                }
            }
            Ok((
                1,
                format!("已导入或合并 {count} 项  {}", errors.join(" / ")),
            ))
        })
    }
    fn picker(&mut self, p: &Project) {
        if let Some(paths) = rfd::FileDialog::new()
            .add_filter("文献或旧版记录", &["pdf", "txt", "md", "json"])
            .pick_files()
        {
            self.import(p, paths)
        }
    }
    fn search(&mut self, p: &mut Project) {
        let q = self.query.trim().to_owned();
        if q.is_empty() || !self.sources.contains(&true) {
            self.notice = "请输入关键词并选择至少一个来源".into();
            return;
        }
        let years = self.years.clone().map(|s| {
            if s.is_empty() {
                Some(0)
            } else {
                s.parse::<u32>().ok().filter(|x| (1000..=9999).contains(x))
            }
        });
        let [Some(min), Some(max)] = years else {
            self.notice = "请输入四位年份".into();
            return;
        };
        if max != 0 && min > max {
            self.notice = "开始年份不能晚于结束年份".into();
            return;
        }
        let exclude = self.exclude.to_lowercase();
        let sources = self.sources;
        if p.topic.is_empty() {
            p.topic = q.clone()
        }
        self.tab = 0;
        self.filter.clear();
        self.work(p, "正在并行检索", move |p, c, _| {
            let mut jobs = vec![];
            for (k, enabled) in sources.iter().enumerate() {
                if *enabled {
                    let c = c.clone();
                    let q = q.clone();
                    jobs.push((k, std::thread::spawn(move || net::search(k, &q, &c))))
                }
            }
            let mut errors = vec![];
            let mut lists = vec![];
            for (k, h) in jobs {
                match h.join().map_err(|_| "检索线程中断")? {
                    Ok(rows) => lists.push(rows),
                    Err(e) => errors.push(format!("{} · {e}", SOURCES[k])),
                }
            }
            let mut seen = std::collections::HashSet::new();
            for n in 0..c.cap {
                for list in &lists {
                    if let Some(item) = list.get(n) {
                        let y = item.year.parse::<u32>().unwrap_or(0);
                        if y < min || max != 0 && (y == 0 || y > max) {
                            continue;
                        }
                        let full = format!("{} {}", item.title, item.summary).to_lowercase();
                        if exclude
                            .split([',', '，'])
                            .map(str::trim)
                            .any(|s| !s.is_empty() && full.contains(s))
                        {
                            continue;
                        }
                        if seen.len() < c.cap
                            || seen.iter().any(|&i: &usize| p.papers[i].same(item))
                        {
                            seen.insert(p.add(item.clone()));
                        }
                    }
                }
            }
            let n = seen.len();
            Ok((
                if n > 0 { 1 } else { 0 },
                format!("匹配 {n} 篇文献   {}", errors.join(" / ")),
            ))
        })
    }
    fn analyze(&mut self, p: &Project, ai: bool, auto: bool) {
        let indices = p.selected();
        if indices.is_empty() {
            self.notice = "请在文献库勾选论文".into();
            return;
        }
        let make = auto && p.sections.is_empty();
        self.work(p, "正在整理证据", move |p, c, tx| {
            let mut warnings = vec![];
            let mut count = 0;
            for (pos, i) in indices.iter().copied().enumerate() {
                tx.send(Event::Status(format!(
                    "整理证据  {} / {}   {}",
                    pos + 1,
                    indices.len(),
                    short(&p.papers[i].title, 25)
                )))
                .map_err(|_| "已停止")?;
                let deep = pos < c.deep || p.papers[i].summary.is_empty();
                if deep && p.papers[i].pages.is_empty() && !p.papers[i].pdf_url.is_empty() {
                    match net::download(&p.papers[i]) {
                        Ok(local) => p.papers[i].merge(local),
                        Err(_) => warnings.push(format!("第 {} 篇无法下载，使用摘要", i + 1)),
                    }
                }
                if ai {
                    match net::matrix(&c, &p.papers[i], deep) {
                        Ok(items) => {
                            for (col, page, q, note) in items {
                                let empty = p.papers[i].notes[col].is_empty();
                                if p.pin(i, page, col, &q).is_ok() {
                                    if empty {
                                        p.papers[i].notes[col] = note
                                    }
                                    count += 1
                                }
                            }
                        }
                        Err(e) => warnings.push(format!("第 {} 篇 · {e}", i + 1)),
                    }
                } else {
                    count += p.extract(i, deep)
                }
            }
            if make && count > 0 {
                p.outline()
            }
            Ok((
                if make && count > 0 { 4 } else { 2 },
                format!(
                    "匹配 {count} 处原文 · 请核对分类和原文  {}",
                    warnings.join(" / ")
                ),
            ))
        })
    }
    fn export(&mut self, p: &Project, kind: &str) {
        let ext = if matches!(kind, "library" | "sources" | "matrix" | "outline") {
            "md"
        } else {
            kind
        };
        let name = match kind {
            "matrix" | "csv" => "文献对比矩阵",
            "library" => "文献库",
            "sources" => "引用溯源",
            "outline" => "研究大纲",
            "bib" | "ris" => "参考文献",
            _ => "研究综述",
        };
        let data = match files::export(p, kind) {
            Ok(bytes) => bytes,
            Err(message) => {
                self.notice = message;
                return;
            }
        };

        if let Some(path) = rfd::FileDialog::new()
            .set_file_name(format!("{name}.{ext}"))
            .add_filter(ext, &[ext])
            .save_file()
        {
            let path = if path.extension().is_none() {
                path.with_extension(ext)
            } else {
                path
            };
            self.notice = match atomic(&path, &data) {
                Ok(_) => format!("已保存到 {}", path.display()),
                Err(e) => format!("导出失败 · {e}"),
            }
        }
    }
}
fn demo() -> Project {
    let mut p = Project {
        name: "示例 · 阅读策略".into(),
        topic: "示例研究 · 不同阅读策略如何影响学习效果？".into(),
        demo: true,
        ..Default::default()
    };
    for (i, (title, method, data, res, lim)) in [
        (
            "间隔阅读与长期记忆",
            "分组对照",
            "两组各 30 人",
            "一周后间隔组保留了更多细节",
            "仅测试了一周",
        ),
        (
            "概念图辅助阅读",
            "交叉设计",
            "42 名学生",
            "概念图组对概念关系的描述更准确",
            "学习者来自同一学校",
        ),
        (
            "数字文档中的主动标注",
            "访谈与测验",
            "26 名志愿者",
            "主动标注有助于定位关键语句",
            "结果依赖自报数据",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let quotes = [
            format!("研究问题为{title}。"),
            format!("采用{method}。"),
            format!("研究样本为 {data}。"),
            format!("主要发现是{res}。"),
            format!("研究局限是{lim}。"),
        ];
        p.add(Paper {
            title: title.into(),
            year: (2022 + i).to_string(),
            authors: format!("示例作者 {}", i + 1),
            source: "虚构示例".into(),
            pages: vec![quotes.join("\n")],
            ..Default::default()
        });
        for (j, q) in quotes.iter().enumerate() {
            p.pin(i, 1, j, q).unwrap();
        }
    }
    p.outline();
    let paragraphs=[
 "三项示例研究分别关注间隔阅读与记忆 [E1]、概念图辅助阅读 [E6] 和数字文档标注 [E11]。比较时需要先区分阅读策略与评价指标。",
 "间隔阅读研究采用分组对照，两组各有 30 人 [E2][E3]。概念图研究让 42 名学生参与交叉设计 [E7][E8]。主动标注研究则结合访谈和测验，纳入 26 名志愿者 [E12][E13]。",
 "一周后的测试显示，间隔阅读组保留了更多细节 [E4]。概念图组能更准确地描述概念关系 [E9]，主动标注则有助于定位关键语句 [E14]。三项研究衡量的能力不同，无法据此给三种策略排出优劣。",
 "间隔阅读研究只追踪了一周 [E5]，概念图研究的参与者来自同一所学校 [E10]，主动标注研究依赖自报数据 [E15]。后续研究可延长随访时间，在多所学校使用统一测验。"
 ];
    for (s, t) in p.sections.iter_mut().zip(paragraphs) {
        s.text = t.into()
    }
    p
}

impl eframe::App for Desk {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.poll(ctx);
        if ctx.input(|i| {
            !i.events.is_empty()
                && i.events.iter().any(|e| {
                    matches!(
                        e,
                        EventUi::Text(_)
                            | EventUi::Paste(_)
                            | EventUi::Cut
                            | EventUi::Key { .. }
                            | EventUi::PointerButton { .. }
                            | EventUi::Ime(_)
                    )
                })
        }) {
            self.dirty = Some(Instant::now())
        }
        let busy = self.task.is_some();
        SidePanel::left("rail")
            .exact_width(213.)
            .resizable(false)
            .frame(
                Frame::new()
                    .fill(DARK)
                    .inner_margin(Margin::symmetric(16, 21)),
            )
            .show(ctx, |ui| {
                ui.add_enabled_ui(!busy, |ui| {
                    ui.set_width(181.);
                    ui.horizontal(|ui| {
                        ui.image((self.brand.id(), vec2(46., 46.)));
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 0.;
                            ui.label(RichText::new("研迹").font(bold(21.)).color(WHITE));
                            ui.label(
                                RichText::new("Research Desk")
                                    .font(bold(12.))
                                    .color(Color32::from_rgb(186, 191, 236)),
                            );
                        });
                    });
                    ui.add_space(14.);
                    if ui
                        .add_sized(
                            [181., 41.],
                            Button::new(
                                RichText::new("＋    新建研究").color(WHITE).font(bold(14.)),
                            )
                            .fill(ACC)
                            .corner_radius(9)
                            .stroke(Stroke::NONE),
                        )
                        .clicked()
                    {
                        let n = self.db.projects.len();
                        self.db.projects.push(Project::new(n + 1));
                        self.switch(n)
                    }
                    ui.add_space(14.);
                    ui.label(
                        RichText::new("   工作空间")
                            .size(12.)
                            .color(Color32::from_rgb(146, 155, 187)),
                    );
                    for (i, (ico, label)) in NAV.iter().enumerate().take(6) {
                        let active = self.view == i;
                        let (r, resp) = ui.allocate_exact_size(vec2(181., 40.), Sense::click());
                        let g = ui.painter();
                        let c = if active || resp.hovered() {
                            WHITE
                        } else {
                            Color32::from_rgb(197, 204, 223)
                        };
                        if active || resp.hovered() {
                            g.rect_filled(
                                r,
                                8,
                                if active {
                                    Color32::from_rgb(55, 57, 101)
                                } else {
                                    Color32::from_rgb(38, 46, 73)
                                },
                            );
                        }
                        if active {
                            g.rect_filled(
                                Rect::from_min_size(r.min + vec2(0., 10.), vec2(3., 20.)),
                                2,
                                Color32::from_rgb(164, 156, 255),
                            );
                        }
                        g.text(
                            r.left_center() + vec2(14., 0.),
                            Align2::LEFT_CENTER,
                            ico,
                            sym(17.),
                            c,
                        );
                        g.text(
                            r.left_center() + vec2(46., 0.),
                            Align2::LEFT_CENTER,
                            label,
                            FontId::proportional(15.),
                            c,
                        );
                        if i == 1 {
                            g.text(
                                r.right_center() - vec2(12., 0.),
                                Align2::RIGHT_CENTER,
                                self.db.projects[self.db.active]
                                    .papers
                                    .iter()
                                    .filter(|p| !p.archived)
                                    .count(),
                                FontId::proportional(13.),
                                c,
                            );
                        }
                        if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                            self.view = i;
                            self.reader = None;
                            self.edit = None;
                            self.notice.clear()
                        }
                    }
                    ui.add_space(10.);
                    ui.label(
                        RichText::new("   研究项目")
                            .size(12.)
                            .color(Color32::from_rgb(146, 155, 187)),
                    );
                    ScrollArea::vertical()
                        .id_salt("projects")
                        .max_height((ui.available_height() - 87.).max(44.))
                        .show(ui, |ui| {
                            for i in (0..self.db.projects.len()).rev() {
                                let t = self.db.projects[i].title().to_string();
                                let current = i == self.db.active;
                                let (r, resp) =
                                    ui.allocate_exact_size(vec2(176., 33.), Sense::click());
                                let c = if current {
                                    Color32::from_rgb(185, 181, 255)
                                } else {
                                    Color32::from_rgb(162, 173, 201)
                                };
                                ui.painter()
                                    .circle_filled(r.left_center() + vec2(17., 0.), 3., c);
                                ui.painter().text(
                                    r.left_center() + vec2(33., 0.),
                                    Align2::LEFT_CENTER,
                                    short(&t, 10),
                                    FontId::proportional(13.),
                                    c,
                                );
                                if resp
                                    .on_hover_cursor(CursorIcon::PointingHand)
                                    .on_hover_text(t)
                                    .clicked()
                                {
                                    self.switch(i)
                                }
                            }
                        });
                    ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                        ui.horizontal(|ui| {
                            ui.add_space(6.);
                            ui.hyperlink_to(
                                RichText::new("GitHub 反馈").size(13.).color(WHITE),
                                "https://github.com/jrz0213/Paper-Agent/issues/new",
                            )
                            .on_hover_text("在浏览器中提交问题或建议");
                            ui.label(RichText::new(" /  3.0").size(11.).color(Color32::from_rgb(148, 159, 191)));
                        });
                        if ui
                            .add_sized(
                                [181., 38.],
                                Button::new(RichText::new("模型与设置").color(WHITE))
                                    .fill(Color32::from_rgb(40, 48, 76))
                                    .stroke(Stroke::NONE)
                                    .corner_radius(8),
                            )
                            .clicked()
                        {
                            self.view = 6;
                            self.reader = None;
                            self.edit = None
                        }
                    });
                });
            });
        let current = self.db.active;
        let mut p = std::mem::take(&mut self.db.projects[current]);
        if !busy {
            let paths = ctx.input(|i| {
                i.raw
                    .dropped_files
                    .iter()
                    .filter_map(|f| f.path.clone())
                    .collect::<Vec<_>>()
            });
            if !paths.is_empty() {
                self.import(&p, paths)
            }
        }
        TopBottomPanel::top("header")
            .exact_height(68.)
            .frame(
                Frame::new()
                    .fill(WHITE)
                    .inner_margin(Margin::symmetric(27, 14))
                    .stroke(Stroke::new(1.0_f32, LINE)),
            )
            .show(ctx, |ui| {
                ui.add_enabled_ui(!busy, |ui| {
                    ui.horizontal_centered(|ui| {
                        ui.label(title(NAV[self.view].1, 19.));
                        ui.label(sub(" / "));
                        ui.label(sub(short(
                            &p.name,
                            if ui.available_width() < 650. { 8 } else { 18 },
                        )));
                        if p.demo {
                            tag(ui, "虚构演示数据", WARN)
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let (kind, label) = files::markdown_target(&p, self.view);
                            if btn(ui, label, true) {
                                self.export(&p, kind)
                            }
                            if btn(ui, "导入文献", false) {
                                self.picker(&p)
                            }
                            if ui.available_width() > 100. {
                                ui.label(sub(if self.blocked {
                                    "保存已暂停"
                                } else if self.dirty.is_some() {
                                    "正在保存"
                                } else {
                                    "本地工作区"
                                }));
                            }
                        });
                    });
                });
            });
        if busy || !self.notice.is_empty() {
            TopBottomPanel::bottom("status")
                .frame(Frame::new().fill(WHITE).inner_margin(12))
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        if let Some(task) = &self.task {
                            ui.spinner();
                            ui.label(&task.label);
                            if btn(ui, "停止任务", false) {
                                task.cancel.store(true, Ordering::Relaxed);
                                self.task = None;
                                self.notice = "已停止接收结果，已发出的网络请求可能仍在完成".into()
                            }
                        } else {
                            if ui.small_button("关闭").clicked() {
                                self.notice.clear()
                            }
                            ui.label(RichText::new(short(&self.notice, 90)).color(INK))
                                .on_hover_text(&self.notice);
                        }
                    });
                });
        }
        if self.view == 5 {
            SidePanel::right("stats")
                .exact_width(260.)
                .resizable(false)
                .frame(Frame::new().fill(WHITE).inner_margin(16))
                .show(ctx, |ui| {
                    ScrollArea::vertical().show(ui, |ui| {
                        crate::views::stats(ui, &p);
                    });
                });
        }
        CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(BG)
                    .inner_margin(Margin::symmetric(26, 21)),
            )
            .show(ctx, |ui| {
                ui.add_enabled_ui(!busy, |ui| {
                    let w = ui.available_width();
                    ScrollArea::vertical()
                        .id_salt(("screen", current, self.view, self.reader))
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.set_width(w - 9.);
                            ui.push_id((current, self.view, self.edit, self.sec), |ui| match self
                                .view
                            {
                                0 => self.home_view(ui, &mut p),
                                1 => self.library(ui, &mut p),
                                2 => self.matrix(ui, &mut p),
                                3 => self.sources_view(ui, &mut p),
                                4 => self.outline_view(ui, &mut p),
                                5 => self.writer(ui, &mut p),
                                _ => self.settings(ui, &mut p),
                            });
                            ui.add_space(26.);
                        });
                });
            });
        self.db.projects[current] = p;
        if let Some(t) = self.dirty {
            if t.elapsed() > Duration::from_millis(550)
                || ctx.input(|i| i.viewport().close_requested())
            {
                self.save()
            } else {
                ctx.request_repaint_after(Duration::from_millis(600))
            }
        }
        if let Ok(v) = std::env::var("PAPER_TEST_SCREEN") {
            let v = v.parse::<usize>().unwrap_or(0).min(6);
            ctx.request_repaint();
            if ctx.cumulative_pass_nr() >= 6 {
                ctx.send_viewport_cmd(ViewportCommand::Screenshot(Default::default()))
            }
            if let Some(image) = ctx.input(|i| {
                i.events.iter().find_map(|e| {
                    if let EventUi::Screenshot { image, .. } = e {
                        Some(image.clone())
                    } else {
                        None
                    }
                })
            }) {
                let data: Vec<u8> = image.pixels.iter().flat_map(|p| p.to_array()).collect();
                let _ = image::save_buffer(
                    format!("view-{v}.png"),
                    &data,
                    image.width() as u32,
                    image.height() as u32,
                    image::ColorType::Rgba8,
                );
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        }
    }
    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        if std::env::var("PAPER_TEST_SCREEN").is_err() {
            self.save()
        }
    }
}
use eframe::egui::Event as EventUi;
