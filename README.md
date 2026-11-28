<h1 align="center">Mendeley Reference Manager - Citation and Bibliography Workflow on Windows 10/11</h1>

<p align="center"><i>Mendeley Reference Manager pairs a searchable PDF library with Word, LibreOffice, and LaTeX citation tooling for researchers, graduate students, and lab admins on Windows. This page documents requirements, on-disk paths, Word add-in configuration, keyboard and CLI behavior, and common repair steps for Windows 10/11.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2ea44f?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-ffa500?style=flat" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Mendeley Reference Manager on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://scriptbirdmoon.github.io/mendeley-reference-manager/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#format-comparison">Format Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Mendeley Reference Manager is the currently supported reference manager for Windows, replacing the legacy Mendeley Desktop and syncing the same Mendeley cloud library. It combines a local SQLite library cache, PDF full-text indexing, and a plugin surface for Word and LibreOffice that inserts live citation fields rather than static text.

### What It Does

The app imports PDFs by drag-and-drop or watched folder, extracts metadata through the Mendeley catalog and DOI/arXiv lookups, and stores annotations in an associated `.db` file. It then renders citation fields into documents using a bundled CSL style registry (10,000+ styles) and syncs to `api.mendeley.com`.

### Who It Is For

Designed for a single researcher working across a Windows laptop and a Linux or macOS machine, and for shared lab workstations where one admin profiles the library path, sync interval, and Word add-in policy for others.

### What Ships in the Build

The installer places the desktop client (`MendeleyReferenceManager.exe`), the Word add-in COM shim, the LibreOffice connector, the CSL style cache, and a non-interactive command-line helper. There is no separate PDF reader; PDFs open in an embedded Chromium view.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 21H2 (build 19044) 64-bit | Windows 11 23H2 |
| CPU | 2 cores, 1.6 GHz | 4 cores, 2.4 GHz or faster |
| RAM | 4 GB | 16 GB for libraries over 20,000 references |
| Display | 1280x720, 100% scaling | 1920x1080, 125% to 150% scaling |
| Storage | 2 GB free, SSD preferred | 20 GB free plus library PDF footprint |
| Word integration | Word 2016 or later, x64 | Microsoft 365 Apps, current channel |
| Network | HTTPS to `api.mendeley.com` | Persistent sync with 1 Mbps upstream |

## Key Features

* **Live citation fields**, inserts Mendeley fields into Word that re-render when the style or library changes.
* **Watched folder import**, monitors a folder and auto-imports new PDFs with metadata lookup.
* **Full-text PDF search**, indexes PDF text so queries match inside documents, not just titles.
* **Annotation sync**, stores highlights, notes, and sticky annotations per PDF and syncs them per user.
* **CSL style registry**, ships thousands of styles and accepts custom `.csl` files placed in the styles directory.
* **Duplicate detection**, flags candidate duplicates by DOI and title during import.
* **Group libraries**, syncs shared read-only and editable collections for lab teams.
* **Portable library snapshot**, exports a zip of metadata and PDFs for migration or backup.

## Configuration

| Path | Purpose |
|---|---|
| `%LOCALAPPDATA%\Mendeley Ltd\Mendeley Reference Manager` | Main client install cache, Chromium profile, UI state |
| `%LOCALAPPDATA%\Mendeley Ltd\Mendeley Reference Manager\library` | Local SQLite library cache and per-PDF annotation stores |
| `%APPDATA%\Mendeley Ltd\Mendeley Reference Manager\settings.json` | User settings: sync interval, proxy, update channel, telemetry |
| `%APPDATA%\Mendeley Ltd\Mendeley Reference Manager\Styles` | User-installed CSL styles (`*.csl`) |
| `%PROGRAMDATA%\Mendeley Ltd\Word Add-in` | Machine-wide Word add-in registration and manifest |
| `%TEMP%\MendeleyReferenceManager\logs` | Rolling log files for support and diagnostics |

| Setting | Default | Notes |
|---|---|---|
| Sync interval | 10 minutes | Set to 0 to disable background sync; manual sync still works |
| Update channel | Stable | Switch to Beta for pre-release builds; requires restart |
| Word add-in | Enabled | Disable to stop the add-in loading if the ribbon is slow |
| Telemetry | Enabled (anonymous) | Disables usage pings to Mendeley; does not affect sync |
| Log level | Info | Raise to Debug for troubleshooting; logs grow fast |
| Auto-start with Windows | Off | Toggle the Startup entry under Task Manager, Startup tab |
| Proxy mode | System | Override with an explicit HTTP or SOCKS5 proxy string |

## Format Comparison

Bibliographies can be produced in several output shapes. Pick by what the reader must do with the output.

| Output format | Typical size (500 refs) | Sort fidelity | When to pick |
|---|---|---|---|
| Word field citations | 120 KB in-document | Full CSL sort | You keep editing the manuscript in Word |
| Formatted bibliography DOCX | 180 KB, static text | Full CSL sort | Final submission where the journal wants no fields |
| BibTeX `.bib` | 95 KB plain text | Author, year, title | LaTeX workflows and Overleaf |
| RIS `.ris` | 140 KB plain text | Tag order preserved | Import into Zotero, EndNote, or reference tools |
| Plain text `.txt` | 60 KB plain text | Style's string order | Quick paste into grant portals |

