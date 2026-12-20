import type { Note, NoteSummary, SaveNoteInput } from "../types";
import { api } from "./api";

export class NotesStore {
  notes = $state<NoteSummary[]>([]);
  currentNote = $state<Note | null>(null);
  loading = $state(false);
  error = $state<string | null>(null);
  darkMode = $state(false);
  searchQuery = $state("");

  async loadNotes() {
    this.loading = true;
    this.error = null;
    try {
      this.notes = await api.listNotes();
    } catch (e) {
      this.error = e instanceof Error ? e.message : String(e);
    } finally {
      this.loading = false;
    }
  }

  async loadNote(id: string) {
    this.loading = true;
    this.error = null;
    try {
      this.currentNote = await api.loadNote(id);
    } catch (e) {
      this.error = e instanceof Error ? e.message : String(e);
    } finally {
      this.loading = false;
    }
  }

  async saveNote(input: SaveNoteInput): Promise<string> {
    this.loading = true;
    this.error = null;
    try {
      const id = await api.saveNote(input);
      await this.loadNotes();
      if (input.id) {
        await this.loadNote(id);
      } else {
        await this.loadNote(id);
      }
      return id;
    } catch (e) {
      this.error = e instanceof Error ? e.message : String(e);
      throw e;
    } finally {
      this.loading = false;
    }
  }

  async deleteNote(id: string) {
    this.loading = true;
    this.error = null;
    try {
      await api.deleteNote(id);
      await this.loadNotes();
      if (this.currentNote?.id === id) {
        this.currentNote = null;
      }
    } catch (e) {
      this.error = e instanceof Error ? e.message : String(e);
    } finally {
      this.loading = false;
    }
  }

  get filteredNotes() {
    const q = this.searchQuery.toLowerCase().trim();
    if (!q) return this.notes;
    return this.notes.filter(
      (n) => n.title.toLowerCase().includes(q),
    );
  }

  toggleDarkMode() {
    this.darkMode = !this.darkMode;
    if (this.darkMode) {
      document.documentElement.classList.add("dark");
    } else {
      document.documentElement.classList.remove("dark");
    }
  }

  initDarkMode() {
    const saved = localStorage.getItem("librenotes-dark");
    if (saved === "1") {
      this.darkMode = true;
      document.documentElement.classList.add("dark");
    }
  }
}

export const store = new NotesStore();
