# Paper Agent · 中文科研工作台

从研究问题出发，检索论文，筛选要读的文献，再生成带参考文献的综述。你也可以从自己的 PDF 开始，只让工作台阅读你选中的材料。

[本次更新](#本次更新) · [快速启动](#快速启动) · [如何调用新功能](#如何调用新功能) · [使用指南](使用说明.md) · [上游项目](https://github.com/Tswoen/Paper-Agent)

![新版研究首页，包含检索条件、导入 PDF、文献库和研究问题示例](assets/workspace-home.png)

## 本次更新

本仓库基于 [Tswoen/Paper-Agent 的 faddd5e](https://github.com/Tswoen/Paper-Agent/tree/faddd5e8d0904e52c590b71f59f77c96d380f1bd) 开发。V2.1 和 V2.2 是本分支的版本号。上游已有的多源检索、分阶段阅读、分析和写作流程继续保留。

### V2.2 · 可以先选文献，再写综述

| 更新 | 怎么用 |
| --- | --- |
| 工作台改版 | 首页集中放置检索条件、PDF 导入、文献库和研究问题示例。研究完成后默认收起执行流程，正文和 Word 导出按钮优先显示。 |
| 本地 PDF 导入 | 选择或拖入多份文字版 PDF，每份最多 32 MB。重复文件自动合并，扫描件请先做 OCR。 |
| 人工筛选 | 点击「先检索」查看候选，勾选需要的论文，再点「使用所选文献」。确认数量后启动研究，工作流会跳过新一轮网络检索。 |
| 会话文献库 | 按题名、作者、年份、DOI 或标签筛选。支持收藏、批量替换标签、移出和恢复。不同会话分别管理。 |
| 文献对比 | 从已有阅读笔记或全文抽取结果中并列展示研究方法、主要发现和局限。没有笔记时保留空缺。 |
| 文件导出 | 综述可下载为 Word，题录可导出为 BibTeX 或 RIS，对比表可导出为 CSV。勾选后仅导出所选条目。 |

![会话文献库示例，展示本地 PDF 与检索结果的混合选择和导出](assets/workspace-library.png)

*截图使用演示数据。文献库中的「移出」可撤销，原始 PDF 和历史综述仍保留。*

### V2.1 · 提高检索与引用的可靠性

- **检索条件**　可选 arXiv、OpenAlex 和 Semantic Scholar，设置年份范围、排除词、检索上限和精读上限。精读上限设为 0 时仅读摘要或 PDF 开头节选。
- **DOI 与重复记录**　修正 arXiv DOI 被截断的问题。多来源命中同一 DOI 时，合并已有摘要、作者、PDF 地址等字段，避免先返回的空摘要导致漏读。
- **引用核查**　保护 Markdown 链接和诸如 `[0,1]` 的数值区间。无法匹配文献记录的引用会标为「〔引用待核实〕」，便于回到原文复查。
- **任务恢复**　刷新或临时断线后，工作台会重新订阅仍在运行的任务。服务重启后的续跑依赖已保存的检查点。
- **筛选反馈**　语义筛选失败时保留候选并提示未完成筛选的篇数。后台限制已结束任务的内存回放记录数量。

## 快速启动

准备 Git、Node.js 22 或 24（含 npm）和 [uv](https://docs.astral.sh/uv/)。项目使用 Python 3.12。

```bash
git clone https://github.com/jrz0213/Paper-Agent.git
cd Paper-Agent
```

**Windows** 用户可以双击 [Start-Paper-Agent.cmd](Start-Paper-Agent.cmd)。脚本会同步 Python 依赖，首次启动时自动构建缺失的前端页面。如果没有 uv，脚本会尝试通过本机的 `py -3.12` 创建临时环境并安装 uv。

**手动启动** 适用于 Windows、macOS 和 Linux。在仓库根目录执行以下命令。

```bash
uv sync --frozen --python 3.12
npm --prefix front ci --replace-registry-host=always
npm run front:build
uv run --frozen python -m uvicorn main:app --host 127.0.0.1 --port 8000
```

打开 [本地工作台](http://127.0.0.1:8000)，进入「系统设置」配置模型、测试连接并保存。更新前端源码后请重新执行上面的两条 npm 命令。按 Ctrl+C 停止服务。

## 第一次使用

以「比较长文本摘要方法」为例，可以从以下两条路径中选择。

1. **自动研究**　填写「对比抽取式和生成式长文本摘要方法，重点讨论数据集、评价指标和局限」，设置年份和阅读数量，点击「开始研究」。模型会规划检索方向。
2. **自己选论文**　输入 `long document summarization`，点击「先检索」。这一步用原关键词查询数据库，不调用生成模型。导入自己的 PDF，勾选要纳入的论文，点击「使用所选文献」。将输入框改成完整的中文研究问题，再点击「开始研究」。

完成后，在文献库查看「对比」并导出表格。在最终综述旁点击「导出 Word」保存正文及参考文献。导出的引用编号是普通文本，复杂公式和图片可能需要另行排版。

## 如何调用新功能

在网页上可以通过下面的入口调用。运行前请先在「系统设置」中保存模型配置。

| 想完成的操作 | 页面入口 |
| --- | --- |
| 只看指定年份或来源 | 首页 → 检索条件 → 选择来源、起止年份、检索上限和排除词 |
| 只读摘要 | 检索条件 → 精读上限填 0 |
| 仅用自己的 PDF 写综述 | 导入 PDF → 勾选文件 → 使用所选文献 → 输入研究问题 → 开始研究 |
| 把网络论文和本地 PDF 一起分析 | 先检索 → 导入 PDF → 切到「全部」→ 一次勾选两类论文 → 使用所选文献 |
| 恢复自动检索 | 点击输入框下方「仅使用已选的…篇文献」旁的 × |
| 查看方法、发现和局限 | 阅读完成后打开文献库 → 勾选论文 → 对比 → CSV |
| 收藏或恢复论文 | 文献库中点击星标收藏。移出后可在「已移出」勾选并恢复 |
| 导出文献与正文 | 文献库 → 勾选 → BibTeX 或 RIS。最终综述 → 导出 Word |

### 通过 Python 调用本地 API

启动服务后，可以查看 [接口文档](http://127.0.0.1:8000/docs)。以下示例使用项目自带的 `httpx`，在同一个 Python 会话中依次执行。先创建会话并预检索，查看候选编号。这一步不调用生成模型。

```python
import httpx

client = httpx.Client(base_url="http://127.0.0.1:8000", timeout=120)
session = client.post("/api/sessions", json={"title": "摘要方法对比"}).raise_for_status().json()["session"]
base = "/api/sessions/" + session["key"]
options = {"year_from": 2020, "max_results": 10, "sources": ["arxiv", "openalex"]}
result = client.post(base + "/library/search", json={
    "topic": "long document summarization", "constraints": options
}).raise_for_status().json()
print("未成功的来源", result["failed"])
rows = client.get(base + "/library").raise_for_status().json()["rows"]
for i, row in enumerate(rows):
    print(i, row["paper"]["title"], row["key"])
```

接着输入要纳入的编号，例如 `0,2`。提交研究会调用配置的模型，可能产生费用。若想自动检索，请把 `constraints` 换成上面的 `options`，省略 `library_keys`。

```python
indexes = [int(s) for s in input("输入要纳入的编号，用英文逗号分隔：").split(",")]
keys = [rows[i]["key"] for i in indexes]
run = client.post(base + "/runs", json={
    "content": "比较长文本摘要方法、评价指标和局限",
    "constraints": {"library_keys": keys, "deep_read_limit": 3}
}).raise_for_status().json()
print("进度流", run["stream_url"])
print("当前状态", client.get(base + "/webui-thread").raise_for_status().json()["status"])
```

<details>
<summary>导入本地 PDF、设置标签和导出 Word 的 Python 示例</summary>

下方代码复用前面创建的 `client` 和 `base`。请准备 `paper.pdf` 和 `review.md`，也可以单独运行其中一段。

```python
from pathlib import Path

pdf = Path("paper.pdf")
item = client.post(base + "/library/pdf", params={"name": pdf.name},
                   headers={"Content-Type": "application/pdf"},
                   content=pdf.read_bytes()).raise_for_status().json()
client.post(base + "/library/flags", json={
    "keys": [item["key"]], "favorite": True, "tags": ["重点阅读"]
}).raise_for_status()

markdown = Path("review.md").read_text(encoding="utf-8")
doc = client.post(base + "/word", json={"markdown": markdown}).raise_for_status()
Path("review.docx").write_bytes(doc.content)
```

PDF 上传请求直接发送文件字节。要把上传的文件纳入研究，将返回的 `item["key"]` 加入新任务的 `library_keys`。Word 接口接收 Markdown 正文。BibTeX、RIS 和 CSV 由[前端导出模块](front/src/lib/library.ts)生成。

</details>


## 数据与模型

- 会话、文献和缓存保存在本地。启动研究后，论文内容可能发送到你配置的模型服务并产生费用。处理未发表材料前，请确认服务商的数据使用规则。
- PDF 导入会读取文档属性及开头节选。作者、年份等题录信息可能不完整。是否阅读全文取决于精读预算和解析结果，正式引用前请核对原文。
- 请勿提交或分享 `config/model.json`、`data/`、`logs/` 或未经检查的轨迹包。

## 开发与测试

前端使用 Vue 3、TypeScript 和 Vite，后端使用 FastAPI、LangGraph 与 SQLite。开发时先启动后端，再在另一终端运行 `npm run front:dev`。

```bash
uv run --frozen python -m unittest discover -s test
npm run front:build
```

[检索和引用回归测试](test/test_paper_agent_regressions.py) 覆盖 DOI、多源合并、链接与数值区间。[工作台测试](test/test_workspace.py) 覆盖 PDF 缓存复用、会话隔离、人工选文、Word 导出、引用标记和事件回放。真实模型测试需另行配置。

感谢 [Tswoen](https://github.com/Tswoen)、[GreatZack](https://github.com/GreatZack) 及上游贡献者。可查阅 [上游原版说明](README.upstream.md) 了解原有架构与工作流程。使用本分支时请以上方启动步骤为准。
