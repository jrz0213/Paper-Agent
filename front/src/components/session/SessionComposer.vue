<script setup lang="ts">
import { ArrowRight, Search, SlidersHorizontal, FileUp, LibraryBig, Square, LoaderCircle, ArrowUpRight, X, ChevronDown } from "lucide-vue-next";
import { computed, ref } from "vue";
import type { SessionConstraints } from "../../types/sessions";

const props = defineProps<{
  modelValue: string; running: boolean; sending: boolean; cancellable?: boolean;
  cancelling?: boolean; variant?: "welcome" | "default"; constraints: SessionConstraints;
}>();
const emit = defineEmits<{
  "update:modelValue": [value: string]; "update:constraints": [value: SessionConstraints];
  submit: []; cancel: []; library: [mode: string];
}>();
const open = ref(false);
const welcome = computed(() => props.variant === "welcome");
const busy = computed(() => props.running || props.sending);
const count = computed(() => props.constraints.library_keys?.length || 0);
const options = [["arxiv","arXiv"],["openalex","OpenAlex"],["semantic_scholar","Semantic Scholar"]];
const templates = [
  ["方法对比","比较长文本摘要中的抽取式与生成式方法，重点分析评价指标、数据集和局限。"],
  ["研究进展","梳理近五年固态电池界面稳定性的研究进展与技术挑战。"],
  ["研究空白","总结城市热岛对居民健康的影响，归纳研究共识、争议与尚未解决的问题。"],
];
const fields = [
  ["year_from","起始年份",1000,9999,"不限"], ["year_to","结束年份",1000,9999,"不限"],
  ["max_results","检索上限",1,60,"60"], ["deep_read_limit","精读上限",0,60,"10"],
] as const;
const error = computed(() => {
  const c = props.constraints;
  for (const [key,label,min,max] of fields) {
    if (count.value && key !== "deep_read_limit") continue;
    const value = c[key];
    if (value !== undefined && (!Number.isInteger(value) || value < min || value > max)) return label + "应为 " + min + " 至 " + max + " 的整数";
  }
  if (!count.value && c.year_from && c.year_to && c.year_from > c.year_to) return "起始年份不能晚于结束年份";
  return "";
});
function patch(changes: SessionConstraints) { emit("update:constraints", {...props.constraints, ...changes}); }
function toggle(source: string) {
  const list = props.constraints.sources || options.map(o => o[0]);
  const result = list.includes(source) ? list.filter(s => s !== source) : [...list,source];
  if (result.length) patch({ sources: result });
}
function send() {
  if (!busy.value && props.modelValue.trim() && !error.value) emit("submit");
}
</script>

<template>
  <section class="pa-compose" :class="{ welcome }">
    <header v-if="welcome" class="pa-hero">
      <div><span class="pa-kicker">RESEARCH WORKSPACE</span>
        <h1>今天想研究什么？</h1>
        <p>从一个问题出发，检索文献、精读原文，生成带引用的综述。</p>
      </div>
      <svg viewBox="0 0 320 140" aria-hidden="true">
        <circle cx="220" cy="49" r="29" fill="#da8f51"/>
        <path v-for="i in 28" :key="i" :d="'M0 '+(98+i*1.3)+' Q50 '+(91+i)+' 99 '+(60+i*2.6)+' T195 '+(69+i*2.1)+' Q277 '+(106+i)+' 320 '+(22+i*3.4)" stroke="#437669" stroke-width=".8" fill="none"/>
        <path v-for="i in 17" :key="'a'+i" :d="'M5 '+(73+i*3)+' Q60 '+(147+i)+' 158 '+(85+i*2.8)+' T316 '+(84+i*3)" stroke="#86a999" stroke-width=".7" fill="none"/>
      </svg>
    </header>
    <div class="pa-prompt">
      <textarea aria-label="研究主题" :rows="welcome ? 4 : 2" :value="modelValue" :disabled="busy"
        @input="emit('update:modelValue', ($event.target as HTMLTextAreaElement).value)"
        @keydown.ctrl.enter.prevent="send" @keydown.meta.enter.prevent="send"
        :placeholder="welcome ? '输入研究主题、问题或检索关键词…' : '输入下一个研究问题…'"/>
      <div v-if="count" class="pa-pick">仅使用已选的 {{ count }} 篇文献，跳过网络检索
        <button aria-label="取消选定文献" @click="patch({library_keys: undefined})"><X :size="15"/></button>
      </div>
      <div v-if="open" class="pa-conditions">
        <div v-if="!count" class="pa-sources"><b>数据来源</b>
          <button v-for="[id,name] in options" :key="id" :disabled="busy" class="pa-btn" :aria-pressed="!constraints.sources || constraints.sources.includes(id)" @click="toggle(id)">{{ name }}</button>
        </div>
        <div class="pa-fields">
          <label v-for="[key,label,min,max,hint] in fields" v-show="!count || key==='deep_read_limit'" :key="key">{{ label }}
            <input type="number" :disabled="busy" :min="min" :max="max" :placeholder="hint" :value="constraints[key]"
              @input="patch({[key]: ($event.target as HTMLInputElement).value === '' ? undefined : ($event.target as HTMLInputElement).valueAsNumber})">
          </label>
          <label v-if="!count">排除词<input placeholder="逗号分隔" :disabled="busy" :value="constraints.excluded_terms?.join(',')" @change="patch({excluded_terms: ($event.target as HTMLInputElement).value.split(/[,，]/).map(t=>t.trim()).filter(Boolean)})"></label>
        </div>
        <button class="pa-btn" @click="emit('update:constraints', {library_keys:constraints.library_keys})">重置条件</button>
      </div>
      <p v-if="error" role="alert">{{ error }}</p>
      <div class="pa-actions">
        <button class="pa-btn plain" :aria-expanded="open" @click="open = !open"><SlidersHorizontal :size="16"/>检索条件<ChevronDown :size="13"/></button>
        <button class="pa-btn plain" :disabled="busy" @click="emit('library','pdf')"><FileUp :size="16"/>导入 PDF</button>
        <button class="pa-btn plain" @click="emit('library','list')"><LibraryBig :size="16"/>文献库</button>
        <div class="pa-spacer"></div>
        <button v-if="!count && !busy" class="pa-btn" :disabled="!modelValue.trim() || !!error" @click="emit('library','search')"><Search :size="16"/>先检索</button>
        <button v-if="cancellable" class="pa-btn primary" :disabled="cancelling" @click="emit('cancel')"><Square :size="15"/>停止</button>
        <button v-else class="pa-btn primary" :disabled="busy || !modelValue.trim() || !!error" @click="send">{{ busy ? "处理中" : "开始研究" }}<LoaderCircle v-if="busy" class="spinning" :size="16"/><ArrowRight v-else :size="16"/></button>
      </div>
    </div>
    <div v-if="welcome" class="pa-hint"><span>{{ count ? '已指定研究范围' : (constraints.sources || options.map(o => o[0])).map(id => options.find(o => o[0]===id)?.[1]).join('  ·  ') }}</span><span>精读上限 {{ constraints.deep_read_limit ?? 10 }} 篇</span></div>
    <section v-if="welcome" class="pa-examples">
      <h2>试试这些研究问题</h2>
      <div><button v-for="[name,text] in templates" :key="name" @click="emit('update:modelValue', text)">
        <strong>{{ name }}<ArrowUpRight :size="16"/></strong>{{ text }}
      </button></div>
    </section>
  </section>
</template>
