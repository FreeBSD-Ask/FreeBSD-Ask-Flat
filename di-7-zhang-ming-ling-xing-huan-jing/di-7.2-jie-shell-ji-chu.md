# 7.2 Shell Basics

This section introduces what a shell is and how to modify the default login environment.

## Overview

A shell is the command interpreter (command interpreter) by which the user interacts with the operating-system kernel: it accepts the commands the user enters and passes them to the kernel for execution. User commands run in the shell, and through the shell the user interacts with the system. The shell provides a command-line interface, receiving and executing commands from the input channel. Many shells provide built-in features to assist with everyday tasks, such as file management, filename wildcarding, command-line editing, command macros, and environment variables. The FreeBSD base system has multiple built-in shells, including the POSIX shell extended (sh(1)) and the C shell extended (tcsh(1)). Other shells can be obtained through FreeBSD Ports, such as Zsh and Bash.

The shell's position in the operating system is as follows:

![What is a Shell](../.gitbook/assets/what-is-shell.png)

The default shell of the FreeBSD root user is sh (since FreeBSD 14), but the base system also provides csh/tcsh as alternatives.

> **Tip**
>
> The relationship between csh and tcsh
>
> In FreeBSD, csh and tcsh are the same binary program, but they behave differently when invoked by different names. You can verify by viewing the source code [https://github.com/freebsd/freebsd-src/blame/main/bin/csh/Makefile](https://github.com/freebsd/freebsd-src/blame/main/bin/csh/Makefile) and running man csh: both redirect to tcsh.

> **Note**
>
> Although csh and tcsh are essentially the same program, if invoked with csh's arguments, some tcsh extensions are disabled, so there are differences in use.

## The POSIX Shell Specification

POSIX (Portable Operating System Interface) is an operating-system interface standard developed by IEEE and The Open Group, aimed at ensuring the portability of applications across different UNIX systems. The shell and utilities specification (Shell Command Language) in the POSIX.1 standard defines the minimal set of features that a compliant shell must implement, including command syntax, variable expansion, quoting rules, conditional expressions, loop structures, and built-in commands. The current version is POSIX.1-2024 (IEEE Std 1003.1-2024).

The core requirements of the POSIX shell specification include:

- **Command execution**: support for the execution of simple commands, pipelines, lists, and compound commands.
- **Variable and parameter expansion**: support for positional parameters, special parameters, and multiple forms of variable expansion.
- **Quoting mechanisms**: support for single quotes (preserving literal values), double quotes (allowing variable expansion and command substitution), and backslash escaping.
- **Pattern matching**: support for filename wildcarding (globbing), including `*`, `?`, and bracket expressions.
- **Conditionals and loops**: support for control structures such as `if`, `while`, `for`, and `case`.
- **Built-in commands**: must implement built-in commands such as `cd`, `echo`, `exit`, `export`, `read`, `return`, `set`, `shift`, `trap`, and `unset`.

The shell the FreeBSD system uses by default is sh. FreeBSD's **/bin/sh** is not the original Bourne shell written by **Stephen R. Bourne** at Bell Labs for UNIX V7 (Bourne comes from the author's name), but is based on the Almquist shell (ash) released by Kenneth Almquist in 1989, which aimed to be a more compact and more efficient replacement for the Bourne shell. During the 4.3BSD-Reno/Net/2 period (1990–1991), ash was introduced into the BSD world, and NetBSD then adopted it as the default /bin/sh; FreeBSD then imported the ash implementation from NetBSD, which basically conforms to the shell requirements of the POSIX.1-2024 standard in terms of functionality.

The common shell in Linux is the GNU utility bash (author Brian Fox). bash is an acronym for “Bourne Again shell,” a pun on “Born Again,” meaning “a reborn Bourne shell.”

Linux also provides sh, but it is usually a symbolic link to another shell (in Debian/Ubuntu it links to dash, and in some distributions it links to bash); these are not true sh.

For example, the default shell of Ubuntu 24.04 LTS is dash:

```bash
lrwxrwxrwx 1 root root 4  Feb 25 23:19 /bin/sh -> dash
$ ls -l /bin/sh # view the detailed information of the /bin/sh file in long format
```

dash is a direct descendant of the NetBSD version of ash (Almquist SHell). The default shell in macOS is usually zsh (the Z shell).

## Shortcut Keys

> **Note**
>
> The execution of the following shortcut keys is not affected by the keyboard's case state (such as whether Caps Lock is on or off).

### Using the Scroll Lock Key to Page Up/Down or Line Up/Down the TTY Interface

Use the **Scroll Lock** key (the scroll-lock key): after pressing the **Scroll Lock** key, you can scroll the screen with the up ↑/down ↓ arrow keys and the **Page Up**/**Page Down** keys.

The differences:

- The up ↑/down ↓ arrow keys: scroll the TTY interface up or down by one line
- The **Page Up**/**Page Down** keys: scroll the TTY interface up or down by one page

Pressing the **Scroll Lock** key again exits this mode.

> **Tip**
>
> The SL key is above the **HOME** key, to the right of the PS screenshot key **Print Screen**, and to the left of the PB key **Pause/Break**.

From a historical point of view, the **Scroll Lock** key was designed for this kind of use; it can scroll the text interface without affecting the cursor position.

### Using Shift Key Combinations to Page Up/Down or Line Up/Down the TTY Interface

Use the **Shift** shortcuts:

