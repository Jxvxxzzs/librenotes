<script lang="ts">
  import NoteEditor from "../lib/components/NoteEditor.svelte";
  import { store } from "#lib/state";
</script>

<NoteEditor note={store.currentNote} />
