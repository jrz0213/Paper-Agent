<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { Star, X, FileUp, Library, LoaderCircle, Table2, Search } from "lucide-vue-next";
import { api, base, download, serialize, show, type LibraryRow } from "../../lib/library";
import type { SessionConstraints } from "../../types/sessions";

const props = defineProps<{ session: string; topic: string; constraints: SessionConstraints; mode: string; running: boolean }>();
const emit = defineEmits<{ close: []; remove: [keys: string[]]; select: [keys: string[]] }>();
const dialog = ref<HTMLDialogElement>();
const upload = ref<HTMLInputElement>();
const rows = ref<LibraryRow[]>([]);
const query = ref("");
const tab = ref("全部");
const tags = ref("");
const recent = ref<string[] | null>(null);
const checked = ref<string[]>([...(props.constraints.library_keys || [])]);
const compare = ref(false);
const pending = ref("");
const message = ref("");
const path = base(props.session) + "/library";
const active = computed(() => rows.value.filter(row => checked.value.includes(row.key)));
const filtered = computed(() => rows.value.filter(row => {
  if (Boolean(row.archived) !== (tab.value === "已移出")) return false;
  if (tab.value === "本次检索" && !recent.value?.includes(row.key)) return false;
  if (tab.value === "收藏" && !row.favorite) return false;
  if (tab.value === "本地 PDF" && !row.pdf) return false;
  return [row.paper.title, row.paper.year, row.paper.doi, ...row.paper.authors, ...(row.tags || [])]
    .join(" ").toLowerCase().includes(query.value.trim().toLowerCase());
}));
const visible = computed(() => compare.value && active.value.length ? active.value : filtered.value);
const all = computed(() => filtered.value.length > 0 && filtered.value.every(row => checked.value.includes(row.key)));
function toggleAll() {
  const ids = filtered.value.map(r => r.key);
  checked.value = all.value ? checked.value.filter(k => !ids.includes(k)) : [...new Set([...checked.value, ...ids])];
}
function changeTab(name: string) {
  tab.value = name; checked.value = []; compare.value = false; query.value = "";
}
async function refresh() {
  rows.value = (await (await api(path)).json()).rows.reverse();
}
async function run(label: string, task: () => Promise<void>) {
  if (pending.value) return;
  pending.value = label;
  message.value = "";
  try { await task(); }
  catch (e) { message.value = e instanceof Error ? e.message : "操作失败"; }
  finally { pending.value = ""; }
}
async function files(input: FileList | null) {
  if (!input?.length) return;
  const list = Array.from(input);
  if (upload.value) upload.value.value = "";
  await run("正在解析 PDF", async () => {
    changeTab("本地 PDF");
    const errors: string[] = [];
    for (const file of list) {
      try {
        if (file.size > 32 * 1024 * 1024) throw new Error("超过 32 MB");
        const result = await (await api(path + "/pdf?name=" + encodeURIComponent(file.name), file)).json();
        if (!checked.value.includes(result.key)) checked.value.push(result.key);
      } catch (e) { errors.push(file.name + " · " + (e as Error).message); }
    }
    await refresh();
    checked.value = checked.value.filter(k => filtered.value.some(r => r.key === k));
    message.value = errors.join(" / ") || "导入完成。重复文件会合并，已移出的文件可在「已移出」恢复。";
  });
}
async function flags(changes: object, keys = checked.value) {
  await run("正在保存", async () => {
    await api(path + "/flags", {keys, ...changes});
    await refresh();
    if ("archived" in changes) {
      checked.value = [];
      if (changes.archived) emit("remove", keys);
    }
    tags.value = "";
  });
}
function save(format: "bib" | "ris" | "csv") {
  const list = active.value.length ? active.value : filtered.value;
  download(new Blob([serialize(list, format)], { type: "text/plain;charset=utf-8" }), "papers." + format);
}
function href(row: LibraryRow) {
  if (row.pdf) return base(props.session) + "/artifacts/" + encodeURIComponent(row.pdf);
  return /^https?:\/\//i.test(row.paper.url || "") ? row.paper.url : undefined;
}
onMounted(() => {
  dialog.value?.showModal();

  void run(props.mode === "search" ? "正在检索论文" : "正在读取文献", async () => {
    await refresh();
    checked.value = checked.value.filter(k => rows.value.some(r => !r.archived && r.key === k));
    if (props.mode === "pdf") {
      changeTab("本地 PDF");
      upload.value?.click();
    }
    if (props.mode === "search") {
      const result = await (await api(path + "/search", { topic: props.topic, constraints: props.constraints })).json();
      recent.value = result.keys;
      await refresh();
      changeTab("本次检索");
      if (result.failed.length) message.value = "以下来源未返回结果 · " + result.failed.join("、");
    }
  });
});
</script>

