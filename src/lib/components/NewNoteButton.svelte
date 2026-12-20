<script lang="ts">
  import { store } from "#lib/state";

  function newNote() {
    store.currentNote = {
      id: crypto.randomUUID(),
      title: "Nueva nota",
      content: "",
      updated_at: new Date().toISOString(),
    };
  }
</script>

<button class="fab" onclick={newNote} aria-label="Nueva nota">✎</button>

<style>
  .fab {
    position: fixed;
    right: 1.5rem;
    bottom: 1.5rem;
    width: 56px; height: 56px;
    border-radius: 16px;
    background: var(--brand);
    color: var(--brand-ink);
    border: none;
    font-size: 1.5rem;
    display: grid; place-items: center;
    box-shadow: 0 6px 16px rgba(99, 102, 241, 0.4);
    z-index: 50;
    transition: transform 0.15s, box-shadow 0.15s;
  }
  .fab:hover { box-shadow: 0 8px 20px rgba(99, 102, 241, 0.5); transform: scale(1.05); }
  .fab:active { transform: scale(0.95); }
</style>
