use super::*;
fn heading(ui: &mut Ui, t: &str, h: &str) {
    ui.label(title(t, 22.));
    ui.label(sub(h));
    ui.add_space(7.);
}
fn row(ui: &mut Ui, name: &str, text: &mut String, hint: &str) {
    ui.horizontal(|ui| {
        ui.add_sized([90., 32.], Label::new(sub(name)));
        field(ui, text, hint, ui.available_width() - 24.);
    });
}
fn block(ui: &mut Ui, f: impl FnOnce(&mut Ui)) {
    let w = ui.available_width();
    card().show(ui, |ui| {
        ui.set_width(w - 38.);
        f(ui)
    });
    ui.add_space(3.);
}
fn link_btn(ui: &mut Ui, t: &str) -> bool {
    ui.add(Button::new(RichText::new(t).color(ACC).size(13.)).frame(false))
        .clicked()
}
impl Desk {
    pub fn home_view(&mut self, ui: &mut Ui, p: &mut Project) {
        let width = ui.available_width();
        let hero = Frame::new()
            .fill(Color32::from_rgb(39, 43, 87))
            .corner_radius(17)
            .inner_margin(Margin::symmetric(26, 22));
        hero.show(ui, |ui| {
            ui.set_width(width - 52.);
            let right = ui.max_rect().right_top();
            let r = Rect::from_min_size(right - vec2(width * 0.41, -1.), vec2(width * 0.43, 100.));
            illustration(ui, r);
            ui.label(
                RichText::new("R E S E A R C H    D E S K     /     研迹")
                    .color(Color32::from_rgb(191, 190, 252))
                    .font(bold(12.)),
            );
            ui.add_space(2.);
            ui.label(
                RichText::new("今天想研究什么？")
                    .font(bold(29.))
                    .color(WHITE),
            );
            ui.label(
                RichText::new("从关键词开始检索，或拖入自己的 PDF。")
                    .color(Color32::from_rgb(219, 222, 248))
                    .size(14.),
            );
            ui.add_space(10.);
            let mut submit = false;
            Frame::new()
                .fill(WHITE)
                .inner_margin(7)
                .corner_radius(10)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.add_space(6.);
                        icon(ui, "\u{e721}", SUB, 18.);
                        let resp = ui.add(
                            TextEdit::singleline(&mut self.query)
                                .font(FontId::proportional(16.))
                                .frame(false)
                                .margin(Margin::symmetric(4, 9))
                                .desired_width(ui.available_width() - 154.)
                                .hint_text("输入论文关键词或英文检索式…"),
                        );
                        submit = btn(ui, "检索文献   →", true)
                            || resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))
                    });
                });
            ui.horizontal_wrapped(|ui| {
                for (i, label) in SOURCES.iter().enumerate() {
                    let color = if self.sources[i] {
                        WHITE
                    } else {
                        Color32::from_rgb(167, 172, 199)
                    };
                    if ui
                        .add(
                            Button::new(
                                RichText::new(format!(
                                    "{}  {label}",
                                    if self.sources[i] { "●" } else { "○" }
                                ))
                                .size(13.)
                                .color(color),
                            )
                            .frame(false),
                        )
                        .clicked()
                    {
                        self.sources[i] = !self.sources[i]
                    }
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add(
                            Button::new(
                                RichText::new(if self.advanced {
                                    "收起条件  −"
                                } else {
                                    "检索条件  ＋"
                                })
                                .color(WHITE),
                            )
                            .frame(false),
                        )
                        .clicked()
                    {
                        self.advanced = !self.advanced
                    }
                });
            });
            if submit {
                self.search(p)
            }
        });
        if self.advanced {
            block(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(sub("年份范围"));
                    field(ui, &mut self.years[0], "起始", 62.);
                    ui.label(sub("至"));
                    field(ui, &mut self.years[1], "结束", 62.);
                    ui.label(sub("结果上限"));
                    ui.add(DragValue::new(&mut self.db.cfg.cap).range(1..=100));
                    ui.label(sub("精读上限"));
                    ui.add(DragValue::new(&mut self.db.cfg.deep).range(0..=100));
                });
                row(ui, "排除关键词", &mut self.exclude, "多个词用逗号分开");
            })
        }
        ui.add_space(6.);
        let shortcuts = [
            ("\u{e8e5}", "导入本地资料", "PDF、文本或旧版记录", ACC, TINT),
            (
                "\u{e80a}",
                "整理对比矩阵",
                "从已选论文提取原文",
                MINT,
                Color32::from_rgb(221, 246, 240),
            ),
            (
                "\u{e8fd}",
                "构建研究大纲",
                "根据已有证据安排章节",
                Color32::from_rgb(176, 95, 24),
                Color32::from_rgb(255, 239, 217),
            ),
        ];
        ui.columns(3, |cols| {
            for (i, (ico, t, desc, c, fill)) in shortcuts.iter().enumerate() {
                let u = &mut cols[i];
                let w = u.available_width();
                let (r, res) = u.allocate_exact_size(vec2(w, 90.), Sense::click());
                let g = u.painter();
                g.rect(
                    r,
                    13,
                    WHITE,
                    Stroke::new(1.0_f32, if res.hovered() { *c } else { LINE }),
                    StrokeKind::Inside,
                );
                let center = r.left_center() + vec2(33., 0.);
                g.rect_filled(Rect::from_center_size(center, vec2(38., 38.)), 10, *fill);
                g.text(center, Align2::CENTER_CENTER, ico, sym(19.), *c);
                g.text(
                    r.left_center() + vec2(63., -12.),
                    Align2::LEFT_CENTER,
                    t,
                    bold(15.),
                    INK,
                );
                g.text(
                    r.left_center() + vec2(63., 13.),
                    Align2::LEFT_CENTER,
                    desc,
                    FontId::proportional(if w < 240. { 11.5 } else { 13. }),
                    SUB,
                );
                if w > 260. {
                    g.text(
                        r.right_center() - vec2(17., 0.),
                        Align2::RIGHT_CENTER,
                        "\u{e76c}",
                        sym(12.),
                        SUB,
                    );
                }
                if res.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                    match i {
                        0 => self.picker(p),
                        1 => self.analyze(p, false, false),
                        _ => {
                            if p.sections.is_empty() && !p.evidence.is_empty() {
                                p.outline()
                            }
                            self.view = 4
                        }
                    }
                }
            }
        });
        ui.add_space(8.);
        block(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(title("当前研究", 17.));
                tag(ui, &short(&p.name, 19), ACC);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if link_btn(ui, "项目设置 →") {
                        self.view = 6
                    }
                });
            });
            row(
                ui,
                "研究问题",
                &mut p.topic,
                "输入用于生成大纲和综述的研究问题",
            );
            ui.horizontal_wrapped(|ui| {
                ui.label(sub(format!(
                    "已选 {} 篇文献     /     {} 条原文证据     /     {} 个章节",
                    p.selected().len(),
                    p.evidence.len(),
                    p.sections.len()
                )));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if btn(ui, "整理证据与大纲", true) {
                        self.analyze(p, false, true)
                    }
                    if link_btn(ui, "选择文献") {
                        self.view = 1
                    }
                });
            });
        });
        block(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(title("最近文献", 17.));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if link_btn(ui, "查看全部 →") {
                        self.view = 1
                    }
                });
            });
            line(ui);
            if p.papers.is_empty() {
                ui.horizontal_wrapped(|ui| {
                    icon(ui, "\u{e8f1}", SUB, 21.);
                    ui.label(sub(
                        "这个项目还没有文献。可先体验包含 3 篇虚构文献的独立示例。",
                    ));
                    if btn(ui, "打开示例项目", false) {
                        let i = self
                            .db
                            .projects
                            .iter()
                            .position(|x| x.demo)
                            .unwrap_or_else(|| {
                                self.db.projects.push(demo());
                                self.db.projects.len() - 1
                            });
                        self.switch(i)
                    }
                });
            } else {
                for (i, a) in p
                    .papers
                    .iter()
                    .enumerate()
                    .rev()
                    .filter(|(_, a)| !a.archived)
                    .take(4)
                {
                    ui.horizontal(|ui| {
                        tag(
                            ui,
                            if a.pages.is_empty() {
                                "摘要"
                            } else {
                                "全文"
                            },
                            MINT,
                        );
                        if link_btn(ui, &short(&a.title, 55)) {
                            self.open(i, if a.pages.is_empty() { 0 } else { 1 }, None)
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(sub(&a.year));
                        });
                    });
                }
            }
        });
    }
    pub fn library(&mut self, ui: &mut Ui, p: &mut Project) {
        if let Some(i) = self.edit {
            block(ui, |ui| {
                ui.label(title("编辑文献信息", 20.));
                let d = &mut self.draft;
                row(ui, "题名", &mut d.title, "必填");
                row(ui, "作者", &mut d.authors, "用分号分隔");
                row(ui, "年份", &mut d.year, "出版年份");
                row(ui, "出版物", &mut d.venue, "期刊或会议");
                row(ui, "DOI", &mut d.doi, "10.…");
                row(ui, "网址", &mut d.url, "https://");
                row(ui, "标签", &mut d.tags, "多个标签用空格分隔");
                let locked = p.evidence.iter().any(|e| e.paper == i && e.page == 0);
                ui.label(sub(if locked {
                    "摘要已有引用，原文已锁定"
                } else {
                    "摘要 · 可粘贴原始文献内容"
                }));
                ui.add_enabled(
                    !locked,
                    TextEdit::multiline(&mut d.summary)
                        .desired_width(f32::INFINITY)
                        .desired_rows(7),
                );
                ui.horizontal(|ui| {
                    if btn(ui, "保存文献", true) {
                        if d.title.trim().is_empty() {
                            self.notice = "请填写题名".into()
                        } else {
                            d.doi = doi(&d.doi);
                            if i >= p.papers.len() {
                                p.add(d.clone());
                            } else {
                                p.papers[i] = d.clone()
                            }
                            self.edit = None;
                            self.tab = 0;
                        }
                    }
                    if btn(ui, "取消", false) {
                        self.edit = None
                    }
                });
            });
            return;
        }
        ui.horizontal_wrapped(|ui| {
            for (i, t) in ["全部", "已选择", "已收藏", "已移出"].iter().enumerate() {
                if chip(ui, *t, self.tab == i) {
                    self.tab = i
                }
            }
            field(ui, &mut self.filter, "题名、作者、年份、标签", 193.);
            if btn(ui, "手动录入", false) {
                self.edit = Some(p.papers.len());
                self.draft = Paper {
                    source: "手动录入".into(),
                    ..Default::default()
                }
            }
            if btn(ui, "导入 PDF", true) {
                self.picker(p)
            }
        });
        let q = self.filter.to_lowercase();
        let matches: Vec<_> = p
            .papers
            .iter()
            .enumerate()
            .filter(|(_, a)| {
                a.archived == (self.tab == 3)
                    && (self.tab != 1 || a.selected)
                    && (self.tab != 2 || a.star)
                    && format!("{} {} {} {} {}", a.title, a.authors, a.year, a.doi, a.tags)
                        .to_lowercase()
                        .contains(&q)
            })
            .map(|(i, _)| i)
            .collect();
        ui.horizontal_wrapped(|ui| {
            ui.label(sub(format!(
                "本页 {} 篇 · 已选 {} 篇",
                matches.len(),
                p.selected().len()
            )));
            if self.tab != 3 {
                if link_btn(ui, "全选结果") {
                    for &i in &matches {
                        p.papers[i].selected = true
                    }
                }
                if link_btn(ui, "取消全选") {
                    for a in &mut p.papers {
                        a.selected = false
                    }
                }
                if btn(ui, "提取证据", true) {
                    self.analyze(p, false, false)
                }
                if btn(ui, "对比所选", false) {
                    self.view = 2
                }
                if btn(ui, "BibTeX", false) {
                    self.export(p, "bib")
                }
                if btn(ui, "RIS", false) {
                    self.export(p, "ris")
                }
            }
        });
        if matches.is_empty() {
            block(ui, |ui| {
                ui.label(sub(
                    "没有匹配文献。拖入 PDF 或 TXT 文件，也可以从工作台检索。",
                ));
            });
        }
        for i in matches {
            let a = &mut p.papers[i];
            ui.push_id(i, |ui| {
                block(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        if !a.archived {
                            ui.checkbox(&mut a.selected, "");
                        }
                        ui.label(title(short(&a.title, 58), 16.))
                            .on_hover_text(&a.title);
                    });
                    ui.horizontal_wrapped(|ui| {
                        tag(ui, &a.source, ACC);
                        tag(
                            ui,
                            if a.pages.is_empty() {
                                "摘要记录".into()
                            } else {
                                format!("全文 · {} 页", a.pages.len())
                            },
                            MINT,
                        );
                        ui.label(sub(format!(
                            "{}   {}   {}",
                            a.year,
                            short(&a.authors, 35),
                            a.tags
                        )));
                    });
                    let desc = if a.summary.is_empty() {
                        a.page(1)
                    } else {
                        &a.summary
                    };
                    ui.label(sub(short(desc, 170)));
                    ui.horizontal_wrapped(|ui| {
                        if a.archived {
                            if btn(ui, "恢复", false) {
                                a.archived = false
                            }
                        } else {
                            if link_btn(ui, "查看原文") {
                                self.open(i, if a.pages.is_empty() { 0 } else { 1 }, None)
                            }
                            if link_btn(ui, if a.star { "取消收藏" } else { "收藏" }) {
                                a.star = !a.star
                            }
                            if link_btn(ui, "编辑") {
                                self.draft = a.clone();
                                self.edit = Some(i)
                            }
                            if !a.url.is_empty() && a.url.starts_with("https://") {
                                ui.hyperlink_to("来源链接", &a.url);
                            }
                            if link_btn(ui, "移出") {
                                a.selected = false;
                                a.archived = true
                            }
                        }
                    });
                });
            });
        }
    }
    fn open(&mut self, i: usize, page: usize, ev: Option<usize>) {
        self.reader = Some((i, page, ev));
        self.view = 3;
        self.needle.clear();
    }
    fn trace(&mut self, p: &Project, id: usize) {
        if let Some(e) = p.evidence(id) {
            self.col = e.col;
            self.open(e.paper, e.page, Some(id))
        } else {
            self.notice = format!("未找到 E{id} 的原始依据")
        }
    }
    pub fn matrix(&mut self, ui: &mut Ui, p: &mut Project) {
        heading(ui,"文献对比矩阵","每列可以直接编辑。点击 E 编号查看对应页原文。模型提取只填空白单元格，手动修改的内容需要自行核对。");
        ui.horizontal_wrapped(|ui| {
            if btn(ui, "选择文献", false) {
                self.view = 1
            }
            if btn(ui, "本地提取", false) {
                self.analyze(p, false, false)
            }
            if btn(ui, "模型提取", true) {
                self.analyze(p, true, false)
            }

            if btn(ui, "CSV", false) {
                self.export(p, "csv")
            }
            if btn(ui, "编辑大纲 →", false) {
                self.view = 4
            }
        });
        let selected = p.selected();
        ui.label(sub(format!(
            "当前对比 {} 篇 · 本地提取通过关键词定位候选原句，缺少证据的内容不会补写。",
            selected.len()
        )));
        ui.horizontal_wrapped(|ui| {
            if chip(ui, "全部维度", self.focus_column.is_none()) {
                self.focus_column = None;
            }
            for (i, c) in COLS.iter().enumerate() {
                if chip(ui, *c, self.focus_column == Some(i)) {
                    self.focus_column = Some(i)
                }
            }
        });
        let columns: Vec<_> = (0..COLS.len())
            .filter(|&j| self.focus_column.is_none_or(|k| j == k))
            .collect();
        let width = ((ui.available_width() - 186.) / columns.len() as f32 - 10.).max(154.);
        ScrollArea::horizontal()
            .id_salt(("matrix", self.focus_column))
            .show(ui, |ui| {
                Grid::new(("grid", self.focus_column))
                    .num_columns(columns.len() + 1)
                    .striped(true)
                    .spacing([10., 14.])
                    .show(ui, |ui| {
                        for (i, t) in std::iter::once("文献")
                            .chain(columns.iter().map(|&j| COLS[j]))
                            .enumerate()
                        {
                            ui.add_sized(
                                [if i == 0 { 175. } else { width }, 38.],
                                Label::new(title(t, 14.)),
                            );
                        }
                        ui.end_row();
                        for i in selected {
                            let a = &mut p.papers[i];
                            ui.vertical(|ui| {
                                ui.set_width(175.);
                                ui.label(title(short(&a.title, 48), 14.));
                                ui.label(sub(format!("{}  {}", a.year, short(&a.authors, 22))));
                                if link_btn(ui, "定位原文") {
                                    self.open(i, if a.pages.is_empty() { 0 } else { 1 }, None)
                                }
                            });
                            for &c in &columns {
                                ui.vertical(|ui| {
                                    ui.set_width(width);
                                    ui.add(
                                        TextEdit::multiline(&mut a.notes[c])
                                            .id_salt(("cell", i, c))
                                            .desired_width(width - 12.)
                                            .desired_rows(4)
                                            .hint_text("待补充"),
                                    );
                                    ui.horizontal_wrapped(|ui| {
                                        for &id in &a.links[c] {
                                            if chip(ui, format!("E{id}"), true) {
                                                self.reader = Some((i, 0, Some(id)));
                                                self.view = 3;
                                                self.needle.clear();
                                                self.col = c
                                            }
                                        }
                                        if link_btn(ui, "＋ 原句") {
                                            self.col = c;
                                            self.open(
                                                i,
                                                if a.pages.is_empty() { 0 } else { 1 },
                                                None,
                                            )
                                        }
                                    });
                                });
                            }
                            ui.end_row();
                        }
                    });
            });
        if let Some((i, _, Some(id))) = self.reader {
            if let Some(e) = p.evidence(id) {
                self.reader = Some((i, e.page, Some(id)))
            }
        }
    }

    pub fn sources_view(&mut self, ui: &mut Ui, p: &mut Project) {
        if let Some((i, page, highlight)) = self.reader {
            let a = &p.papers[i];
            let last = a.pages.len();
            let lo = usize::from(a.summary.is_empty() && last > 0);
            ui.horizontal_wrapped(|ui| {
                if btn(ui, "← 证据目录", false) {
                    self.reader = None;
                    self.needle.clear()
                }
                if link_btn(ui, "对比矩阵") {
                    self.view = 2;
                    self.reader = None
                }
                if link_btn(ui, "回到写作") {
                    self.view = 5;
                    self.reader = None
                }
                if !a.digest.is_empty()
                    && a.digest.chars().all(|ch| ch.is_ascii_hexdigit())
                    && btn(ui, "打开原 PDF", false)
                {
                    if std::process::Command::new("explorer.exe")
                        .arg(pdf_path(&a.digest))
                        .spawn()
                        .is_err()
                    {
                        self.notice = "请在数据目录检查文件".into()
                    }
                }
            });
            ui.label(title(&a.title, 20.));
            ui.label(sub(a.reference()));
            if let Some(n) = highlight {
                if let Some(e) = p.evidence(n) {
                    Frame::new()
                        .fill(TINT)
                        .inner_margin(15)
                        .corner_radius(10)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(title(
                                format!("E{n}  ·  {}  ·  {}", location(page), COLS[e.col]),
                                15.,
                            ));
                            ui.label(RichText::new(&e.quote).size(16.).color(ACC));
                            if link_btn(ui, "复制原文") {
                                ui.ctx().copy_text(e.quote.clone())
                            }
                        });
                }
            }
            let mut jump = page;
            ui.horizontal_wrapped(|ui| {
                if page > lo && btn(ui, "上一页", false) {
                    jump = page - 1
                }
                if last > 0 {
                    ui.add(DragValue::new(&mut jump).range(lo..=last));
                    ui.label(sub(format!("共 {last} 页")));
                }
                if page < last && btn(ui, "下一页", false) {
                    jump = page + 1
                }
                if lo == 0 && link_btn(ui, "摘要") {
                    jump = 0
                }
                field(ui, &mut self.needle, "搜索这份文献", 155.);
                if btn(ui, "下一处", false) {
                    let needle = self.needle.to_lowercase();
                    if let Some(n) = (page + 1..=last)
                        .chain(lo..=page)
                        .find(|&n| a.page(n).to_lowercase().contains(&needle))
                    {
                        self.reader = Some((i, n, None));
                        jump = n
                    } else {
                        self.notice = "整篇未匹配到关键词".into()
                    }
                }
            });
            if jump != page {
                self.reader = Some((i, jump, None))
            }
            ui.horizontal_wrapped(|ui| {
                ui.label(sub("摘录至"));
                for (j, name) in COLS.iter().enumerate() {
                    if chip(ui, *name, self.col == j) {
                        self.col = j
                    }
                }
            });
            let s = a.page(page);
            let entries = snippets(s);
            if entries.is_empty() {
                ui.label(sub("该页无文字层。扫描件请先处理为可复制文字的 PDF。"));
            }
            let mut selected = None;
            for (j, t) in entries.iter().enumerate() {
                if !self.needle.is_empty()
                    && !t.to_lowercase().contains(&self.needle.to_lowercase())
                {
                    continue;
                }
                ui.push_id(j, |ui| {
                    let marked = highlight
                        .and_then(|n| p.evidence(n))
                        .is_some_and(|e| t.contains(&e.quote) || e.quote.contains(t));
                    card()
                        .fill(if marked {
                            Color32::from_rgb(255, 249, 224)
                        } else {
                            WHITE
                        })
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                tag(ui, format!("{} · {:02}", location(page), j + 1), MINT);
                                if link_btn(ui, "＋ 摘为证据") {
                                    selected = Some(t.clone())
                                }
                                if link_btn(ui, "复制") {
                                    ui.ctx().copy_text(t.clone())
                                }
                            });
                            ui.label(t);
                        });
                });
            }
            if let Some(q) = selected {
                if let Ok(id) = p.pin(i, page, self.col, &q) {
                    self.reader = Some((i, page, Some(id)));
                    self.notice = format!("已添加 E{id} 到{}", COLS[self.col]);
                }
            }
            return;
        }
        heading(
            ui,
            "引用溯源",
            "每条证据保留原文和页码。点击原文卡片中的定位按钮，可以在同一篇文献中翻页和补充证据。",
        );
        ui.horizontal_wrapped(|ui| {
            field(ui, &mut self.needle, "查找证据编号、题名或原文", 235.);
            if btn(ui, "选择文献", false) {
                self.view = 1
            }
            if btn(ui, "从所选提取", true) {
                self.analyze(p, false, false)
            }
            ui.label(sub(format!("共 {} 条证据", p.evidence.len())));
        });
        if p.evidence.is_empty() {
            ui.label(sub("还没有证据。也可在文献库点击「查看原文」，手动摘录。"));
        }
        for (j, e) in p.evidence.iter().enumerate() {
            let n = j + 1;
            let a = &p.papers[e.paper];
            if !format!("E{n} {} {}", a.title, e.quote)
                .to_lowercase()
                .contains(&self.needle.to_lowercase())
            {
                continue;
            }
            ui.push_id(n, |ui| {
                block(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        tag(ui, format!("E{n}"), ACC);
                        tag(ui, COLS[e.col], MINT);
                        ui.label(title(short(&a.title, 43), 15.));
                        ui.label(sub(location(e.page)));
                    });
                    ui.label(RichText::new(&e.quote).size(15.));
                    ui.horizontal_wrapped(|ui| {
                        if link_btn(ui, "定位原文 →") {
                            self.trace(p, n)
                        }
                        if link_btn(ui, "复制引用标记") {
                            ui.ctx().copy_text(format!("[E{n}]"))
                        }
                        for (s, section) in p.sections.iter().enumerate() {
                            if ids(&section.text).contains(&n)
                                && chip(ui, format!("第 {} 节", s + 1), true)
                            {
                                self.sec = s;
                                self.view = 5;
                                self.preview = false;
                            }
                        }
                    });
                });
            });
        }
    }
    pub fn outline_view(&mut self, ui: &mut Ui, p: &mut Project) {
        heading(ui,"编辑研究大纲","选择章节后可修改标题、写作要求和关联证据。重建大纲会暂存当前版本，最多保留 12 个版本。");
        ui.horizontal_wrapped(|ui| {
            if btn(ui, "＋ 新增章节", true) {
                p.snapshot();
                p.sections.push(Section {
                    name: "新章节".into(),
                    ..Default::default()
                });
                self.sec = p.sections.len() - 1;
            }
            if btn(ui, "按证据重建", false) {
                p.outline();
                self.sec = 0
            }
            if btn(ui, "模型规划", false) {
                self.sec = 0;
                self.work(p, "正在生成大纲", |p, c, _| {
                    let secs = net::outline(&c, p)?;
                    p.snapshot();
                    p.sections = secs;
                    Ok((4, "已生成大纲，请确认章节与证据".into()))
                })
            }
            if !p.history.is_empty() && btn(ui, "还原上一版", false) {
                p.sections = p.history.pop().unwrap();
                self.sec = 0
            }
            if btn(ui, "进入写作 →", true) {
                self.view = 5;
                self.preview = false
            }
        });
        if p.sections.is_empty() {
            block(ui, |ui| {
                ui.label(sub(
                    "可以直接添加章节，或在文献对比矩阵提取证据后重建大纲。",
                ));
            });
            return;
        }
        self.sec = self.sec.min(p.sections.len() - 1);
        for i in 0..p.sections.len() {
            ui.push_id(("sec", i), |ui| {
                let selected = self.sec == i;
                Frame::new()
                    .fill(if selected { TINT } else { WHITE })
                    .inner_margin(12)
                    .corner_radius(10)
                    .stroke(Stroke::new(1.0_f32, if selected { ACC } else { LINE }))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(title(format!("{:02}", i + 1), 15.));
                            let s = &p.sections[i];
                            if link_btn(
                                ui,
                                &short(&s.name, if ui.available_width() < 700. { 15 } else { 34 }),
                            ) {
                                self.sec = i
                            }
                            ui.label(sub(format!("{} 条证据", s.links.len())));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if btn(ui, "编辑", false) {
                                    self.sec = i
                                }
                                if i > 0 && btn(ui, "上移", false) {
                                    p.snapshot();
                                    p.sections.swap(i, i - 1);
                                    self.sec = i - 1
                                }
                                if i + 1 < p.sections.len() && btn(ui, "下移", false) {
                                    p.snapshot();
                                    p.sections.swap(i, i + 1);
                                    self.sec = i + 1
                                }
                            });
                        });
                    });
            });
        }
        let i = self.sec;
        let mut remove = false;
        let mut trace = None;
        block(ui, |ui| {
            let s = &mut p.sections[i];
            row(ui, "章节标题", &mut s.name, "输入章节标题");
            row(
                ui,
                "写作要求",
                &mut s.instruction,
                "范围、论证角度和关键问题",
            );
            ui.horizontal_wrapped(|ui| {
                ui.label(title("关联原文", 16.));
                if link_btn(ui, "全选已勾选文献的证据") {
                    s.links = p
                        .evidence
                        .iter()
                        .enumerate()
                        .filter_map(|(n, e)| {
                            (p.papers[e.paper].selected && !p.papers[e.paper].archived)
                                .then_some(n + 1)
                        })
                        .collect()
                }
                if link_btn(ui, "清空") {
                    s.links.clear()
                }
                if link_btn(ui, "删除此节") {
                    remove = true
                }
            });
            if p.evidence.is_empty() {
                ui.label(sub("可从文献库摘录，也可在对比矩阵中提取。"));
            }
            for (j, e) in p.evidence.iter().enumerate() {
                let id = j + 1;
                let mut linked = s.links.contains(&id);
                if !linked && (!p.papers[e.paper].selected || p.papers[e.paper].archived) {
                    continue;
                }
                ui.horizontal(|ui| {
                    if ui.checkbox(&mut linked, format!("E{id}")).changed() {
                        if linked {
                            s.links.push(id)
                        } else {
                            s.links.retain(|&k| k != id)
                        }
                    }
                    if chip(ui, location(e.page), true) {
                        trace = Some(id)
                    }
                    ui.label(sub(format!(
                        "{} · {}",
                        short(&p.papers[e.paper].title, 14),
                        short(&e.quote, 48)
                    )))
                    .on_hover_text(&e.quote);
                });
            }
        });
        if let Some(id) = trace {
            self.trace(p, id)
        }
        if remove {
            p.snapshot();
            p.sections.remove(i);
            self.sec = 0;
        }
    }
    pub fn writer(&mut self, ui: &mut Ui, p: &mut Project) {
        ui.horizontal_wrapped(|ui| {
            for (i, t) in ["分节写作", "全文预览"].iter().enumerate() {
                if chip(ui, *t, self.preview == (i == 1)) {
                    self.preview = i == 1
                }
            }
            if btn(ui, "编辑大纲", false) {
                self.view = 4
            }
            if btn(ui, "导出 Word", false) {
                self.export(p, "docx")
            }
            if btn(ui, "模型撰写空白章节", true) {
                self.work(p, "撰写综述", |p, c, tx| {
                    let mut total = 0;
                    let mut err = String::new();
                    p.snapshot();
                    for i in 0..p.sections.len() {
                        if !p.sections[i].text.trim().is_empty() || p.sections[i].links.is_empty() {
                            continue;
                        }
                        tx.send(Event::Status(format!(
                            "撰写第 {} 节 · {}",
                            i + 1,
                            p.sections[i].name
                        )))
                        .map_err(|_| "已停止")?;
                        match net::write(&c, p, i) {
                            Ok(t) => {
                                p.sections[i].text = t;
                                total += 1
                            }
                            Err(e) => {
                                err = e;
                                break;
                            }
                        }
                    }
                    Ok((
                        5,
                        format!("新增 {total} 节，已跳过非空或没有证据的章节。{err}"),
                    ))
                });
            }
        });
        if p.sections.is_empty() {
            ui.label(sub("请先在大纲编辑中添加章节。"));
            return;
        }
        self.sec = self.sec.min(p.sections.len() - 1);
        if self.preview {
            block(ui, |ui| {
                ui.label(title(p.title(), 24.));
                for (i, s) in p.sections.iter().enumerate() {
                    line(ui);
                    ui.label(title(
                        if p.archived_run {
                            s.name.clone()
                        } else {
                            format!("{}. {}", i + 1, s.name)
                        },
                        18.,
                    ));
                    if s.text.is_empty() {
                        ui.label(sub("尚未撰写"));
                        continue;
                    }
                    for para in s.text.lines() {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing.x = 2.;
                            for (text, id) in tokens(para) {
                                if let Some(id) = id {
                                    if p.evidence(id).is_some() {
                                        if chip(ui, text, true) {
                                            self.trace(p, id)
                                        }
                                    } else {
                                        tag(ui, format!("E{id} 待核实"), WARN)
                                    }
                                } else if !text.is_empty() {
                                    ui.label(RichText::new(text).size(16.));
                                }
                            }
                        });
                    }
                }
                let report = p.report();
                if let Some((_, refs)) = report.split_once("## 参考文献\n\n") {
                    line(ui);
                    ui.label(title("参考文献与原文索引", 17.));
                    ui.label(refs.replace("## 引用原文索引", "引用原文索引"));
                }
            });
            return;
        }
        ui.horizontal_wrapped(|ui| {
            for (i, s) in p.sections.iter().enumerate() {
                if chip(
                    ui,
                    format!("{}  {}", i + 1, short(&s.name, 14)),
                    self.sec == i,
                ) {
                    self.sec = i
                }
            }
        });
        let i = self.sec;
        block(ui, |ui| {
            ui.label(title(&p.sections[i].name, 21.));
            ui.label(sub(&p.sections[i].instruction));
            ui.horizontal_wrapped(|ui| {
                if btn(ui, "追加原文摘录", false) {
                    let t = p.excerpts(i);
                    if !t.is_empty() {
                        if !p.sections[i].text.is_empty() {
                            p.sections[i].text += "\n\n"
                        }
                        p.sections[i].text += &t
                    } else {
                        self.notice = "请先在大纲中关联原文".into()
                    }
                }
                if btn(ui, "模型撰写本节", true) {
                    self.work(p, "撰写当前章节", move |p, c, _| {
                        let t = net::write(&c, p, i)?;
                        p.snapshot();
                        p.sections[i].text = t;
                        Ok((5, "已更新当前节。原有版本可在大纲页还原。".into()))
                    })
                }
                ui.label(sub(format!("{} 字", p.sections[i].text.chars().count())));
            });
            ui.add(
                TextEdit::multiline(&mut p.sections[i].text)
                    .id_salt(("body", i))
                    .desired_width(f32::INFINITY)
                    .desired_rows(10)
                    .margin(12)
                    .font(FontId::proportional(16.))
                    .hint_text(
                        "在这里撰写 Markdown 正文。引用标记格式为 [E1]，可从下方证据中插入。",
                    ),
            );
            ui.horizontal_wrapped(|ui| {
                ui.label(sub("正文引用"));
                for n in ids(&p.sections[i].text) {
                    if p.evidence(n).is_none() {
                        tag(ui, format!("E{n} 待核实"), WARN)
                    } else if chip(ui, format!("E{n}  →"), true) {
                        self.trace(p, n)
                    }
                }
            });
        });
        ui.label(title("本节可用证据", 17.));
        for n in p.sections[i].links.clone() {
            if let Some(e) = p.evidence(n) {
                let label = format!(
                    "E{n} · {} · {}",
                    location(e.page),
                    short(&p.papers[e.paper].title, 25)
                );
                let q = e.quote.clone();
                block(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        if link_btn(ui, &label) {
                            self.trace(p, n)
                        }
                        if btn(ui, "追加引用", false) {
                            p.sections[i].text += &format!(" [E{n}]")
                        }
                        if link_btn(ui, "复制编号") {
                            ui.ctx().copy_text(format!("[E{n}]"))
                        }
                    });
                    ui.label(q);
                });
            }
        }
    }
    pub fn settings(&mut self, ui: &mut Ui, p: &mut Project) {
        heading(
            ui,
            "模型与设置",
            "文献管理、原文摘录、大纲编辑和导出均可离线使用。模型功能会将相关内容发往下方服务。",
        );
        block(ui, |ui| {
            row(ui, "项目名称", &mut p.name, "用于切换项目");
            row(ui, "研究主题", &mut p.topic, "报告标题和模型写作主题");
            ui.horizontal_wrapped(|ui| {
                ui.label(sub("检索上限"));
                ui.add(DragValue::new(&mut self.db.cfg.cap).range(1..=100));
                ui.label(sub("全文精读上限"));
                ui.add(DragValue::new(&mut self.db.cfg.deep).range(0..=100));
            });
            ui.label(sub("按选择列表顺序使用全文预算，超出的论文使用摘要。仅有全文的本地材料始终从正文提取。"));
        });
        let mut test = false;
        block(ui, |ui| {
            let c = &mut self.db.cfg;
            ui.horizontal(|ui| {
                ui.label(title("生成模型", 16.));
                if chip(ui, "OpenAI 兼容", !c.anthropic) && c.anthropic {
                    c.anthropic = false;
                    c.key.clear();
                    c.model.clear();
                    c.url = "https://api.openai.com/v1".into()
                }
                if chip(ui, "Anthropic", c.anthropic) && !c.anthropic {
                    c.anthropic = true;
                    c.key.clear();
                    c.model.clear();
                    c.url = "https://api.anthropic.com/v1".into()
                }
            });
            row(ui, "接口地址", &mut c.url, "https://…/v1");
            row(ui, "模型名称", &mut c.model, "输入服务商提供的模型 ID");
            for (name, key) in [
                ("模型密钥", &mut c.key),
                ("OpenAlex", &mut c.oa),
                ("S2 密钥", &mut c.ss),
            ] {
                ui.horizontal(|ui| {
                    ui.add_sized([90., 30.], Label::new(sub(name)));
                    ui.add(
                        TextEdit::singleline(key)
                            .password(true)
                            .margin(8)
                            .desired_width(f32::INFINITY)
                            .hint_text("可选 · 仅在本次运行期间使用"),
                    );
                });
            }
            ui.horizontal_wrapped(|ui| {
                test = btn(ui, "测试连接", true);
                ui.label(sub(
                    "发送一次简短测试请求，可能产生费用。密钥不会写入项目文件。",
                ));
            });
        });
        if test {
            self.work(p, "连接模型服务", |_, c, _| {
                net::chat(&c, "只回答 OK".into())?;
                Ok((6, "模型连接正常".into()))
            })
        }
        block(ui, |ui| {
            ui.label(title("本地数据", 16.));
            ui.label(sub(home().display().to_string()));
            ui.label(sub(
                "复制整个目录可备份项目与 PDF。数据未加密，请保存在自己的设备上。",
            ));
            if btn(ui, "打开数据目录", false) {
                let _ = std::process::Command::new("explorer.exe")
                    .arg(home())
                    .spawn();
            }
        });
    }
}
pub fn stats(ui: &mut Ui, p: &Project) {
    ui.set_width(228.);
    ui.spacing_mut().item_spacing.y = 5.;
    ui.spacing_mut().interact_size.y = 28.;
    ui.horizontal(|ui| {
        ui.label(title("运行统计", 19.));
        if p.archived_run {
            tag(ui, "2.2 版历史实测", MINT)
        }
    });
    let row = |ui: &mut Ui, label: &str, value: String| {
        ui.horizontal(|ui| {
            ui.label(sub(label));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(title(value, 14.));
            });
        });
    };
    if p.archived_run {
        ui.label(sub("2026 年 12 月 22 日"));
        Frame::new()
            .fill(TINT)
            .corner_radius(10)
            .inner_margin(12)
            .show(ui, |ui| {
                ui.set_width(204.);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("34 分 48 秒").font(bold(21.)).color(ACC));
                    ui.label(sub("总耗时"));
                });
                ui.label(RichText::new("6 / 6 个节点已完成").color(MINT));
            });
        for (k, v) in [
            ("入选论文", "45 篇"),
            ("研究方向", "4 个"),
            ("精读论文", "10 篇"),
            ("全文分块成功", "5 篇"),
        ] {
            row(ui, k, v.into())
        }
        line(ui);
        ui.label(title("模型用量", 16.));
        for (k, v) in [
            ("总 Token", "1,215,657"),
            ("输入", "904,438"),
            ("输出", "311,219"),
        ] {
            row(ui, k, v.into())
        }
        line(ui);
        ui.label(title("原始综述", 16.));
        row(ui, "章节", "6 章 17 节".into());
        row(ui, "参考文献", "39 条".into());
        row(ui, "自动审查通过", "14 / 17 节".into());
        ui.label(sub("以上为历史记录，编辑正文不会改变原始统计。"));
    } else {
        line(ui);
        row(ui, "已选文献", p.selected().len().to_string());
        row(ui, "原文证据", p.evidence.len().to_string());
        row(
            ui,
            "已写章节",
            format!(
                "{} / {}",
                p.sections
                    .iter()
                    .filter(|s| !s.text.trim().is_empty())
                    .count(),
                p.sections.len()
            ),
        );
        row(
            ui,
            "正文字符",
            p.sections
                .iter()
                .map(|s| s.text.chars().count())
                .sum::<usize>()
                .to_string(),
        );
        row(
            ui,
            "引用证据",
            p.sections
                .iter()
                .flat_map(|s| ids(&s.text))
                .filter(|i| p.evidence(*i).is_some())
                .collect::<std::collections::BTreeSet<_>>()
                .len()
                .to_string(),
        );
    }
}
