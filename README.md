<div align="center">

<h1>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="logo_dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="logo_light.svg">
  <img alt="Helix" height="128" src="logo_light.svg">
</picture>
</h1>

[![Build status](https://github.com/helix-editor/helix/actions/workflows/build.yml/badge.svg)](https://github.com/helix-editor/helix/actions)
[![GitHub Release](https://img.shields.io/github/v/release/helix-editor/helix)](https://github.com/helix-editor/helix/releases/latest)
[![Documentation](https://shields.io/badge/-documentation-452859)](https://docs.helix-editor.com/)
[![GitHub contributors](https://img.shields.io/github/contributors/helix-editor/helix)](https://github.com/helix-editor/helix/graphs/contributors)
[![Matrix Space](https://img.shields.io/matrix/helix-community:matrix.org)](https://matrix.to/#/#helix-community:matrix.org)

</div>

![Screenshot](./screenshot.png)

A [Kakoune](https://github.com/mawww/kakoune) / [Neovim](https://github.com/neovim/neovim) inspired editor, written in Rust.

The editing model is very heavily based on Kakoune; during development I found
myself agreeing with most of Kakoune's design decisions.

For more information, see the [website](https://helix-editor.com) or
[documentation](https://docs.helix-editor.com/).

All shortcuts/keymaps can be found [in the documentation on the website](https://docs.helix-editor.com/keymap.html).

[Troubleshooting](https://github.com/helix-editor/helix/wiki/Troubleshooting)

# Features

- Vim-like modal editing
- Multiple selections
- Built-in language server support
- Smart, incremental syntax highlighting and code editing via tree-sitter

Although it's primarily a terminal-based editor, I am interested in exploring
a custom renderer (similar to Emacs) using wgpu.

Note: Only certain languages have indentation definitions at the moment. Check
`runtime/queries/<lang>/` for `indents.scm`.

# Fork additions

This is my personal fork of helix adding to the base codebase the things I personally need and use, along with my
preferred defaults.

Click any feature below to expand its documentation.

<details>
<summary><strong>LSP status picker</strong> — view and restart language servers (<code>:lsp-info</code>)</summary>

<br>

Run `:lsp-info` to open a picker showing all language servers for the current file — their status (initializing, running, stopped, failed), root path, PID, and the last error if it crashed. Pressing Enter on a server restarts it.

When a language server crashes or fails to start, you hear about it right away instead of finding out when hover stops working:

- A box in the bottom right shows the last lines the server wrote to stderr. That's usually where the server explains itself, and often how to fix it (rustup, for example, tells you which toolchain or component to install). It stays up while you keep editing until you press Esc in normal mode, and goes away by itself once the server is working again. It only shows once per distinct failure, so a server that dies on every file open won't keep interrupting.
- The `lsp-health` statusline element shows `● <server> failed` in red until the server comes back up, or you `:lsp-restart` or `:lsp-stop` it.

</details>

<details>
<summary><strong>Docked file explorer</strong> — sidebar file tree with vim-style navigation (<code>&lt;space&gt;e</code> / <code>&lt;space&gt;E</code>)</summary>

<br>

A sidebar file explorer with vim-style navigation. Press `<space>e` to reveal the current file in the explorer, or `<space>E` to open/focus it at the workspace root.

Inside the explorer:
- `j`/`k` — move up/down
- `<ret>` — open file
- `r` — rename
- `a` — new file or folder
- `d` — delete
- `]` — change root to current folder
- `[` — go to previous root
- `?` — toggle help

Configure in `~/.config/helix/config.toml`:

```toml
[editor.explorer]
position = "left"   # or "right"
column-width = 36
```

</details>

<details>
<summary><strong>Interactive search &amp; replace</strong> — VSCode-style panel with live diff preview (<code>&lt;space&gt;Alt-/</code>)</summary>

<br>

A VSCode-style search and replace panel with a live diff preview. Press `<space>Alt-/` to open it.

```
┌─ Search & Replace — buffer ──────────────────────────────────────────────────┐
│  match-case (alt-c)   regex (alt-r)  [whole-word](alt-w)   scope: buffer (ctrl-s) │
│ ▶ Search:  foo                                                               │
│   Replace: bar                                                               │
├──────────────────────────────────────────────────────────────────────────────┤
│ ● src/main.rs:42   │ ──────────── Preview ─────────────────────────────     │
│ ● src/lib.rs:17    │ src/main.rs:42                                          │
│ ○ tests/test.rs:5  │                                                         │
│                    │ - let foo = "hello world"                               │
│                    │ + let bar = "hello world"                               │
├──────────────────────────────────────────────────────────────────────────────┤
│          <enter>:replace this  R:replace all selected  [a]ll  [n]one         │
└──────────────────────────────────────────────────────────────────────────────┘
```

**Options** (toggle from any field):
- `alt-c` — **match-case**: case-sensitive matching
- `alt-r` — **regex**: treat search as a regular expression (supports `$1`/`$2` capture group references in the replacement)
- `alt-w` — **whole-word**: only match complete words, not substrings

**Scope**: `ctrl-s` toggles between the current buffer and the entire workspace.

**Results list** (focus with `Tab`):
- `j`/`k` — move up/down
- `space` — toggle a result on/off
- `a`/`n` — select all / deselect all
- `enter` — replace only the hovered match
- `R` — replace all selected matches at once

Replacements are applied as normal transactions and can be undone with `u`.

</details>

<details>
<summary><strong>Line drag</strong> — move selected lines up/down (<code>Ctrl-k</code> / <code>Ctrl-j</code>)</summary>

<br>

Move selected lines up or down without cutting and pasting. Works with multiple cursors/selections.

| Key                           | Description              |
| ----------------------------- | ------------------------ |
| `Ctrl-k`, `Ctrl-Shift-Up`     | Move selected lines up   |
| `Ctrl-j`, `Ctrl-Shift-Down`   | Move selected lines down |

</details>

<details>
<summary><strong>GitHub permalink</strong> — copy a permalink for the cursor/selection (<code>Space+l</code>)</summary>

<br>

Press `Space+l` to generate a GitHub permalink for the current cursor position or selection and copy it to the system clipboard. The URL points to the exact commit, file, and line range.

Single-line cursor produces `#L42`; a visual selection produces `#L42-L55`.

The URL is displayed in the status bar after copying.

</details>

<details>
<summary><strong>Diff review</strong> — walk through unstaged changes file by file and approve them (<code>:diff-review</code>)</summary>

<br>

Review a batch of uncommitted changes file by file. `:diff-review` opens the first file with unstaged changes at its first change, and a `[Review] n files left` badge shows up in the statusline. Edit as usual while reviewing. Approving a file runs `git add` on it and moves to the next one, and the review ends on its own once nothing unstaged is left.

| Key / command       | Description                                                  |
| ------------------- | ------------------------------------------------------------ |
| `:diff-review`      | Start a review, or restart it from the top                   |
| `]g` / `[g`         | Next / previous change in the current file                   |
| `Space+v`           | Approve the file (saves it first if needed) and go to the next |
| `Space+i`           | Toggle the inline diff on or off                             |
| `]r` / `[r`         | Next / previous file in the review, without approving        |
| `:diff-review-stop` | Stop reviewing                                               |

The inline diff shows what each change removed right in the buffer: the old lines sit in red just above the code that replaced them, and added or changed lines get a green background. It stays editable, and the old lines update as you type, so you can rewrite a change and compare against what was there. Use `:reset-diff-change` to put a hunk back the way it was. It isn't tied to reviews; it works in any file with a diff, and stays on across files until you toggle it off. Set `inline-diff = true` under `[editor]` to start with it on. The old lines come from the same diff base the gutter uses, which is `HEAD`.

The queue is re-read from `git status` on every step, so a file that changes again after you approved it comes back for another look. Deleted and binary files can't be opened, so a read-only placeholder buffer takes their place, saying what changed and listing the review keys. Approve or skip them like any other file. Approving a renamed file stages both sides of the rename. If a file was changed on disk after you loaded it, approving refuses to save over that change.

Undo an approval with `git restore --staged <file>`; the file goes back into the queue.

</details>

<details>
<summary><strong>Global indentation settings</strong> — set a default tab width and indent style for all files</summary>

<br>

Set a global tab width and indent style that applies to all files without a language-specific override. Language config in `languages.toml` and `.editorconfig` files take precedence.

```toml
[editor]
indent-style = "spaces"   # "spaces" or "tabs"
tab-width = 4             # number of spaces per indent level
```

Priority (highest wins): `.editorconfig` → language config (`languages.toml`) → global editor config → built-in default (tabs, width 4).

</details>

<details>
<summary><strong>Auto file reload</strong> (Linux only) — reload buffers when files change on disk</summary>

<br>

Automatically reloads open buffers when their files change on disk. Reloads are instantaneous — uses inotify directory watching, so atomic saves (vim, emacs, most editors) are detected correctly. Disabled by default. When a buffer has unsaved changes, a prompt is shown before reloading.

Enable in `~/.config/helix/config.toml`:

```toml
[editor.auto-reload]
enable = true
prompt-if-modified = true  # ask before reloading buffers with unsaved changes
```

</details>

<details>
<summary><strong>Chained config commands in one keybinding</strong> — toggle/set several options with a single key</summary>

<br>

Bind a single key to a sequence of `:set` and `:toggle` commands and they all take effect. In upstream Helix, only the last command in such a sequence applied: each command read the same pre-change config snapshot and sent a full-config update over an async channel, so the last update clobbered the earlier ones.

This fork stages config changes so each command in the sequence sees the result of the ones before it, and all of them are applied.

```toml
[keys.normal]
C-space = [":toggle lsp.display-inlay-hints", ":toggle rainbow-brackets", ":toggle indent-guides.render"]
```

</details>

<details>
<summary><strong>LSP semantic tokens</strong> — language server aware highlighting on top of tree-sitter</summary>

<br>

Tree-sitter only sees syntax, so it has to guess what an identifier is from how it's written. The language server actually knows. With semantic tokens on, a closure stored in a variable is colored as a variable even when you call it, and an enum is told apart from a module.

Tokens are layered over tree-sitter highlights instead of replacing them. Only identifiers get server colors (types, functions, variables, parameters, constants and so on); keywords, strings, comments and operators stay with tree-sitter, which usually has finer scopes for them anyway. Server types map onto the regular theme scopes, so existing themes work without changes.

It's on by default. To turn it off:

```toml
[editor.lsp]
display-semantic-tokens = false
```

To turn it off for a single server, add `semantic-tokens` to that server's `except-features` in `languages.toml`.

</details>

<details>
<summary><strong>Follow links in hover docs</strong>: jump to items linked from documentation</summary>

<br>

Links in hover popups (`space k`) are underlined and can be followed. Click one with the mouse, or press `tab`/`shift-tab` to cycle through them and `enter` to follow the selected one. The mouse wheel scrolls the popup, and clicking inside it no longer closes it. Popups scrolled to the bottom also stay there now; before, the next redraw jumped back up a few lines.

For Rust, an intra-doc link like ``[`Autoconfig`](super::cli::Autoconfig)`` jumps straight to the item's source, including items in dependencies and std. rust-analyzer turns these links into docs.rs URLs before sending them, even for crates that were never published, so the URL is mapped back to a path and looked up with a workspace symbol search. Popular types are re-exported in several places, so matches whose file path lines up with the link's module path win; `HashMap` goes to `std/src/collections/hash/map.rs` rather than hashbrown. If several symbols still match, a picker opens. Links that aren't symbols, or that can't be found, open in the browser.

To read the rendered docs instead, for example the doc.rust-lang.org page for a std type, open the link in the browser with `alt-enter`, a middle-click, or a ctrl-click. Some terminals keep ctrl-click for themselves, which is why middle-click works too.

</details>

<details>
<summary><strong>Different defaults</strong> — settings that differ from upstream out of the box</summary>

<br>

- Theme is `eastwood` (falls back to `base16_default` without true color)
- Indent falls back to 4 spaces instead of tabs. Language config, `.editorconfig` and detection from the file still win, so Go keeps tabs.
- Trailing whitespace and extra final newlines are trimmed on write
- Auto-save when the terminal loses focus
- Auto-reload files changed on disk, prompting first if the buffer has unsaved edits
- Bar cursor in insert mode
- Mode indicator is colored per mode
- Git branch shown in the statusline
- Crashed or failed language servers shown in the statusline (`lsp-health`)
- `Ctrl-s` writes the buffer in normal, select and insert mode. It used to be `save_selection` in normal mode and `commit_undo_checkpoint` in insert; both are still available to rebind.
- rust-analyzer runs clippy instead of `cargo check`
- gopls sends semantic tokens

Any of these can be set back in your own config.

</details>

# Installation

[Installation documentation](https://docs.helix-editor.com/install.html).

[![Packaging status](https://repology.org/badge/vertical-allrepos/helix-editor.svg?exclude_unsupported=1)](https://repology.org/project/helix-editor/versions)

# Contributing

Contributing guidelines can be found [here](./docs/CONTRIBUTING.md).

# Getting help

Your question might already be answered on the [FAQ](https://github.com/helix-editor/helix/wiki/FAQ).

Discuss the project on the community [Matrix Space](https://matrix.to/#/#helix-community:matrix.org) (make sure to join `#helix-editor:matrix.org` if you're on a client that doesn't support Matrix Spaces yet).

# Credits

Thanks to [@jakenvac](https://github.com/jakenvac) for designing the logo!
