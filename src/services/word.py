"""Render the same Markdown shown in the workspace without fetching external resources."""
from io import BytesIO

from docx import Document
from docx.oxml.ns import qn
from docx.shared import Pt, RGBColor, Mm
from markdown_it import MarkdownIt


def render_word(markdown: str) -> bytes:
    if not markdown.strip():
        raise ValueError("尚无综述正文")
    doc = Document()
    page = doc.sections[0]
    page.page_width, page.page_height = Mm(210), Mm(297)
    page.left_margin = page.right_margin = Mm(24)
    for style in ["Normal", *(f"Heading {i}" for i in range(1, 7))]:
        fmt = doc.styles[style]
        fmt.font.name = "Times New Roman"
        fmt.element.rPr.rFonts.set(qn("w:eastAsia"), "宋体" if style == "Normal" else "微软雅黑")
        fmt.font.color.rgb = RGBColor.from_string("1B3440")
    body = doc.styles["Normal"]
    body.font.size = Pt(11)
    body.paragraph_format.line_spacing = 1.5
    lists, table, row, cell = [], None, None, None
    level = 0
    for token in MarkdownIt("commonmark", {"html": False}).enable("table").parse(markdown):
        kind = token.type
        if kind == "heading_open":
            level = int(token.tag[1])
        elif kind == "heading_close":
            level = 0
        elif kind in ("ordered_list_open", "bullet_list_open"):
            lists.append("List Number" if kind.startswith("ordered") else "List Bullet")
        elif kind in ("ordered_list_close", "bullet_list_close"):
            lists.pop()
        elif kind == "table_open":
            table = doc.add_table(rows=0, cols=0)
            table.style = "Table Grid"
        elif kind == "tr_open":
            row, col = table.add_row(), 0
        elif kind in ("td_open", "th_open"):
            if col >= len(table.columns):
                table.add_column(Mm(35))
            cell = row.cells[col].paragraphs[0]
            col += 1
        elif kind in ("td_close", "th_close"):
            cell = None
        elif kind in ("code_block", "fence"):
            doc.add_paragraph(token.content)
        elif kind == "inline":
            para = cell if cell is not None else (
                doc.add_heading(level=level) if level else doc.add_paragraph(style=lists[-1] if lists else None)
            )
            bold = italic = False
            link = ""
            for item in token.children or []:
                if item.type.startswith("strong_"):
                    bold = item.type == "strong_open"
                elif item.type.startswith("em_"):
                    italic = item.type == "em_open"
                elif item.type == "link_open":
                    link = item.attrGet("href") or ""
                elif item.type == "link_close" and link and link != para.text:
                    para.add_run(f" ({link})")
                elif item.type in ("hardbreak", "softbreak"):
                    para.add_run().add_break()
                elif item.content:
                    run = para.add_run(item.content)
                    if bold:
                        run.bold = True
                    if italic:
                        run.italic = True
    out = BytesIO()
    doc.save(out)
    return out.getvalue()
