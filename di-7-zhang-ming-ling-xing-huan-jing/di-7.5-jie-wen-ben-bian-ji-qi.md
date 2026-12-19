# 7.5 Text Editors

Text editors are tools for creating, viewing, and modifying plain-text files in UNIX-like systems. Whether editing the **/etc/rc.conf** file, writing scripts, or viewing logs, a text editor is needed.

By editing paradigm, text editors fall into two broad categories: **modal editors** (modal editor) and **modeless editors** (modeless editor).

The typical representative of modal editors is vi/Vim; its core feature is that it divides editing operations into multiple modes (such as normal mode, insert mode, command mode, etc.), where the same key has different meanings in different modes; for example, pressing `i` in normal mode enters insert mode, while pressing `i` in insert mode inputs the character `i`.

The typical representatives of modeless editors are ee and Emacs, whose key operations have the same meaning in all states, and you usually input text directly. The design of modal editing originated from the visual mode (the “visual mode,” added gradually between 1977 and 1978) in the ex editor that Bill Joy began developing in 1976; this mode became the standalone `vi` command in the ex 2.0 version of 1979. Its design motivation was to enable efficient editing on the limited keyboard of the ADM-3A terminal through mode switching, allowing editing commands to be executed without pressing control keys simultaneously.

This section introduces in turn several common text editors in FreeBSD, covering built-in basic tools, classic editors, modern enhanced versions, and graphical choices:

| Editor | How to obtain | Brief characteristics |
| ------ | ------------- | --------------------- |
| ee | Base system | Extremely simple, with a Notepad-like operation, pressing ESC enters menu operations |
| vi | Base system | A classic modal (multi-mode) editor; the BSD-native Nvi, lightweight but with many commands |
| Vim | Ports | An enhanced vi with modern features such as syntax highlighting, plugins, and macros |
| NeoVim | Ports | A modern refactored Vim, with Lua configuration, asynchronous plugins, and the LazyVim distribution |
| Emacs | Ports | Highly extensible, almost an “operating system,” configured in Lisp |
| microsoft-edit | Ports | Open source from Microsoft, supporting Chinese, mouse operation, and a friendly interface |

CLI editors need no graphical interface; they can be used in SSH remote connections and on plain-text consoles, have low resource usage, and are suitable for server environments and remote-management scenarios. GUI editors provide a visual interface and mouse support, and are more suitable for everyday development and document-editing work in a desktop environment.

> **Note**
>
> This section introduces only the basic usage of the common text editors in FreeBSD, without covering in-depth configuration; readers who need it should consult the relevant materials themselves.

## The ee Editor

`ee` is the editor built into the FreeBSD base system and supports editing Chinese text.

