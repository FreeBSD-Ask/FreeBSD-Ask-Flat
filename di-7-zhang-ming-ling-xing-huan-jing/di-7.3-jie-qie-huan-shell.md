# 7.3 Switching Shells

The simplest way to permanently change the default shell is to use chsh. Running this command opens the editor configured by the `EDITOR` environment variable, which by default is vi(1).

## Zsh

Zsh is the default shell of Kali Linux and macOS. Zsh is not only a shell designed for interactive use; it is also a powerful scripting language. zsh incorporates many useful features of most mainstream shells such as bash, ksh, and tcsh, and also adds a large number of original features.

### Installing Zsh

- Install with pkg:

```sh
# pkg install zsh zsh-completions zsh-autosuggestions zsh-syntax-highlighting
```

Package descriptions:

| Program | Description |
| ------- | ----------- |
| `zsh` | The Zsh shell |
| `zsh-completions` | Auto-completion |
| `zsh-autosuggestions` | Zsh auto-suggestions similar to the Fish shell |
| `zsh-syntax-highlighting` | Zsh syntax highlighting similar to the Fish shell |

- Install with Ports:

```sh
# cd /usr/ports/shells/zsh/ && make install clean
# cd /usr/ports/shells/zsh-completions && make install clean
# cd /usr/ports/shells/zsh-autosuggestions/ && make install clean
# cd /usr/ports/shells/zsh-syntax-highlighting/ && make install clean
```

- View the Zsh installation information

```sh
# pkg info -D zsh
```

### Configuring Zsh

Change the current user's default login shell to Zsh:

```sh
# chsh -s /usr/local/bin/zsh # switch the shell to zsh
chsh: user information updated
```

Enter your password at the prompt and press **Enter** to change the shell. Log out and log in again to start using the new shell.

> **Note**
>
> `chsh`, `chfn`, and `chpass` are the same program, invoked by different names. A non-superuser can change the shell only to a standard shell listed in **/etc/shells**; changing from a non-standard shell or changing to a non-standard shell is rejected. The editor is determined by the `EDITOR` environment variable, and vi(1) is used by default. After the information is verified, chpass automatically invokes pwd_mkdb(8) to update the user database.

Edit the **~/.zshrc** file and add the following lines:

```sh
source /usr/local/share/zsh-autosuggestions/zsh-autosuggestions.zsh   # load the Zsh auto-suggestions plugin
source /usr/local/share/zsh-syntax-highlighting/zsh-syntax-highlighting.zsh   # load the Zsh syntax-highlighting plugin
fpath+=/usr/local/share/zsh/site-functions/   # add the custom-function directory to the Zsh function search path
```

Directory structure:

```sh
~/
└── .zshrc # Zsh configuration file
/usr/local/
└── share/
    ├── zsh-autosuggestions/
    │   └── zsh-autosuggestions.zsh # Zsh auto-suggestions plugin
    ├── zsh-syntax-highlighting/
    │   └── zsh-syntax-highlighting.zsh # Zsh syntax-highlighting plugin
    └── zsh/
        └── site-functions/ # Zsh custom-function directory
```

Use it immediately:

```sh
# zsh                        # switch the current shell to Zsh
# source ~/.zshrc            # reload the Zsh configuration file, refreshing environment variables
# rm -f ~/.zcompdump         # delete the Zsh completion cache file
# autoload -Uz compinit       # load the compinit function
# compinit                   # initialize the completion system and force-rebuild the cache
```

### Using Theming

Besides the basic configuration, you can also beautify the shell interface with themes. Powerlevel10k is a widely used Zsh theme; the installation and configuration method is as follows:

```sh
$ git clone --depth=1 https://github.com/romkatv/powerlevel10k.git ~/powerlevel10k   # clone the Powerlevel10k theme repository to the home directory
$ echo 'source ~/powerlevel10k/powerlevel10k.zsh-theme' >>~/.zshrc                    # append the Powerlevel10k theme load command to ~/.zshrc
```

Directory structure:

```sh
~/
├── .zshrc # Zsh configuration file
└── powerlevel10k/ # Powerlevel10k theme directory
    └── powerlevel10k.zsh-theme # Powerlevel10k theme file
```

Reload the Zsh configuration file to make the Powerlevel10k theme take effect:

```sh
# source ~/.zshrc
```

Answer several questions according to the prompts to complete the configuration; it takes effect after rebooting.

### References

- romkatv. Powerlevel10k[EB/OL]. [2026-03-26]. <https://github.com/romkatv/powerlevel10k?tab=readme-ov-file#installation>. The theme project's official website.
- FreeBSD Project. csh -- a shell with C-like syntax[EB/OL]. [2026-04-17]. <https://man.freebsd.org/cgi/man.cgi?query=csh&sektion=1>. The manual page of the C-like-syntax shell.

## Bash

Bash (Bourne Again shell) is a shell program developed by the GNU project as an enhanced replacement for the Bourne shell (sh). Bash is compatible with sh syntax and integrates useful features of csh and ksh, including command-line editing, command history, programmable completion, and job control. Bash is the default shell of most Linux distributions, but in FreeBSD it is not a base-system component.

### Installing Bash

- Install with pkg:

```sh
# pkg install bash bash-completion-freebsd bash-completion-zfs
```

- Install with Ports:

```sh
# cd /usr/ports/shells/bash/ && make install clean
# cd /usr/ports/shells/bash-completion-freebsd/ && make install clean
# cd /usr/ports/shells/bash-completion-zfs/ && make install clean
```

Package descriptions:

| Program | Description |
| ------- | ----------- |
| `bash` | The Bash shell main program |
| `bash-completion-freebsd` | A Bash-completion library extension for FreeBSD, installed automatically as a dependency |
| `bash-completion-zfs` | A Bash-completion library extension for OpenZFS |

- View the post-installation configuration

```sh
# pkg info -D bash-completion # view the configuration instructions of bash-completion installed as a dependency
```

### Configuring Bash

After installing Bash and the related completion libraries, configuration is needed for them to work properly.

```sh
chsh -s /usr/local/bin/bash   # switch the current user's default login shell to Bash
touch ~/.bash_profile         # create the ~/.bash_profile file, used to configure Bash environment variables
```

Related file structure:

```sh
~/
└── .bash_profile # Bash configuration file
/usr/local/
└── share/
    └── bash-completion/
        ├── bash_completion.sh # Bash completion script
        └── README.md # Bash completion documentation
```

To load the Bash completion function, edit the **~/.bash_profile** file and write the following line:

```bash
[[ $PS1 && -f /usr/local/share/bash-completion/bash_completion.sh ]] && source /usr/local/share/bash-completion/bash_completion.sh
```

Use it immediately:

```bash
# bash                     # switch the current shell to Bash
# source ~/.bash_profile    # reload the Bash configuration file, refreshing environment variables
```
