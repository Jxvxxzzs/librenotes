<script lang="ts">
  import type { NoteSummary } from "../../types";
  import { store } from "#lib/state";

  let { note, selected }: { note: NoteSummary; selected: boolean } = $props();

  function select() {
    store.loadNote(note.id);
  }
</script>

<div
  class="note-card"
  class:sel={selected}
  onclick={select}
  role="button"
  tabindex="0"
  aria-label={`Abrir nota: ${note.title}`}
>
  <div class="icon">📝</div>
  <div class="info">
    <div class="title">{note.title}</div>
    <div class="meta">{new Date(note.updated_at).toLocaleDateString("es-ES", { month: "short", day: "numeric" })}</div>
  </div>
</div>

<style>
  .note-card {
    display: flex;
    align-items: center;
    gap: 0.8rem;
    padding: 0.85rem;
    border-radius: var(--radius-md);
    background: var(--bg-soft);
    border: 1px solid transparent;
    cursor: pointer;
    transition: background 0.15s, border-color 0.15s, transform 0.08s;
  }
  .note-card:hover {
    background: var(--surface);
    border-color: var(--line);
    transform: translateY(-1px);
  }
  .note-card.sel {
    background: var(--brand-soft);
    border-color: var(--brand);
  }
  .note-card .icon {
    width: 32px; height: 32px;
    border-radius: 10px;
    background: var(--surface);
    border: 1px solid var(--line);
    display: grid; place-items: center;
    font-size: 1.1rem;
    flex-shrink: 0;
  }
  .note-card .info { flex: 1; min-width: 0; }
  .note-card .title {
    font-weight: 600;
    font-size: 0.95rem;
    color: var(--ink);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .note-card .meta {
    font-size: 0.75rem;
    color: var(--ink-soft);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
