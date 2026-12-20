import asyncio
import io
import json
import tempfile
import unittest
from types import SimpleNamespace
from unittest.mock import patch

from docx import Document
from fastapi.testclient import TestClient
from pypdf import PdfWriter
from pypdf.generic import DecodedStreamObject, DictionaryObject, NameObject

from src.api.app import create_app
from src.graph.search_node import run_search_agent_node
from src.graph.writing_node import _remove_unknown_citation_markers
from src.paper_retrieval.download import async_download_paper_fulltext
from src.repositories.sessions.sqlite import SQLiteSessionRepository
from src.services.library import selected_papers
from src.services.session_runs import SessionRunBroker


def sample_pdf():
    pdf = PdfWriter()
    page = pdf.add_blank_page(width=500, height=500)
    font = DictionaryObject({NameObject(k): NameObject(v) for k, v in
                             [("/Type", "/Font"), ("/Subtype", "/Type1"), ("/BaseFont", "/Helvetica")]})
    page[NameObject("/Resources")] = DictionaryObject({
        NameObject("/Font"): DictionaryObject({NameObject("/F1"): font})})
    stream = DecodedStreamObject()
    stream.set_data(b"BT /F1 12 Tf 10 300 Td (Sample text for the paper.) Tj ET")
    page[NameObject("/Contents")] = pdf._add_object(stream)
    out = io.BytesIO()
    pdf.write(out)
    return out.getvalue()


class WorkspaceTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.repo = SQLiteSessionRepository(storage_root=self.tmp.name)
        self.client = self.enterContext(TestClient(create_app(sessions_repo=self.repo)))
        self.key = self.repo.create(title="Test").key
        self.url = "/api/sessions/" + self.key

    def test_pdf_upload_and_reuse(self):
        url = self.url + "/library/pdf?name=test.pdf"
        self.assertEqual(self.client.post(url, content=b"bad").status_code, 400)
        data = sample_pdf()
        key = self.client.post(url, content=data).json()["key"]
        self.assertEqual(self.client.post(url, content=data).json()["key"], key)
        rows = self.client.get(self.url + "/library").json()["rows"]
        self.assertEqual(len(rows), 1)
        self.assertIn("Sample text", rows[0]["paper"]["abstract"])
        config = SimpleNamespace(read=SimpleNamespace(paper_cache_dir=self.tmp.name))
        with patch("src.services.library.SystemConfig.load", return_value=config):
            paper = selected_papers(self.repo, self.key, [key])[0]
        result = asyncio.run(async_download_paper_fulltext(paper, cache_dir=self.tmp.name,
            connect_timeout_seconds=1, download_timeout_seconds=1, max_file_size_mb=32))
        self.assertTrue(result.reused_cache)
        self.assertEqual(result.file_path.read_bytes(), data)

    def test_flags_and_session_isolation(self):
        key = self.client.post(self.url + "/library/pdf", content=sample_pdf()).json()["key"]
        other = self.repo.create(title="Other").key
        self.assertEqual(self.client.get(f"/api/sessions/{other}/library").json()["rows"], [])
        for archived in [True, False]:
            res = self.client.post(self.url + "/library/flags", json={
                "keys": [key], "favorite": True, "tags": [" A ", "A"], "archived": archived})
            self.assertEqual(res.status_code, 200)
            item = self.client.get(self.url + "/library").json()["rows"][0]
            self.assertEqual(item["tags"], ["A"])
            self.assertEqual(item["archived"], archived)
            self.assertTrue(item["favorite"])

    def test_selected_papers_skip_search(self):
        papers = [dict(id=name, paperId=name, title=name, abstract="abc") for name in ["one", "two"]]
        self.repo.write_artifact(self.key, "library_search", "a.json",
            json.dumps({"selected_papers":papers}), relative_path="artifacts/library/a.json")
        state = {"request": {"topic":"Demo", "constraints": {"library_keys":["two"]}}}
        runtime = SimpleNamespace(context=SimpleNamespace(session_repo=self.repo, session_key=self.key,
                                  turn_id="t", resources=None, sync_port=None))
        with patch("src.graph.search_node.PaperSearchService", side_effect=AssertionError):
            result = asyncio.run(run_search_agent_node()(state, runtime))
        self.assertEqual([item["id"] for item in result["search_results"]], ["two"])

    def test_word(self):
        md = "# 综述\n\n**论述** [1]。\n\n|题目|年份|\n|---|---|\n|示例|2025|\n\n[1] 李某"
        response = self.client.post(self.url + "/word", json={"markdown":md})
        doc = Document(io.BytesIO(response.content))
        self.assertEqual(doc.tables[0].cell(1, 1).text, "2025")
        self.assertEqual(doc.paragraphs[1].text, "论述 [1]。")

    def test_unknown_citations(self):
        self.assertEqual(_remove_unknown_citation_markers("结论 [P1]", ["P1"]), "结论 〔引用待核实〕")

    def test_broker(self):
        async def check():
            broker = SessionRunBroker()
            for i in range(45):
                await broker.open_run(self.key, str(i), "t", "2026")
                await broker.publish(str(i), {"event": "message"})
                if i:
                    await broker.close_run(str(i))
            self.assertEqual(broker.active_run_id(self.key), "0")
            self.assertIsNone(broker.get_run("1"))
            self.assertEqual(len([e async for e in broker.subscribe("44")]), 1)
        asyncio.run(check())