- **Shift** + the up ↑/down ↓ arrow keys—scroll the TTY interface up or down by one line
- **Shift** + the **Page Up**/**Page Down** keys—scroll the TTY interface up or down by one page

### Completing Commands or Directories

You can use the **Tab** key to complete a command or directory; the up arrow **↑** is used to view the previous command, and the down arrow **↓** is used to view the next command.

- Completing a command

```sh
# lo # pressing Tab here shows the list of commands starting with lo; after typing more letters and pressing Tab again, it narrows further
local                    localedef                login
local-unbound            locate                   logins
local-unbound-anchor     lock                     logname
local-unbound-checkconf  lockf                    look
local-unbound-control    lockstat                 lorder
local-unbound-setup      locktest                 lowntfs-3g
locale
```

- Completing a file directory or filename

```sh
$ cp /home/ykla/ # pressing Tab here, then pressing Tab again, observe the effect
$ cp /home/ykla/test/1.txt
.cache/                 .login                  bin/                    test2
.config/                .profile                HW_PROBE/               test3
.cshrc                  .sh_history             mine
.gitconfig              .sh_history.Y8RqIDNDIv  mydir/
.k5login                .shrc
```

### Terminating a Command

If you want to terminate a command, you can use **Ctrl**+**C**:

```sh
# ping 163.com  # test network connectivity to 163.com
PING 163.com (59.111.160.244): 56 data bytes
64 bytes from 59.111.160.244: icmp_seq=0 ttl=52 time=27.672 ms
64 bytes from 59.111.160.244: icmp_seq=1 ttl=52 time=27.580 ms
^C # note here, ^C indicates the Ctrl+C combination was pressed, after which the command is terminated
--- 163.com ping statistics ---
2 packets transmitted, 2 packets received, 0.0% packet loss
round-trip min/avg/max/stddev = 27.580/27.626/27.672/0.046 ms
```

FreeBSD's `ping` incorporates the functionality of the original `ping6`, distinguishing protocol versions through the `-4`/`-6` options (a Google Summer of Code 2019 project). Linux supports `-O` to report unreceived replies; FreeBSD's `-O` has a different meaning (only for ICMPv6 Node Information supported query types for IPv6) and does not support reporting unreceived replies. `ping -y` (an ICMPv6 Node Information DNS Name query) and `ping -k` (a Node Information Node Addresses query) derive from the ICMPv6 Node Information implementation of the KAME project.

`ping` uses ICMP ECHO_REQUEST datagrams to trigger the host's ECHO_RESPONSE. IPv4 targets use ICMP, and IPv6 targets use ICMPv6 (RFC 4443). The default data size is 56 bytes, for a total of 64 bytes including the 8-byte ICMP header. If the data space is not less than 8 bytes, the first 8 bytes are used for a timestamp to compute the round-trip time.

### Others

- **Ctrl**+**L** (the letter L): clear the screen
- **Ctrl**+**A**: move the cursor to the start of the command line
- **Ctrl**+**E**: move the cursor to the end of the command line

## Configuring csh/tcsh

For the C shell (csh/tcsh), the login shell reads **/etc/csh.cshrc**, **/etc/csh.login**, **~/.tcshrc** (if it does not exist, **~/.cshrc** is read), and **~/.login** in turn.

- Add the following line to the **~/.cshrc** file to set colored output for the `ls` command:

```sh
alias ls ls -G
```

and log in again.

- How to make FreeBSD's csh list candidates that cannot be completed on Tab, like Bash? Add to the **~/.cshrc** file:

```sh
set filec              # enable command-line filename completion
set autolist           # automatically display the completion list
```

Reload the C shell configuration file to refresh the aliases and environment settings:

```sh
# source ~/.cshrc
```

- How to give csh a command-error-correction capability like zsh?

For example, when using emacs to write a C-language program, entering `emacs ma` and pressing `Tab` then Enter matches all files starting with `ma`. This configuration can ignore some matching files; that is, when pressing `Tab`, ignored files are not listed, which is convenient for programming, and it will not match binary `.o` files, and so on.

```sh
set correct = cmd        # enable automatic command-spelling correction, prompting for the correct command
# example: lz/usr/bin tcsh>ls /usr/bin (y|n|e|a)?  # an example prompt when a command spelling error is detected

set fignore = (.o ~)   # set the filename ignore pattern, used to exclude specified files or patterns during completion
```

## References

- The Open Group. Shell Command Language[EB/OL]. [2026-04-23]. <https://pubs.opengroup.org/onlinepubs/9799919799/utilities/V3_chap02.html>.
- Herbert. Dash[EB/OL]. [2026-05-08]. <http://gondor.apana.org.au/~herbert/dash/>. The Dash official website.
- Almquist K. ash (Almquist shell)[EB/OL]. (1989-05-30)[2026-04-18]. <https://github.com/dsipher/ash>. FreeBSD's **/bin/sh** is based on ash, not Stephen R. Bourne's original Bourne shell.
- Fox B, Ramey C. Bash Reference Manual[M]. Boston: Free Software Foundation, 2022. “Bourne Again shell” is a pun on “Born Again.”

## Exercises

1. In FreeBSD, write an sh script implementing a minimal example of filename completion, and record the functional differences between sh's built-in completion mechanism and Bash's completion.
2. Look up the FreeBSD sh source code (**bin/sh/**), analyze how its line editing and shortcut-key handling are implemented, and compare its gaps with Bash in interactive features.
3. Modify the shell's default prompt configuration (such as through `PS1` or `set prompt`), and record the syntax differences for prompt customization in different shells (sh, csh, zsh).
