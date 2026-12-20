export interface Note {
  id: string;
  title: string;
  content: string;
  updated_at: string;
}

export interface NoteSummary {
  id: string;
  title: string;
  updated_at: string;
}

export interface SaveNoteInput {
  id?: string;
  title: string;
  content: string;
}
