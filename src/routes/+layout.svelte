<script lang="ts">
  import "../app.css";
  import { store } from "#lib/state";
  import NewNoteButton from "../lib/components/NewNoteButton.svelte";

  store.initDarkMode();
  store.loadNotes();
</script>

<div class="app-shell">
  <aside class="sidebar">
    <div class="sidebar-header">
      <div class="logo">📔</div>
      <div class="logo-text">LibreNotes</div>
    </div>

    <div class="search-wrap">
      <label class="small muted mb-2" for="search-input">Buscar notas</label>
      <input
        id="search-input"
        class="search-input"
        bind:value={store.searchQuery}
        placeholder="Buscar por título…"
        autocomplete="off"
      />
    </div>

    <div class="notes-list">
      {#if store.loading}
        <div class="flex items-center gap-2 mb-4">
          <span class="small muted">Cargando…</span>
        </div>
      {:else if store.filteredNotes.length === 0}
        <div class="empty-state" style="padding: 1rem; height: auto;">
          <div class="empty-icon">📭</div>
          <div class="small">No hay notas todavía</div>
          <p class="small muted mt-2">Crea tu primera nota con el botón ✎</p>
        </div>
      {/if}
      {#each store.filteredNotes as note (note.id)}
        <NoteCard {note} selected={store.currentNote?.id === note.id} />
      {/each}
    </div>
  </aside>

  <div class="main-content">
    <header class="header-bar">
      <div class="flex items-center gap-2">
        <button class="ghost secondary" onclick={() => store.toggleDarkMode()}
                aria-label="Cambiar tema">
          {store.darkMode ? "☀️" : "🌙"}
        </button>
        <h1 class="header-title">{store.currentNote?.title || "LibreNotes"}</h1>
      </div>
      <div class="header-actions">
        {#if store.currentNote}
          <button class="ghost danger" onclick={() => {
            if (confirm("¿Eliminar esta nota?")) {
              store.deleteNote(store.currentNote!.id);
            }
          }} aria-label="Eliminar nota">🗑️</button>
        {/if}
      </div>
    </header>

    <div class="editor-area">
      {@render children()}
    </div>
  </div>
</div>

<NewNoteButton />

<style>
  :global(body) {
    user-select: text;
    -webkit-user-select: text;
  }
</style>
