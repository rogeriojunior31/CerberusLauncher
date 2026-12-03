# Recomp catalog

Where the list of recomps comes from, its format, and how it's kept up to date.

## Two lists

| List | Where | Notes |
|---|---|---|
| **Cerberus's own catalog** | `src-tauri/catalog/recomps.json` in this repository | Curated by hand, 129 games. Built into the app and fetched again from `main` every 6 hours |
| **recomplauncher.com** | `https://recomplauncher.com/pc-catalog.json` | The public list RecompLauncher uses, almost 1,900 entries. On by default; the player can turn it off in **Settings → Catalog and sources** |

Both are merged, together with any [catalog sources](catalog-sources.md) the player added. Because the own catalog is read from `main`, a merged change reaches every player without a new release.

## Entry format

An entry in `recomps.json`:

```json
{
  "id": "zelda64recomp",
  "title": "majoras-mask",
  "name": "Zelda 64: Recompiled",
  "game": "The Legend of Zelda: Majora's Mask",
  "console": "Nintendo 64",
  "origin": "n64",
  "repo": "Zelda64Recomp/Zelda64Recomp",
  "icon": "https://.../512.png",
  "cover": "https://.../boxart.png",
  "hero": "https://.../snap.png",
  "about": "One sentence about the project.",
  "adds": "What this version brings",
  "needs": "Sua ROM de Majora's Mask (Nintendo 64).",
  "saves": ["{local}/Zelda64Recompiled/saves"],
  "tag": "v1.2.2",
  "released": "2025-08-27",
  "systems": ["windows", "linux", "macos"],
  "assets": { "windows": "Zelda64Recompiled-*-Windows.zip" },
  "files": { "windows": { "name": "Zelda64Recompiled-v1.2.2-Windows.zip", "sha256": "d02b95f1..." } },
  "size_text": "28 MB",
  "stars": 7744
}
```

| Field | Meaning | Filled by |
|---|---|---|
| `id` | Unique id; the installed game becomes `recomp:<id>` | Hand |
| `title` | The same for every version of one game, so they're grouped | Hand |
| `name`, `game`, `console`, `origin` | Recomp name, original game, console name, console code (`n64`, `x360`, `ps2`...) | Hand |
| `repo` | `owner/project` on GitHub, GitLab or a Forgejo server | Hand |
| `icon`, `cover`, `hero` | Icon, 2:3 cover, wide background. Direct, public links | Hand |
| `about`, `adds`, `needs` | One sentence each: the project, what it adds, what the player must own | Hand |
| `saves` | Save locations as templates: `{install}/...`, `{data}/...` (`{install}/recompdata`), `{local}/...` (`%LOCALAPPDATA%`), `{appdata}/...` (`%APPDATA%`). Only when the path was checked in the project's source or README; otherwise leave it empty | Hand |
| `start` | The program to start, when the release has several | Hand |
| `kind` | How the release ships: an archive (default), `installer` or `single-exe` | Hand |
| `handoff`, `copy_accepts`, `copy_contains` | How the player's copy is handed over, and what it must be (file, folder, folder or ISO) and contain | Hand |
| `player_note` | What the player should know before the first start | Hand |
| `tag`, `released`, `systems`, `assets`, `files`, `size_text`, `stars` | Latest release, its file per system with SHA-256, size and stars | `catalog-builder` |

Texts in the own catalog are written in Brazilian Portuguese. The app shows `needs` and tags in English to English-speaking players, translating known patterns such as "Sua cópia de …" → "Your own copy of …".

## Keeping it up to date

`tools/catalog-builder` maintains the file, and a person reviews every change:

```sh
GITHUB_TOKEN=... cargo run -p catalog-builder -- update     # refresh what GitHub knows
GITHUB_TOKEN=... cargo run -p catalog-builder -- discover   # look for new projects
```

- **`update`** refreshes only what comes from the host: version, files and checksums, name pattern, size, stars and systems. It never changes fields written by hand.
- **`discover`** searches GitHub for recomp projects and writes them to `src-tauri/catalog/candidates.json`. It never adds anything to the catalog by itself. It skips a repository that is already in `recomps.json` or in [`rejected.json`](#rejecting-a-candidate), so a reviewed project does not come back the next day. It overwrites `candidates.json`; it does not change `rejected.json`.
- The **Catálogo** GitHub Action runs both every day at 12:00 UTC (or by hand) and opens a pull request with the results.

A `GITHUB_TOKEN` raises GitHub's limit from 60 to 5,000 requests per hour.

## Accepting a candidate

A candidate qualifies when the release is the actual recomp or port of one specific game, and the player runs it with a copy they already own. The repository must not ship the game itself. Generic tools, compilers, libraries, runtimes, stores and launchers do not qualify: reject them (below) instead of adding them to the catalog.

A real game whose detected file is the wrong one (not the Windows build the player runs, or not a build at all) stays in `candidates.json`. That is on hold, not a rejection, so `discover` keeps showing it until a usable build appears.

1. Copy the entry from `candidates.json` into `recomps.json` and remove it from `candidates.json`.
2. Fill in the hand-written fields above. Check the Windows file really is the program the player runs. Set `saves` only after checking the path in the project's source or README; a wrong path means no backups, so leave it empty when it is not verified.
3. Open a pull request.

## Rejecting a candidate

When a candidate was reviewed and does not qualify, add it to `src-tauri/catalog/rejected.json` and remove it from `candidates.json`. `discover` then skips that repository. An entry:

```json
{
  "repo": "N64Recomp/N64Recomp",
  "reason": "Ferramenta de recompilação, não um recomp de um jogo específico.",
  "date": "2026-12-03"
}
```

| Field | Meaning |
|---|---|
| `repo` | `owner/project`. Matched without regard to letter case |
| `reason` | A short note of why it was rejected |
| `date` | The day of the review, `YYYY-MM-DD` |

To look at one again, delete its line. The next `discover` can list it.

Requests come in through the **Request a recomp** button, which opens the `pedir-recomp` issue form.

## See also

- [Catalog sources](catalog-sources.md)
- [Recomps](../guide/recomps.md)
