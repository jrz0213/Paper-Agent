"""Paper-Agent 离线回归测试，基于 main 分支 faddd5e。

在已安装依赖的仓库根目录执行
    uv run python /path/to/test_paper_agent_regressions.py

也可复制到 test/ 下随 unittest discover 运行。所有输入均为模拟数据。
4 个测试描述修复后的预期行为，上游 faddd5e 应出现 4 个失败。
"""

import asyncio
import sys
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path

import httpx

if __name__ == "__main__":
    sys.path.insert(0, str(Path.cwd()))

from src.graph.search_node import _filter_searchable_papers
from src.graph.writing_node import (
    _extract_paper_ids_from_sections,
    _remove_unknown_citation_markers,
)
from src.paper_retrieval.connectors.arxiv import ArxivPaperConnector
from src.paper_retrieval.models import PaperDocument
from src.paper_retrieval.service import PaperSearchService


class _Source:
    def __init__(self, paper):
        self.paper = paper

    async def async_search(self, request, *, client=None):
        return [self.paper]


async def _search(first):
    # 每次构造新对象，防止上一次合并对下一次测试产生影响。
    shared = dict(title="A study", doi="10.1234/abc.567")
    sparse = PaperDocument(id="a", source="openalex", **shared)
    rich = PaperDocument(
        id="b", source="semantic_scholar", abstract="Complete abstract",
        pdf_url="https://example.org/paper.pdf", **shared,
    )
    service = PaperSearchService({p.source: _Source(p) for p in (sparse, rich)})
    order = [sparse.source, rich.source]
    if first == rich.source:
        order.reverse()
    result = await service.async_search(query="A study", sources=order, truncate=False)
    return [(p.abstract, p.pdf_url) for p in _filter_searchable_papers(result.papers)]


class PaperAgentRegressions(unittest.TestCase):
    def test_arxiv_preserves_full_doi(self):
        entry = ET.fromstring("""
            <entry xmlns="http://www.w3.org/2005/Atom">
              <title>A study</title>
              <id>https://arxiv.org/abs/2401.00001v1</id>
              <link title="doi" href="https://doi.org/10.1234/abc.567"/>
            </entry>""")
        with httpx.Client(transport=httpx.MockTransport(lambda r: httpx.Response(500))) as client:
            paper = ArxivPaperConnector(client=client).normalize_paper(entry)
        self.assertEqual(paper.doi, "10.1234/abc.567")

    def test_duplicate_metadata_survives_both_source_orders(self):
        expected = [("Complete abstract", "https://example.org/paper.pdf")]
        results = [asyncio.run(_search(s)) for s in ("openalex", "semantic_scholar")]
        self.assertEqual(results, [expected, expected])

    def _check_non_citation(self, text):
        # 没有对应的文献元数据，模拟终稿生成时的未知引用清理。
        candidates = _extract_paper_ids_from_sections([{"content": text}])
        self.assertEqual(_remove_unknown_citation_markers(text, candidates), text)

    def test_preserve_markdown_link_label(self):
        self._check_non_citation("参见 [GPT-4](https://example.org/model)。")

    def test_preserve_numeric_interval(self):
        self._check_non_citation("概率的取值范围为 [0,1]。")


if __name__ == "__main__":
    unittest.main(verbosity=2)
