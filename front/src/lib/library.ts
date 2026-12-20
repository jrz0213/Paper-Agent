export interface LibraryRow {
  key: string;
  paper: {
    title: string; source: string; year?: number; doi?: string; url?: string;
    authors: string[]; abstract: string; venue?: string; journal_conference?: string;
    volume?: string; issue?: string;
  };
  pdf?: string;
  tags?: string[];
  favorite?: boolean;
  archived?: boolean;
  analysis?: { methods?: string | string[]; findings?: string | string[]; limitations?: string | string[]; stage?: string };
}

export const base = (key: string) => "/api/sessions/" + encodeURIComponent(key);
export async function api(path: string, body?: unknown) {
  const response = await fetch(path, body === undefined ? {} : {
    method: "POST", headers: {"Content-Type": body instanceof File ? "application/pdf" : "application/json"},
    body: body instanceof File ? body : JSON.stringify(body),
  });
  if (!response.ok) {
    const error = await response.json().catch(() => ({}));
    throw new Error(error.error?.message || error.detail || "请求失败，请重试");
  }
  return response;
}
export function download(blob: Blob, name: string) {
  const a = document.createElement("a");
  a.href = URL.createObjectURL(blob);
  a.download = name;
  document.body.append(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(a.href), 30000);
}
export const show = (value?: string | string[]) => (Array.isArray(value) ? value.join("；") : value) || "";
const clean = (s: unknown) => String(s ?? "").replace(/\s+/g, " ").trim();
const tex = (s: string) => clean(s).replace(/[\\{}%$&#_^~]/g, ch => {
  if (ch === "\\") return "\\textbackslash{}";
  if (ch === "~") return "\\textasciitilde{}";
  if (ch === "^") return "\\textasciicircum{}";
  return "\\" + ch;
});
const csv = (s: unknown) => '"' + clean(s).replace(/^[=+\-@]/, "'$&").replaceAll('"', '""') + '"';

export function serialize(rows: LibraryRow[], format: "bib" | "ris" | "csv") {
  if (format === "csv") {
    const entries = rows.map(({paper: p, analysis: a}) => [
      p.title, p.year, p.authors.join("; "), p.doi, p.source, show(a?.methods),
      show(a?.findings), show(a?.limitations), p.abstract,
    ]);
    return "\uFEFF" + [["题名","年份","作者","DOI","来源","方法","发现","局限","摘要或首页节选"], ...entries]
      .map(row => row.map(csv).join(",")).join("\r\n");
  }
  return rows.map(({paper: p}, i) => {
    const journal = p.journal_conference || p.venue;
    const article = journal && journal !== "arXiv";
    const authors = p.authors.map(clean).filter(Boolean);
    if (format === "ris") {
      const fields = [["TY",article ? "JOUR" : "GEN"],["TI",p.title],...authors.map(a => ["AU",a]),
        ["PY",p.year],["JO",journal],["VL",p.volume],["IS",p.issue],["DO",p.doi],["UR",p.url]];
      return fields.filter(([,v]) => v).map(([k,v]) => k+"  - "+clean(v)).join("\r\n") + "\r\nER  -\r\n";
    }
    const fields = { title: p.title, author: authors.join(" and "), year: p.year, journal,
      volume: p.volume, number: p.issue, doi: p.doi, url: p.url };
    const entries = Object.entries(fields).filter(([,v]) => v).map(([k,v]) => "  " + k + " = {" + tex(String(v)) + "}");
    return "@" + (article ? "article" : "misc") + "{paper" + (i+1) + ",\n" + entries.join(",\n") + "\n}\n";
  }).join("\r\n");
}
