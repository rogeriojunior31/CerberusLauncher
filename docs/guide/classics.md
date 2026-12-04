# Classics

Play the ROMs and disc images in your folders through [RetroArch](https://www.retroarch.com), with achievements from RetroAchievements.

## Add your games

1. Go to **Settings → Library and ROMs** and add the folders where you keep ROMs and disc images.
2. Open **Library → Classics**. Each game shows its console, its box art from libretro-thumbnails, and a **Has a recomp** badge when a native PC version exists.

A classic's page shows play time, last played, console, region and the game's files.

Disc images say which console they're from: Cerberus reads it from the disc itself (PlayStation, PlayStation 2 and PSP by their `SYSTEM.CNF` or `PSP_GAME`, GameCube and Wii by the disc header, Xbox and Xbox 360 by the disc layout, `.cue` files through their `.bin`), or from the folder's name ("PlayStation 2", "Xbox 360", "Dreamcast", "PC Engine"...) when the disc doesn't say.

Games kept as folders are found by their program: PlayStation 3 (`PS3_GAME/USRDIR/EBOOT.BIN`), PlayStation 4 and PS Vita (`eboot.bin` with `sce_sys/param.sfo`). Their name comes from the game's own `PARAM.SFO`; updates, patches and DLC aren't listed as games. Arcade games are MAME/FinalBurn Neo sets (`sf2.zip`) in a folder named "arcade", "mame" or "fbneo"; BIOS sets like `neogeo.zip` aren't listed.

## RetroArch

Go to **Settings → Emulation**:

- **Install** downloads the official RetroArch build from the libretro website, about 200 MB, into a folder of Cerberus's own.
- **Use mine** points Cerberus to a RetroArch you already have.

### Cores

Each console uses one RetroArch core, downloaded from the libretro website when you click its chip on the RetroArch card, or all at once with **Install all**:

| Consoles | Core |
|---|---|
| NES | fceumm |
| Super Nintendo | snes9x |
| Nintendo 64 | mupen64plus_next |
| Game Boy, Game Boy Color | gambatte |
| Game Boy Advance | mgba |
| Mega Drive, Master System, Game Gear | genesis_plus_gx |
| PlayStation | pcsx_rearmed |
| PSP | ppsspp |
| GameCube, Wii | dolphin |
| PlayStation 2 | pcsx2 |
| Nintendo DS | melondsds |
| 32X | picodrive |
| PC Engine | mednafen_pce_fast |
| Dreamcast | flycast |
| Saturn | yabause |
| Arcade | fbneo |

### BIOS

The BIOS is the console's built-in program. **Cerberus never downloads BIOS files.** Point it to the folder where you keep yours with **Add BIOS from a folder**.

- **PlayStation 2** needs the BIOS from your own console. These are 4 MB files like `SCPH-70012.bin`.
- **PlayStation** runs without one, but is more compatible with it. It's a 512 KB file like `scph5501.bin`.

## Standalone emulators

Besides RetroArch, each console's page in **Settings → Emulation** offers the standalone emulators that play it, each installed from its own project's official release (the ones on GitHub come with their SHA-256 checked) into Cerberus's folder:

| Emulator | Plays |
|---|---|
| DuckStation | PlayStation |
| PCSX2 | PlayStation 2 |
| RPCS3 | PlayStation 3 |
| shadPS4 | PlayStation 4 |
| PPSSPP | PSP |
| Vita3K | PS Vita |
| Dolphin | GameCube and Wii |
| Cemu | Wii U |
| xemu | Xbox |
| Xenia Canary | Xbox 360 |
| mGBA | Game Boy, Game Boy Color, Game Boy Advance |
| melonDS | Nintendo DS |
| Azahar | Nintendo 3DS |
| RMG, gopher64 | Nintendo 64 |
| Snes9x | Super Nintendo |
| Mesen | NES, Super Nintendo, Game Boy, Master System, Game Gear, PC Engine |
| ares | NES to Nintendo 64, Mega Drive, 32X, Sega CD, Master System, Game Gear, PC Engine |
| Flycast | Dreamcast |
| MAME | Arcade |

- **Install** downloads it; **I have it** uses the one already on your PC (Cerberus also finds them in the usual install folders on its own). **Open** starts the emulator by itself, to set its controls, video or BIOS folder. **Remove** deletes the copy Cerberus installed.
- They never come with BIOS or firmware: those come from your own console. An emulator that needs them says so on its card: **Add BIOS** copies your BIOS files from a folder into the emulator's own BIOS folder (DuckStation: 512 KB PlayStation files; PCSX2: 4 MB PlayStation 2 files and their NVM/MEC), and **Install firmware** has RPCS3 install your `PS3UPDAT.PUP`, or Vita3K your `PSVUPDAT.PUP`. Sega CD and PC Engine CD games need your console's BIOS in ares or the RetroArch core; Cerberus doesn't copy it for them yet.
- **Your consoles**, at the top of the page, shows each disc console with who opens it and whether it's ready (green), missing a BIOS or a RetroArch core (yellow), or without an emulator (grey). It also picks, per console, RetroArch or an installed emulator. By default, RetroArch opens what it has a core installed for; otherwise an emulator you already have opens it. PlayStation 3, PlayStation 4, PS Vita, Wii U, 3DS, Xbox, Xbox 360 and Sega CD need their emulator.
- **Another emulator:** any program you already use can open a console's games. Pick it on the console's page and say how it takes the game, with `{rom}` where the game's path goes (by default `"{rom}"`). Play time and history count as with the others.
- **Use the emulators' folders** (on by default): the game folders your emulators already list (RetroArch's file browser folder and playlists, DuckStation's and PCSX2's game list, Dolphin's ISO folders, PPSSPP's last folder, Cemu's game paths, RPCS3's games, Flycast's content folders, Azahar's game folders, RMG's ROM folder, shadPS4's game folders and the games installed in Vita3K) join your classics. Cerberus only reads them.
- Play time is counted the same way, and after each game the emulator's saves are backed up (Settings → Saves can put one back). melonDS, ares and mGBA keep saves beside each game unless their settings name a folder: the copies Cerberus installs are set up that way; for your own copy, choose a saves folder in it. xemu's saves aren't backed up yet.

