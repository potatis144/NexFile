<script lang="ts">
  import type { Entry } from "../ipc/api";
  import { icons } from "../state/icons.svelte";
  import { settings } from "../state/settings.svelte";

  interface Props {
    entry: Entry;
  }

  let { entry }: Props = $props();

  const PATHS: Record<string, string[]> = {
    folder: [
      "M2.5 6.5A1.5 1.5 0 0 1 4 5h4l1.6 2H16a1.5 1.5 0 0 1 1.5 1.5v6A1.5 1.5 0 0 1 16 16H4a1.5 1.5 0 0 1-1.5-1.5z",
    ],
    file: ["M5 2.5h6L15 6.5v11H5z", "M11 2.5v4h4"],
    image: [
      "M5 2.5h6L15 6.5v11H5z",
      "M11 2.5v4h4",
      "M7 13.2l2.2-2.6 1.7 2 1.5-1.7 1.6 2.3",
    ],
    video: ["M3 6.2A1.5 1.5 0 0 1 4.5 4.7h8A1.5 1.5 0 0 1 14 6.2v7.6a1.5 1.5 0 0 1-1.5 1.5h-8A1.5 1.5 0 0 1 3 13.8z", "M8 8l3.4 2L8 12z"],
    audio: ["M8 13V6l6-1.5V11", "M6.5 13.5a1.5 1.5 0 1 1-3 0 1.5 1.5 0 0 1 3 0", "M13 11a1.5 1.5 0 1 1-3 0 1.5 1.5 0 0 1 3 0"],
    archive: ["M3.5 6.5h13v9h-13z", "M3.5 6.5v-3h13v3", "M8.5 6.5v2h3v-2", "M8.5 11h3"],
    pdf: ["M5 2.5h6L15 6.5v11H5z", "M11 2.5v4h4", "M7 14.5h6", "M8.5 11.5h3"],
    doc: ["M5 2.5h6L15 6.5v11H5z", "M11 2.5v4h4", "M7.5 10h5M7.5 12.5h5M7.5 15h3"],
    sheet: ["M5 2.5h6L15 6.5v11H5z", "M11 2.5v4h4", "M7.5 9.5h5M7.5 12h5M10 9.5v6"],
    slide: ["M3 4.5h14v9H3z", "M7 16.5h6", "M10 13.5v3", "M8 7.5l3.5 1.8L8 11z"],
    app: ["M4 5h12v10H4z", "M7 8.2L5.2 10 7 11.8", "M13 8.2l1.8 1.8-1.8 1.8"],
    font: ["M5 15l4.4-10h1.2L15 15", "M6.8 11.4h6.4"],
    code: ["M7 6.8L4 10l3 3.2", "M13 6.8l3 3.2-3 3.2", "M11 5.5l-2 9"],
    text: ["M5 2.5h6L15 6.5v11H5z", "M11 2.5v4h4", "M7.5 10h5M7.5 12.5h5M7.5 15h5"],
  };

  const IMAGE = ["png", "jpg", "jpeg", "gif", "webp", "bmp", "svg", "ico", "avif", "heic"];
  const VIDEO = ["mp4", "mkv", "avi", "mov", "wmv", "webm", "m4v", "flv"];
  const AUDIO = ["mp3", "wav", "flac", "ogg", "m4a", "aac", "wma", "opus"];
  const ARCHIVE = ["zip", "7z", "rar", "tar", "gz", "bz2", "xz", "iso", "cab", "zst"];
  const DOC = ["doc", "docx", "odt", "rtf"];
  const SHEET = ["xls", "xlsx", "csv", "ods"];
  const SLIDE = ["ppt", "pptx", "odp"];
  const APP = ["exe", "msi", "bat", "cmd", "ps1", "appx", "msix"];
  const FONT = ["ttf", "otf", "woff", "woff2"];
  const CODE = [
    "js", "ts", "jsx", "tsx", "rs", "py", "go", "java", "c", "cpp", "cs", "html", "css",
    "json", "xml", "yml", "yaml", "toml", "sh", "sql", "md",
  ];
  const TEXT = ["txt", "log", "ini", "cfg", "conf", "env"];

  function categoryOf(item: Entry): string {
    if (item.isDir) return "folder";
    const ext = item.ext.toLowerCase();
    if (IMAGE.includes(ext)) return "image";
    if (VIDEO.includes(ext)) return "video";
    if (AUDIO.includes(ext)) return "audio";
    if (ARCHIVE.includes(ext)) return "archive";
    if (ext === "pdf") return "pdf";
    if (DOC.includes(ext)) return "doc";
    if (SHEET.includes(ext)) return "sheet";
    if (SLIDE.includes(ext)) return "slide";
    if (APP.includes(ext)) return "app";
    if (FONT.includes(ext)) return "font";
    if (CODE.includes(ext)) return "code";
    if (TEXT.includes(ext)) return "text";
    return "file";
  }

  const shell = $derived(settings.data.iconStyle === "shell" ? icons.get(entry) : null);
  const kind = $derived(categoryOf(entry));
</script>

{#if shell}
  <img class="glyph" src={shell} alt="" draggable="false" />
{:else}
  {@const paths = PATHS[kind] ?? PATHS.file}
  <span class="glyph line kind-{kind}">
    <svg viewBox="0 0 20 20" aria-hidden="true">
      {#each paths as path}
        <path d={path} />
      {/each}
    </svg>
  </span>
{/if}

<style>
  .glyph {
    width: 18px;
    height: 18px;
    flex: none;
    object-fit: contain;
  }

  .line {
    display: grid;
    place-items: center;
    color: var(--text-faint);
  }

  .line svg {
    width: 16px;
    height: 16px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.35;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .kind-folder {
    color: var(--accent);
  }

  .kind-image {
    color: #6ab0ff;
  }

  .kind-video {
    color: #b58cff;
  }

  .kind-audio {
    color: #ff8fc7;
  }

  .kind-archive {
    color: #ffc266;
  }

  .kind-pdf {
    color: #ff7b72;
  }

  .kind-doc,
  .kind-text {
    color: #8fb8ff;
  }

  .kind-sheet {
    color: #4ec9a5;
  }

  .kind-slide {
    color: #ffa06b;
  }

  .kind-app {
    color: #9ad1ff;
  }

  .kind-font {
    color: #d1b3ff;
  }

  .kind-code {
    color: #7ee787;
  }
</style>
