// Envoltorios tipados para los comandos Tauri de LibreNotes.
import { invoke } from "@tauri-apps/api/core";
import type { Note, SaveNoteInput, NoteSummary } from "../types";

export const api = {
  saveNote: (input: SaveNoteInput) => invoke<string>("save_note", { input }),
  loadNote: (id: string) => invoke<Note>("load_note", { id }),
  listNotes: () => invoke<NoteSummary[]>("list_notes"),
  deleteNote: (id: string) => invoke<void>("delete_note", { id }),
};