## Multi-disc games

Files named like `Game (Disc 1)`, `Game (Disc 2)` in the same folder show up as **one game**. If you have your own `.m3u` list, Cerberus uses it.

For PlayStation and GameCube, Cerberus writes a disc list in its own folder (never in your ROM folder) and opens RetroArch with it. When the game asks for the next disc, swap it in RetroArch's menu (**F1 → Disc Control**).

## Play the original of a recomp

Recomp pages show **Original in RetroArch** when your copy of the original game is in your ROM folders, so you can compare.

## RetroAchievements

1. Go to **Settings → RetroAchievements** and connect with your username and your **Web API key**. You'll find the key on retroachievements.org, under Settings → Keys. It stays on this PC.
2. To earn achievements while you play, go to **Settings → Emulation → Achievements in RetroArch** and type your password once.

Cerberus trades your password for an access token on the RetroAchievements website and saves **only the token** in RetroArch's settings. The password is never stored. RetroArch's settings file is backed up before it's changed.

The same token signs in **DuckStation**, **PCSX2**, **Dolphin** and **Flycast** when a game opens through them (another account you chose in the emulator is left alone).

**Only Cerberus shows the achievement.** While a classic runs through Cerberus, the emulator's own achievement pop-ups and sounds are turned off (RetroArch, DuckStation, PCSX2 and Dolphin) and Cerberus reads its log instead: the moment one unlocks, Cerberus's own notice appears over the game, with the achievement's picture and description, a special one for rare achievements and for the last one of the game, and it goes into the game's history. RetroAchievements' own warnings (like "Unsupported Core") aren't shown as achievements.

When the game closes, the emulator's settings go back to exactly what you had; if Cerberus closed before the game (or the PC turned off), they go back the next time Cerberus opens. Opening the emulator by itself, everything is as you set it.

- **Dolphin:** its on-screen messages (where its unlock pop-up shows) and sound are turned off for that run only, through its command line, so no file of yours changes.
- **PPSSPP:** it has no setting to hide its unlock pop-up (only where it shows), so it still appears; its sound is turned off and Cerberus's notice shows too. Sign in to RetroAchievements in PPSSPP once (it keeps its token apart).
- RPCS3 and Cemu use their consoles' trophies, not RetroAchievements. The other standalone emulators (mGBA, melonDS, Azahar, RMG, gopher64, Snes9x, Mesen, ares, MAME, shadPS4, Vita3K, Xenia, xemu) don't support RetroAchievements: play those consoles through RetroArch to earn them.

## See also

- [Easy Setup](easy-setup.md)
- [Settings](settings.md#emulation)