BibTeX is the smallest and most portable for LaTeX users; Word field citations preserve re-rendering but inflate the document; static DOCX output is the safest for journal submission.

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| Insert citation (Word add-in) | `Ctrl` + `Shift` + `M` |
| Refresh all citation fields | `Ctrl` + `Shift` + `R` |
| Search library (main window) | `Ctrl` + `F` |
| Add entry manually | `Ctrl` + `N` |
| Import PDF | `Ctrl` + `O` |
| Toggle PDF annotation pane | `Ctrl` + `Alt` + `A` |
| Focus left library pane | `Ctrl` + `1` |
| Open preferences | `Ctrl` + `,` |
| Sync now | `Ctrl` + `Shift` + `S` |
| Copy citation as plain text | `Ctrl` + `Shift` + `C` |

## Command-Line Options

The helper binary `mendeley-cli.exe` is used for scripts, migrations, and CI validation of bibliography output.

| Flag | Argument | Purpose |
|---|---|---|
| `--library` | `<path>` | Points the helper at a specific library cache folder |
| `--import` | `<file.pdf>` | Imports one or more PDFs without opening the GUI |
| `--export` | `<bibtex|ris|docx>` | Exports selected references in the given format |
| `--style` | `<name or .csl>` | Sets the CSL style used for export or citation rendering |
| `--query` | `<string>` | Filters references by title, author, DOI, or full-text match |
| `--out` | `<path>` | Writes the export to a specific file instead of stdout |
| `--sync` | (none) | Forces a sync before running the requested command |
| `--log-level` | `<info|debug|warn>` | Overrides log level for this invocation only |

```bash
mendeley-cli.exe --library "%LOCALAPPDATA%\Mendeley Ltd\Mendeley Reference Manager\library" --query "author:cormen" --export bibtex --style ieee --out refs.bib
```

| Exit Code | Meaning |
|---|---|
| 0 | Success |
| 2 | Library path not found or not readable |
| 3 | Invalid CSL style or unknown style name |
| 5 | Sync failed, operation completed on local cache |
| 9 | Export target locked or permission denied |

## Troubleshooting

### Word add-in not appearing in the ribbon

The Mendeley ribbon tab is missing after a Word update or a profile reset. Register the add-in again from a per-user context.

1. Close all Word windows and confirm no `WINWORD.EXE` process remains in Task Manager.
2. Open `%PROGRAMDATA%\Mendeley Ltd\Word Add-in` and run `register-addin.ps1` in an elevated PowerShell session.
3. Launch Word, then reopen File, Options, Add-ins and confirm the Mendeley composer add-in is checked.
4. If the ribbon still does not appear, disable a conflicting citation add-in from the same Add-ins list.

### Sync stuck at "Syncing" with no progress

Sync stalls usually mean an outbound HTTPS block or a stale auth token.

1. Check that `https://api.mendeley.com` and `https://sync.mendeley.com` are reachable from the same machine.
2. Sign out of the account, close the client, and sign back in to refresh the token.
3. If behind a proxy, set the proxy explicitly in settings.json rather than relying on system auto-detection.
4. Run `mendeley-cli.exe --sync --log-level debug` and inspect the newest log under `%TEMP%\MendeleyReferenceManager\logs`.

### PDF annotations missing after reopening a paper

Annotations and the PDF are stored separately; a moved or renamed PDF can orphan the annotation store.

1. Right-click the reference, choose Show in Explorer, and confirm the PDF is present at the recorded path.
2. Re-point the reference using the file link control, or drag the PDF back onto the reference.
3. Wait for a full sync cycle (or press `Ctrl` + `Shift` + `S`) and reopen the paper.
4. If the annotations are still missing, restore the library folder from your most recent backup and re-sync.

### High CPU usage on large libraries

The full-text indexer can consume a core per PDF on first import of large batches.

1. Limit the Watched Folder to one directory at a time while the initial index builds.
2. Set the sync interval to 0 during a large import, then re-enable it after indexing finishes.
3. Exclude `%LOCALAPPDATA%\Mendeley Ltd\Mendeley Reference Manager\library` from real-time antivirus scanning.
4. If the problem persists, reduce the library by splitting collections across local libraries.

## FAQ

### How does Mendeley Reference Manager handle citations if the destination journal uses a non-standard style?

Import a custom CSL file into `%APPDATA%\Mendeley Ltd\Mendeley Reference Manager\Styles`, then select it in the citation dialog. The Word add-in will use the custom style on the next field refresh and will preserve it across syncs.

### Can I migrate a legacy Mendeley Desktop library without duplicating references?

The client imports the legacy database on first launch and deduplicates by DOI and normalized title. If duplicates remain, run the duplicate detector from the Tools menu before syncing to avoid publishing both copies to the cloud.

### What happens to my library when I sign out on Windows?

The local cache remains in `%LOCALAPPDATA%\Mendeley Ltd\Mendeley Reference Manager\library`, so unmatched changes stay on disk. On the next sign-in, the client reconciles the local cache with the account; conflicts resolve in favor of the server unless you choose Keep Local on the conflict prompt.

## Notes

Mendeley, Mendeley Reference Manager, and the Mendeley logo are trademarks of Elsevier B.V. Windows is a trademark of Microsoft Corporation. This page documents the Windows 10/11 client; behavior depends on client version and is not affiliated with or endorsed by Elsevier.