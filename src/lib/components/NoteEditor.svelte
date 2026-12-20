<script lang="ts">
  import type { Note } from "../../types";
  import { store } from "#lib/state";

  let { note }: { note: Note | null } = $props();

  let editContent = $state("");
  let editTitle = $state("");
  let dirty = $state(false);
  let saving = $state(false);

  $effect(() => {
    if (note) {
      editTitle = note.title;
      editContent = note.content;
      dirty = false;
    }
  });

  async function save() {
    if (!note) return;
    saving = true;
    try {
      await store.saveNote({
        id: note.id,
        title: editTitle,
        content: editContent,
      });
      dirty = false;
    } finally {
      saving = false;
    }
  }

  function renderMarkdown(text: string): string {
    if (!text) return "";
    let html = text
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;");

    // Headers
    html = html.replace(/^# (.*$)/gm, "<h1>$1</h1>");
    html = html.replace(/^## (.*$)/gm, "<h2>$1</h2>");
    html = html.replace(/^### (.*$)/gm, "<h3>$1</h2>");
    html = html.replace(/^#### (.*$)/gm, "<h4>$1</h4>");

    // Bold and italic
    html = html.replace(/\*\*(.*?)\*\*/g, "<strong>$1</strong>");
    html = html.replace(/\*(.*?)\*/g, "<em>$1</em>");

    // Code inline
    html = html.replace(/`(.*?)`/g, "<code>$1</code>");

    // Links
    html = html.replace(/\[([^\]]+)\]\(([^)]+)\)/g, '<a href="$2">$1</a>');

    // Lists
    html = html.replace(/^- (.*$)/gm, "<li>$1</li>");
    html = html.replace(/(<li>.*<\/li>\n?)+/g, (m) => `<ul>${m}</ul>`);

    // Line breaks
    html = html.replace(/\n\n/g, "</p><p>");
    html = html.replace(/\n/g, "<br>");
    html = "<p>" + html + "</p>";

    return html;
  }
</script>

{#if note}
  <div class="editor-split">
    <div class="editor-pane">
      <label class="small mb-2" for="note-title">Título</label>
      <input
        id="note-title"
        bind:value={editTitle}
        placeholder="Título de la nota"
        class="flex-1"
        oninput={() => (dirty = true)}
      />
      <textarea
        bind:value={editContent}
        placeholder="Escribe tu nota aquí…"
        class="editor-textarea flex-1 mt-2"
        oninput={() => (dirty = true)}
        spellcheck="true"
      ></textarea>
      {#if dirty}
        <div class="mb-2 flex items-center gap-2">
          <span class="small muted">Sin guardar</span>
          <button class="ghost secondary" onclick={save} disabled={saving}>
            {saving ? "Guardando…" : "Guardar"}
          </button>
        </div>
      {/if}
    </div>

    <div class="preview-pane">
      <div class="preview-content">
        {@html renderMarkdown(editContent || "")}
        {#if !editContent.trim()}
          <div class="empty-state">
            <div class="empty-icon">✨</div>
            <div>Empieza a escribir…</div>
          </div>
        {/if}
      </div>
    </div>
  </div>
{:else}
  <div class="empty-state">
    <div class="empty-icon">📝</div>
    <h3>Selecciona una nota o crea una nueva</h3>
    <p class="small muted mt-2">Tus notas aparecen aquí a la izquierda</p>
  </div>
{/if}

<style>
  .editor-split {
    display: grid;
    grid-template-columns: 1fr 1fr;
    height: calc(100vh - 64px);
    gap: 0;
  }
  .editor-pane {
    background: var(--surface);
    border-right: 1px solid var(--line);
    overflow-y: auto;
    padding: 2rem;
    display: flex;
    flex-direction: column;
  }
  .preview-pane {
    background: var(--surface);
    overflow-y: auto;
    padding: 2rem;
  }
  .editor-textarea {
    width: 100%;
    height: 100%;
    font-family: ui-monospace, "Cascadia Code", "SF Mono", Consolas, monospace;
    font-size: 0.95rem;
    line-height: 1.7;
    background: transparent;
    border: none;
    color: var(--ink);
    resize: none;
    outline: none;
    padding: 0;
  }
  .preview-content {
    color: var(--ink);
  }
  .preview-content h1,
  .preview-content h2,
  .preview-content h3,
  .preview-content h4 {
    color: var(--ink);
    margin-top: 1.2rem;
    margin-bottom: 0.5rem;
  }
  .preview-content h1 { font-size: 1.75rem; border-bottom: 2px solid var(--line); padding-bottom: 0.4rem; }
  .preview-content h2 { font-size: 1.5rem; border-bottom: 1px solid var(--line); padding-bottom: 0.3rem; }
  .preview-content h3 { font-size: 1.25rem; }
  .preview-content p { margin: 0.7rem 0; line-height: 1.7; }
  .preview-content code {
    background: var(--bg-soft);
    padding: 0.15rem 0.4rem;
    border-radius: 4px;
    font-family: ui-monospace, monospace;
    font-size: 0.85rem;
    color: var(--brand);
  }
  .preview-content pre {
    background: var(--bg-soft);
    padding: 1rem;
    border-radius: var(--radius-md);
    overflow-x: auto;
    margin: 0.8rem 0;
  }
  .preview-content pre code {
    background: transparent;
    padding: 0;
    color: inherit;
  }
  .preview-content ul, .preview-content ol {
    margin: 0.7rem 0;
    padding-left: 1.5rem;
  }
  .preview-content li { margin: 0.3rem 0; }
  .preview-content blockquote {
    border-left: 4px solid var(--brand);
    padding-left: 1rem;
    margin: 0.8rem 0;
    color: var(--ink-soft);
    font-style: italic;
  }
  .preview-content hr {
    border: none;
    border-top: 1px solid var(--line);
    margin: 1rem 0;
  }
  .preview-content table {
    border-collapse: collapse;
    width: 100%;
    margin: 0.8rem 0;
  }
  .preview-content th, .preview-content td {
    border: 1px solid var(--line);
    padding: 0.5rem 0.75rem;
    text-align: left;
  }
  .preview-content a { color: var(--brand); text-decoration: underline; }

  @media (max-width: 720px) {
    .editor-split { grid-template-columns: 1fr; }
    .preview-pane { display: none; }
  }
</style>
