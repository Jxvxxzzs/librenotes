use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use tauri::Manager;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SaveNoteInput {
    pub id: Option<String>,
    pub title: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct NoteSummary {
    pub id: String,
    pub title: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Note {
    pub id: String,
    pub title: String,
    pub content: String,
    pub updated_at: String,
}

pub struct NotesDir(pub PathBuf);

#[tauri::command]
fn save_note(state: tauri::State<'_, NotesDir>, input: SaveNoteInput) -> Result<String, String> {
    let dir = &state.0;
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;

    let id = input.id.unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
    let path = dir.join(format!("{}.json", id));

    let note = Note {
        id: id.clone(),
        title: input.title,
        content: input.content,
        updated_at: chrono::Utc::now().to_rfc3339(),
    };

    let json = serde_json::to_string_pretty(&note).map_err(|e| e.to_string())?;
    fs::write(&path, json).map_err(|e| e.to_string())?;

    Ok(id)
}

#[tauri::command]
fn load_note(state: tauri::State<'_, NotesDir>, id: String) -> Result<Note, String> {
    let path = state.0.join(format!("{}.json", id));
    let content = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let note: Note = serde_json::from_str(&content).map_err(|e| e.to_string())?;
    Ok(note)
}

#[tauri::command]
fn list_notes(state: tauri::State<'_, NotesDir>) -> Result<Vec<NoteSummary>, String> {
    let dir = &state.0;
    if !dir.exists() {
        return Ok(vec![]);
    }

    let mut notes: Vec<NoteSummary> = vec![];
    for entry in fs::read_dir(dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        if path.extension().map_or(false, |e| e == "json") {
            let content = fs::read_to_string(&path).map_err(|e| e.to_string())?;
            let note: Note = serde_json::from_str(&content).map_err(|e| e.to_string())?;
            notes.push(NoteSummary {
                id: note.id,
                title: note.title,
                updated_at: note.updated_at,
            });
        }
    }

    notes.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
    Ok(notes)
}

#[tauri::command]
fn delete_note(state: tauri::State<'_, NotesDir>, id: String) -> Result<(), String> {
    let path = state.0.join(format!("{}.json", id));
    fs::remove_file(&path).map_err(|e| e.to_string())?;
    Ok(())
}

// Si algo entra en pánico en el arranque, lo dejamos registrado en logcat
// (visible con `adb logcat` y en el smoke test de CI) y en un archivo local.
fn install_panic_hook() {
  std::panic::set_hook(Box::new(|info| {
    let msg = format!(
      "LIBRENOTES-PANIC: {info}\nubicación: {}\n",
      info
        .location()
        .map(|l| format!("{}:{}", l.file(), l.line()))
        .unwrap_or_else(|| "desconocida".into())
    );
    // stdout/stderr llegan a logcat en Android
    println!("{msg}");
    eprintln!("{msg}");
    let _ = std::fs::write("librenotes-panic.log", &msg);
  }));
}

// Punto de entrada compartido: escritorio llama run() desde main.rs y
// Android lo llama vía mobile_entry_point (JNI).
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  install_panic_hook();

  tauri::Builder::default()
    .setup(|app| {
      // Directorio de notas: app_data_dir funciona en Windows y Android.
      // Sin expect(): si fallara, usamos un fallback para no tumbar la app.
      let dir = app
        .path()
        .app_data_dir()
        .ok()
        .map(|p| p.join("notes"))
        .unwrap_or_else(|| std::env::temp_dir().join("librenotes-notes"));
      app.manage(NotesDir(dir));
      Ok(())
    })
    .invoke_handler(tauri::generate_handler![
      save_note,
      load_note,
      list_notes,
      delete_note,
    ])
    .run(tauri::generate_context!())
    .expect("error al ejecutar la aplicación");
}