`ee` is more direct in use than [nano](https://www.redhat.com/zh/blog/getting-started-nano) (a GNU editor), as its name, “easy editor,” reveals its design goal. `ee` is always in the text-insertion mode, unless a prompt or menu appears at the bottom.

Open the `a.txt` file with the ee editor:

```sh
# ee a.txt
```

You can edit directly; the usage is similar to `nano` or the Windows Notepad.

Press the **ESC key** to bring up a menu, where you can perform operations such as saving and exiting. Press **Enter** twice to save.

## The vi Editor

FreeBSD also has a built-in editor `vi`. FreeBSD's `vi` is actually nex/nvi, a reimplementation of 4BSD ex/vi aimed at strict compatibility with the original 4BSD ex/vi.

Unlike most Linux distributions that link `vi` to `vim`, BSD systems provide the native `nvi`, whose usage is rather complex but powerful.

`ex`, `vi`, and `view` are different interfaces to the same program, and can be switched between within an editing session. `view` is equivalent to `vi -R` (read-only mode). nvi closely conforms to the vi-editor specification of the POSIX 1003.2 standard.

### Basic vi Usage

When you open `vi`, you are by default in **command mode**, in which entering `i` enters **insert mode** (text mode), allowing you to edit text. Note: in insert mode, the **backspace key** may not work (it behaves like the Insert key), and you need to use the **Delete key** to delete characters.

> **Tip**
>
> The `view` command is equivalent to using vi's -R (read-only) option.

Empty lines are displayed as `~`.

After editing, press the **ESC key** to return to command mode.

In command mode, enter `:` to enter the bottom-line command mode; common commands include:

| Command | Description |
| ------- | ----------- |
| `:q` | Quit (fails if the file has been modified) |
| `:q!` | Force quit, without saving modifications |
| `:w` | Save the file |
| `:wq` or `ZZ` | Save and quit |
| `:wq!` | Force save and quit |
| `:/keyword` or `/keyword` | Search for a keyword (press n for the next) |

**Example**:

```vim
ABC
~
~
~
~
:wq
```

## Vim (An Enhanced vi)

Vim (vi IMproved) is an enhanced version of vi, providing modern features such as syntax highlighting, plugin support, and multiple windows. Bram Moolenaar began developing Vim in 1988 and first publicly released it in 1991, based on vi's operating model while greatly expanding its features. Vim adopts modal editing: in normal mode, key presses execute commands; in insert mode, text is input; in visual mode, text is selected; and in command-line mode, Ex commands are executed.

The Vim in FreeBSD Ports is compiled as the console version by default; for GUI support (gvim), install the GTK or Motif variant of the Port **editors/vim**; Vim may consume a large amount of memory when handling very large files.

### Installing Vim

Install with pkg:

```sh
# pkg install vim
```

Or build with Ports:

```sh
# cd /usr/ports/editors/vim
# make install clean
```

### Configuring Vim

After installation, you can use the `vim` command in place of `vi`, with friendlier configuration. The basic configuration goes in the **~/.vimrc** file.

Temporarily enable line numbers:

```vim
:set number          " show absolute line numbers (abbreviated :set nu)
:set relativenumber  " show relative line numbers (abbreviated :set rnu)
:set nonumber        " disable absolute line numbers
:set norelativenumber " disable relative line numbers
```

To enable line numbers permanently, edit the user configuration file **~/.vimrc** (create it if it does not exist):

```vim
set number              " or set nu
" set relativenumber    " optional: enable relative line numbers
```

## NeoVim (A Modern Improved vi)

NeoVim is a refactored fork of Vim, more modular, supporting Lua scripting, with a more active plugin ecosystem and better performance. Thiago de Arruda initiated NeoVim in 2014, aiming to address Vim's technical debt and introduce modern extension mechanisms. Its core improvements include: a built-in LSP client (the Language Server Protocol, which needs to be used with a third-party language server), a Lua-based configuration and plugin system, an asynchronous I/O architecture, and a GUI/editor integration interface provided through msgpack-rpc.

### Installing NeoVim

- Install with pkg:

```sh
# pkg install neovim
```

- Or build with Ports:

```sh
# cd /usr/ports/editors/neovim
# make install clean
```

### Basic NeoVim Configuration

NeoVim's configuration file is at **~/.config/nvim/init.lua** (Lua is recommended).

The commands to temporarily enable line numbers are the same as for Vim; to enable them permanently, edit the **~/.config/nvim/init.lua** file (create it if it does not exist):

```lua
vim.opt.number = true          -- show absolute line numbers
vim.opt.relativenumber = true  -- show relative line numbers (recommended to use together with number, forming a hybrid mode)
```

### An Overview of the LazyVim Editor

LazyVim is a ready-to-use NeoVim configuration distribution based on the lazy.nvim plugin manager, integrating IDE features such as code completion, LSP, a file explorer, and Git integration; it is very suitable for users who want to quickly obtain a powerful editing experience.

#### Installing LazyVim

A fresh configuration is recommended:

```sh
# back up the old configuration (if it exists)
$ mv ~/.config/nvim{,.bak} 2>/dev/null || true
$ mv ~/.local/share/nvim{,.bak} 2>/dev/null || true
$ mv ~/.local/state/nvim{,.bak} 2>/dev/null || true
$ mv ~/.cache/nvim{,.bak} 2>/dev/null || true

# clone the Starter template
$ git clone https://github.com/LazyVim/starter ~/.config/nvim

# remove the git history
$ rm -rf ~/.config/nvim/.git

# start (a large number of plugins are downloaded automatically on first launch)
$ nvim
```

After starting, press the space key to open LazyVim's shortcut-key menu, which is fairly intuitive.

NeoVim and Vim share most commands, and the above `:q :q! :wq :wq! :/` all apply equally in LazyVim.

![NeoVim Main Interface](../.gitbook/assets/neovim-interface.png)

## The Emacs Editor

Emacs is a text editor with a long history and extremely powerful features, known for its “extensibility” (almost all features can be extended through Emacs Lisp). The first EMACS was written by David A. Moon and Guy L. Steele Jr. in 1976 at the MIT AI Laboratory and was a set of macro packages for the TECO editor. Steele Jr. then initiated a project to unify the various TECO macro packages, and Richard Stallman did the key work (including adding the macro mechanism for redefining keys), eventually forming the unified macro set EMACS (EMACS was originally an abbreviation of “Editor MACroS” or “E with MACroS”); the first runnable EMACS system was put into use at the end of 1976. GNU Emacs is a free-software Emacs implementation that Stallman began developing in 1984 and released as one of the core components of the GNU project; the first public version (version 13) was released on March 20, 1985, and it used Emacs Lisp as its extension language. Emacs's design philosophy is “the editor is the operating system” — through the Emacs Lisp language, Emacs provides functions beyond text editing, such as a file manager, a mail client, a terminal emulator, and a debugger front end.

### Installing Emacs

Install with pkg:

```sh
# pkg install emacs
```

Or build with Ports:

```sh
# cd /usr/ports/editors/emacs
# make install clean
```

### Basic Emacs Configuration

Emacs's user configuration file is usually **~/.emacs.d/init.el**.

Edit or create the **~/.emacs.d/init.el** configuration file:

```elisp
;; example basic Emacs configuration
(setq inhibit-startup-screen t)     ; disable the startup screen
(menu-bar-mode -1)                  ; disable the menu bar
(tool-bar-mode -1)                  ; disable the tool bar
(scroll-bar-mode -1)                ; disable the scroll bar
(global-display-line-numbers-mode 1); show line numbers
```

### Exiting Emacs

The common way to exit Emacs is to press the shortcut Ctrl + x, then Ctrl + c. If there are unsaved modifications, Emacs will prompt whether to save.

Other common startup methods:

- `emacs filename.txt` — open a file directly
- `emacs -nw` — do not start a graphical interface, run in the terminal

Emacs graphical user interface:

![Emacs GUI](../.gitbook/assets/emacs-gui.png)

Emacs CLI:

![Emacs CLI](../.gitbook/assets/emacs-cli.png)

## microsoft-edit

microsoft-edit is a text editor open-sourced by Microsoft, natively supporting Chinese, with a simple interaction interface and support for mouse operation. This editor is written in Rust, with the design goal of providing a lightweight, modern terminal text editor, supporting syntax highlighting and UTF-8 encoding.

### Installing microsoft-edit

- Install with pkg:

```sh
# pkg install microsoft-edit
```

- It can also be installed with Ports:

```sh
# cd /usr/ports/editors/microsoft-edit/
# make install clean
```

### Using microsoft-edit

Open the `abc.txt` file with the msedit editor:

```sh
$ msedit abc.txt
```

![microsoft-edit Main Interface](../.gitbook/assets/microsoft-edit-1.png)

![microsoft-edit Interface](../.gitbook/assets/microsoft-edit-2.png)

The operation is intuitive, so this section does not expand on it.

## Editor Configuration-File Structure

Below is a summary of the editor configuration-file paths introduced in this section:

```sh
~/.vimrc  # Vim configuration file
~/.config/
└── nvim/
    └── init.lua  # NeoVim configuration file
~/.emacs.d/
└── init.el  # Emacs configuration file
```

## Exercises

1. Make vi support UTF-8 encoding and Chinese fonts.
2. Look up the source code of the Nvi editor in FreeBSD, and compare it with the early UNIX vi.
3. Modify the default configuration of the vi editor in FreeBSD to ee.