<template>
  <dialog ref="dialog" class="pa-library" @close="emit('close')" @dragover.prevent @drop.prevent="files($event.dataTransfer?.files || null)">
    <header><h2><Library :size="20"/> 会话文献库</h2>
      <button class="pa-btn" :disabled="!!pending" @click="upload?.click()"><FileUp :size="16"/> 导入 PDF</button>
      <input ref="upload" hidden type="file" multiple accept=".pdf" @change="files(upload?.files || null)">
      <button class="pa-btn" aria-label="关闭文献库" @click="dialog?.close()"><X :size="18"/></button>
    </header>
    <p class="pa-help">可拖入文字版 PDF，每篇最多 32 MB。启动研究后，所选论文内容会发送至已配置的模型。移出后可恢复。</p>
    <div class="pa-tools">
      <button v-for="name in [...(recent ? ['本次检索'] : []),'全部','本地 PDF','收藏','已移出']" :key="name"
        class="pa-btn" :aria-pressed="tab === name" @click="changeTab(name)">{{ name }}</button>
      <label class="pa-filter"><Search :size="15"/><input v-model="query" aria-label="筛选文献" placeholder="题名、作者、年份或标签"/></label>
      <button class="pa-btn" :aria-pressed="compare" @click="compare = !compare"><Table2 :size="15"/> {{ compare ? '返回列表' : '对比' }}</button>
    </div>
    <div v-if="pending || message" class="pa-notice" role="status"><LoaderCircle v-if="pending" class="spinning" :size="16"/> {{ pending || message }}</div>
    <div class="pa-table">
      <table v-if="visible.length">
        <thead><tr><th v-if="!compare"><input type="checkbox" :checked="all" aria-label="选择筛选结果" @change="toggleAll"></th>
          <th>论文 · {{ visible.length }} 篇</th>
          <template v-if="compare"><th>研究方法</th><th>主要发现</th><th>局限</th></template>
          <template v-else><th>来源</th><th>年份</th><th>收藏</th></template>
        </tr></thead>
        <tbody><tr v-for="row in visible" :key="row.key">
          <td v-if="!compare"><input v-model="checked" type="checkbox" :value="row.key" :aria-label="row.paper.title"></td>
          <td><a :href="href(row)" target="_blank" rel="noopener noreferrer">{{ row.paper.title }}</a>
            <small>{{ row.paper.authors.slice(0,4).join(' · ') }} {{ row.paper.doi }}</small>
            <small v-if="row.tags?.length">{{ row.tags.join(' · ') }}</small>
            <details v-if="row.paper.abstract"><summary>{{ row.pdf ? "首页节选" : "摘要" }}</summary>{{ row.paper.abstract }}</details>
          </td>
          <template v-if="compare">
            <td>{{ show(row.analysis?.methods) || '暂无笔记' }}</td><td>{{ show(row.analysis?.findings) || '—' }}</td><td>{{ show(row.analysis?.limitations) || '—' }}</td>
          </template>
          <template v-else>
            <td>{{ row.pdf ? "本地 PDF" : row.paper.source }}</td><td>{{ row.paper.year || '—' }}</td>
            <td><button class="pa-btn" :aria-label="row.favorite ? '取消收藏' : '收藏文献'" :disabled="!!pending"
              @click="flags({ favorite: !row.favorite }, [row.key])"><Star :fill="row.favorite ? '#c18a31' : 'none'" :size="16"/></button></td>
          </template>
        </tr></tbody>
      </table>
      <div v-else-if="!pending" class="pa-empty"><Library :size="32"/><strong>这里还没有匹配的文献</strong>可导入 PDF，或回到工作台输入关键词后点击「先检索」。</div>
    </div>
    <div v-if="checked.length" class="pa-tools">
      <span>已选 {{ checked.length }} 篇</span><button class="pa-btn" @click="checked=[]">清空选择</button>
      <input v-model="tags" aria-label="新标签" placeholder="标签，用逗号分隔">
      <button class="pa-btn" :disabled="!!pending" @click="flags({tags: tags.split(/[,，]/)})">{{ tags.trim() ? '替换标签' : '清除标签' }}</button>
      <button class="pa-btn" :disabled="!!pending" @click="flags({archived:tab!=='已移出'})">{{ tab==='已移出' ? '恢复' : '移出' }}</button>
    </div>
    <footer>
      <span>导出{{ checked.length ? '所选' : '列表' }}</span>
      <button v-for="fmt in (['bib','ris','csv'] as const)" :key="fmt" class="pa-btn" :disabled="!visible.length" @click="save(fmt)">{{ fmt === 'bib' ? 'BibTeX' : fmt.toUpperCase() }}</button>
      <button class="pa-btn primary" :disabled="!!pending || running || !checked.length || tab==='已移出'" @click="emit('select', checked)">使用所选文献</button>
    </footer>
  </dialog>
</template>
