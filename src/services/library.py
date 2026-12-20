"""Session library backed by existing artifacts. Only server-issued keys enter a run."""
from __future__ import annotations

import hashlib
import io
import json
import re
import uuid
from pathlib import Path

from pypdf import PdfReader

from src.llm import SystemConfig
from src.paper_retrieval.models import PaperDocument, normalize_doi
from src.repositories.sessions.base import SessionError, SessionRepository
from src.utils.read_utils.cache import paper_cache_dir, write_metadata


def _load(path):
    if path is None:
        return {}
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return {}


def paper_key(paper):
    doi = normalize_doi(paper.get("doi"))
    return (doi or paper.get("paperId") or paper["id"]).strip().lower()


def catalog(repo: SessionRepository, session: str, *, notes=True):
    records = repo.get(session).artifacts
    sources = [r for r in records if r["artifact_type"] in {
        "library_flags", "paper_search_ranked_results", "library_search", "paper_read_note"
    }]
    if hasattr(repo, "read_artifact_paths"):
        paths = repo.read_artifact_paths(session, sources)
    else:
        paths = {r["id"]: repo.read_artifact_path(session, r["id"]) for r in sources}
    papers, readings, flags = {}, {}, {}
    for record in records:
        kind = record["artifact_type"]
        if kind == "paper_read_note" and notes:
            readings[record["metadata"].get("paper_id")] = record
        elif kind == "library_flags":
            flags.update(_load(paths.get(record["id"])))
        elif kind in ("paper_search_ranked_results", "library_search", "library_pdf"):
            if kind == "library_pdf":
                items = [record["metadata"]["paper"]]
            else:
                items = _load(paths.get(record["id"])).get("selected_papers", [])
            for paper in items:
                key = paper_key(paper)
                row = papers.setdefault(key, {"key": key})
                row["paper"] = paper
                if kind == "library_pdf":
                    row["pdf"] = record["id"]
    for key, row in papers.items():
        row.update(flags.get(key, {}))
        record = readings.get(row["paper"]["id"])
        if record:
            result = _load(paths.get(record["id"])).get("result", {})
            note, extraction = result.get("note") or {}, result.get("extraction") or {}
            row["analysis"] = {
                "methods": extraction.get("methods") or note.get("methods"),
                "findings": extraction.get("conclusions") or note.get("main_results") or note.get("short_summary"),
                "limitations": extraction.get("limitations") or note.get("limitations"),
                "stage": record["metadata"].get("note_stage"),
            }
    return papers


def annotate(repo, session, payload):
    keys = payload.get("keys")
    papers = catalog(repo, session, notes=False)
    if not isinstance(keys, list) or not keys or not all(isinstance(k, str) and k in papers for k in keys):
        raise ValueError("请先选择当前会话的文献")
    changes = {k: v for k, v in payload.items() if k in {"favorite", "archived"} and isinstance(v, bool)}
    if "tags" in payload:
        if not isinstance(payload["tags"], list):
            raise ValueError("标签格式错误")
        changes["tags"] = list(dict.fromkeys(str(tag).strip()[:40] for tag in payload["tags"] if str(tag).strip()))[:20]
    for key in keys:
        row = papers[key]
        saved = {k: row[k] for k in ("favorite", "archived", "tags") if k in row}
        name = hashlib.sha256(key.encode()).hexdigest() + ".json"
        repo.write_artifact(session, "library_flags", name, json.dumps({key: {**saved, **changes}}),
                            relative_path=f"artifacts/library/flags/{name}", replace_existing=True)


def import_pdf(repo, session, data: bytes, name: str):
    repo.get(session)
    if not data.startswith(b"%PDF-"):
        raise ValueError("请选择有效的 PDF 文件")
    try:
        reader = PdfReader(io.BytesIO(data))
        if reader.is_encrypted:
            raise ValueError("请先解除 PDF 密码保护")
        text = " ".join((page.extract_text() or "")[:5000] for page in reader.pages[:3])
        title = (reader.metadata.title if reader.metadata else None) or Path(name).stem
        author = (reader.metadata.author if reader.metadata else None) or ""
    except Exception as exc:
        raise ValueError("无法读取此 PDF，请检查文件是否损坏或加密") from exc
    text = " ".join(text.split())
    if not text:
        raise ValueError("未找到可复制的文字，扫描件请先进行 OCR")
    uid = "local-" + hashlib.sha256(data).hexdigest()
    match = re.search(r"\b10\.\d{4,9}/[-._;()/:A-Za-z0-9]+", text[:1200])
    paper = PaperDocument(id=uid, paperId=uid, source="local", title=str(title).strip() or uid,
                          authors=[str(author)] if author else [], abstract=text[:3000],
                          metadata={"excerpt": True, "pages": len(reader.pages),
                                    "possible_doi": match.group().rstrip(".") if match else ""})
    repo.write_artifact(session, "library_pdf", uid + ".pdf", data,
                        relative_path=f"artifacts/library/{uid}.pdf",
                        metadata={"paper": paper.to_dict()}, replace_existing=True)
    return {"key": uid}


def selected_papers(repo, session, keys):
    if not isinstance(keys, list) or not keys or not all(isinstance(key, str) for key in keys):
        raise ValueError("请选择文献")
    papers = catalog(repo, session, notes=False)
    selected = []
    for key in dict.fromkeys(keys):
        row = papers.get(key)
        if not row or row.get("archived"):
            raise SessionError("文献已移出当前文献库，请重新选择", 409)
        data = row["paper"]
        paper = PaperDocument(**{k: v for k, v in data.items() if k in PaperDocument.__dataclass_fields__})
        paper.year = int(paper.year) if paper.year else None
        paper.metadata["manually_selected"] = True
        if row.get("pdf"):
            path = repo.read_artifact_path(session, row["pdf"])
            if not path or not re.fullmatch(r"local-[0-9a-f]{64}", paper.id) or paper.paperId != paper.id:
                raise ValueError("未找到导入的 PDF")
            folder = paper_cache_dir(SystemConfig.load().read.paper_cache_dir, paper)
            folder.mkdir(parents=True, exist_ok=True)
            target = folder / "original.pdf"
            if not target.exists():
                tmp = folder / (uuid.uuid4().hex + ".tmp")
                tmp.write_bytes(path.read_bytes())
                tmp.replace(target)
                write_metadata(folder, paper, source_url=None, content_type="application/pdf")
        selected.append(paper)
    return selected


async def preview(repo, session, body):
    from src.graph.search_node import _balanced_pool, _filter_searchable_papers
    from src.paper_retrieval import PaperSearchService
    topic = str(body.get("topic") or "").strip()
    if not topic:
        raise ValueError("请输入检索关键词")
    repo.get(session)
    options = body.get("constraints") or {}
    limit = max(1, min(60, int(options.get("max_results", 60))))
    try:
        response = await PaperSearchService().async_search(
            query=topic, limit=limit, truncate=False,
            **{k: options[k] for k in ("sources", "year_from", "year_to", "excluded_terms") if k in options})
    except Exception as exc:
        raise SessionError("检索来源暂时不可用，请稍后重试或切换来源", 502) from exc
    items = [p.to_dict() for p in _balanced_pool(_filter_searchable_papers(response.papers), limit)]
    if items:
        name = uuid.uuid4().hex + ".json"
        repo.write_artifact(session, "library_search", name, json.dumps({"topic": topic, "selected_papers": items}),
                            relative_path=f"artifacts/library/{name}")
    return {"keys": [paper_key(p) for p in items], "failed": list(response.errors)}
