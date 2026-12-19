# 7.1 Virtual Consoles and Terminals

A virtual console (Virtual Console) is the multi-terminal mechanism provided by FreeBSD, allowing users to use multiple independent login sessions simultaneously on the same physical monitor and keyboard. Each virtual console has its own login prompt and shell, and the user can switch between them with the Alt+F1 through Alt+F8 key combinations.

The concept of a terminal (Terminal) originates from the physical devices (teletypewriters, TTY) used to communicate with the host computer in early computer systems, and in modern systems has evolved into a software-simulated terminal device. FreeBSD's virtual-console devices are named ttyv0 through ttyvf (16 in total, with hexadecimal suffixes); ttyv0 through ttyv7 are enabled by default, and ttyv0 is the System Console, to which system messages are output by default. The number of virtual consoles is configured by the **/etc/ttys** file.

## Logging In to FreeBSD

After the FreeBSD system has been installed and has booted normally, the user will see the following system prompt interface on screen:

```sh
FreeBSD/amd64 (ykla) (ttyv0)

login:
```

This screen interface is called a TTY (teletypewriter) in the history of computing technology, and may also be called a physical terminal. A TTY is one of the early interface forms for the user to interact with the operating-system kernel, and before the graphical user interface (GUI) became widespread it was the main means of human-computer interaction (HCI).

Explanation:

| Item | Description |
| ---- | ----------- |
| `FreeBSD` | The operating-system name |
| `amd64` | The architecture; Intel and AMD processors usually use amd64 (that is, x86-64) |
| `ykla` | The hostname, set by the user during system installation |
| `ttyv0` | The first TTY; numbering for many things in a computer starts from 0 |
| `login:` | Indicates that the user is logging in |

Enter the username and password to log in to the system:

```sh
FreeBSD/amd64 (ykla) (ttyv0)

login: root # enter the username here, then press Enter ①
Password: # enter the password here, then press Enter
Last login: Tue Mar 18 17:24:48 2025 from 3413e8b6b43f
FreeBSD 15.0-CURRENT (GENERIC) main-n275981-b0375f78e32a

Welcome to FreeBSD!

Release Notes, Errata: https://www.freebsd.org/releases/
Security Advisories:   https://www.freebsd.org/security/
FreeBSD Handbook:      https://www.freebsd.org/handbook/
FreeBSD FAQ:           https://www.freebsd.org/faq/
Questions List:        https://www.freebsd.org/lists/questions/
FreeBSD Forums:        https://forums.FreeBSD.org/

Documents installed with the system are in the /usr/local/share/doc/freebsd/
directory, or can be installed later with:  pkg install en-freebsd-doc
For other languages, replace "en" with a language code like de or fr.

Show the version of FreeBSD installed:  freebsd-version ; uname -a
Please include that output and any error messages when posting questions.
Introduction to manual pages:  man man
FreeBSD directory layout:      man hier

To change this login announcement, see motd(5).
```

At this point, you have successfully logged in to the FreeBSD operating system.

> **Note**
>
> The password is not echoed to the screen. When FreeBSD involves password entry, the screen does not display any echo characters (UNIX systems usually do not show asterisks or other placeholders); even after you have entered the password, the screen remains blank, and you can simply enter it and press Enter.

- ①: root is the superuser account in the UNIX system and has the highest privileges. Common operations such as Android rooting, Apple jailbreaking, and Kindle jailbreaking all aim to obtain this root privilege.

### Troubleshooting and Loose Ends

- If the username is correct but the password is incorrect:

```sh
login: root
Password:
Login incorrect # indicates the login information is incorrect
login:
```

- If both the username and the password are incorrect:

```sh
login: test # this user does not exist in the current system
Password:
Login incorrect
login:
```

If you cannot confirm the username, it is recommended to recover the root password and then view the list of user accounts in the system, or to reinstall the system directly.

### References

- ItsFOSS. What is TTY in Linux?[EB/OL]. [2026-03-25]. <https://itsfoss.com/what-is-tty-in-linux/>. Introduces the TTY concept and history in detail.

## Virtual Consoles

Although the system console can be used interactively, system messages are output to the system console by default, which can overwrite the commands or files the user is operating on and affect the work; therefore, users who are accustomed to the command line usually choose a virtual console rather than the system console.

By default, FreeBSD is configured with multiple virtual consoles for entering commands. Each virtual console has its own login prompt and shell, and switching between virtual consoles is quite convenient. Essentially this provides a command-line equivalent of opening multiple windows simultaneously in a graphical environment.

FreeBSD reserves the Alt+F1 through Alt+F8 key combinations for switching between virtual consoles. Alt+F1 switches to the system console (ttyv0), Alt+F2 accesses the first virtual console (ttyv1), Alt+F3 accesses the second virtual console (ttyv2), and so on. When using Xorg as the graphical console, the combinations become Ctrl+Alt+F1 to return to the text-based virtual consoles.

The correspondence between virtual consoles and the shortcut keys is as follows:

```sh
FreeBSD virtual-console layout

  Shortcut     Console     Purpose
  ────────────────────────────────────────────
  Alt+F1  →  ttyv0       System console (system messages)
  Alt+F2  →  ttyv1       Virtual console 1
  Alt+F3  →  ttyv2       Virtual console 2
  Alt+F4  →  ttyv3       Virtual console 3
  Alt+F5  →  ttyv4       Virtual console 4
  Alt+F6  →  ttyv5       Virtual console 5
  Alt+F7  →  ttyv6       Virtual console 6
  Alt+F8  →  ttyv7       Virtual console 7
  ────────────────────────────────────────────
  ttyv8 ~ ttyvf         Not enabled by default (/etc/ttys configuration)

  Under Xorg:
  Ctrl+Alt+F1 ~ F8  →  Return to the text virtual consoles
  Ctrl+Alt+F9        →  Return to the graphical interface (usually)
```

When switching from one console to another, FreeBSD manages the screen output, achieving the effect of parallel sessions of multiple virtual screens and a keyboard, allowing the user to enter commands and hand them to FreeBSD for execution. A program started in a virtual console does not stop running because the user switches to another virtual console.

In FreeBSD, the number of available virtual consoles is configured in the following section of the **/etc/ttys** file:

```ini
……(other parts omitted)……

# name	getty				type	status		comments
#
# If console is marked "insecure", init will ask for the root password
# when going to single-user mode.
console	none				unknown	off insecure
#
ttyv0	"/usr/libexec/getty Pc"		xterm	onifexists secure
# Virtual terminals
ttyv1	"/usr/libexec/getty Pc"		xterm	onifexists secure
ttyv2	"/usr/libexec/getty Pc"		xterm	onifexists secure
ttyv3	"/usr/libexec/getty Pc"		xterm	onifexists secure
ttyv4	"/usr/libexec/getty Pc"		xterm	onifexists secure
ttyv5	"/usr/libexec/getty Pc"		xterm	onifexists secure
ttyv6	"/usr/libexec/getty Pc"		xterm	onifexists secure
ttyv7	"/usr/libexec/getty Pc"		xterm	onifexists secure
ttyv8	"/usr/local/bin/xdm -nodaemon"	xterm	off secure

……(other parts omitted)……
```

To disable a virtual console, add the comment symbol `#` at the start of that virtual console's line. For example, to reduce the number of available virtual consoles from eight to four, add `#` at the start of the last four lines representing virtual consoles ttyv5 through ttyv8:

```ini
……(other parts omitted)……

#ttyv5	"/usr/libexec/getty Pc"		xterm	onifexists secure
#ttyv6	"/usr/libexec/getty Pc"		xterm	onifexists secure
#ttyv7	"/usr/libexec/getty Pc"		xterm	onifexists secure
#ttyv8	"/usr/local/bin/xdm -nodaemon"	xterm	off secure

……(other parts omitted)……
```

> **Tip**
>
> If you make a mistake but have already configured the SSHD service, you can still remotely connect to the FreeBSD system via SSH, which generates a pts(4) pseudo-terminal **/dev/pts/n**.
>
> ```sh
> $ w
> 10:22PM  up 27 mins, 3 users, load averages: 0.03, 0.04, 0.00
> USER       TTY      FROM            LOGIN@  IDLE WHAT
> ykla       pts/0    192.168.179.1   9:55PM     4 su (sh)
> ykla       pts/1    192.168.179.1  10:22PM     - w
> ```

Note that the last virtual console (ttyv8) is used to access the graphical environment (if Xorg has been installed and configured).

For a detailed description of each column in this file and the available options for virtual consoles, see ttys(5).

## Single-User Mode

The FreeBSD boot menu provides an option labeled “Boot Single User”. If you choose this option, the system boots into a special mode called “single-user mode”. This mode is usually used to repair a system that cannot boot, or to reset the root password when the root password is not known.

In single-user mode, the network and the other virtual consoles are unavailable. But the user can obtain full root access, and by default no root password is required. For these reasons, physical access to the keyboard is needed to boot into this mode; therefore, who has physical access to the keyboard is an important security consideration when securing a FreeBSD system.

The settings that control single-user mode are in the following section of the **/etc/ttys** file:

```ini
……(above omitted)……

# name	getty				type	status		comments
#
# If console is marked "insecure", init will ask for the root password
# when going to single-user mode.
console	none				unknown	off secure	# note this line
#

……(below omitted)……
```

By default, the status is set to `secure` (secure). This setting assumes that who has physical access to the keyboard is not a concern, or is already managed by a physical-security policy.

Because anyone can access the keyboard, if you change this setting to `insecure` (insecure), it indicates that the physical environment itself is considered insecure. When `secure` in this line is changed to `insecure`, that is:

```ini
console	none				unknown	off insecure
```

FreeBSD will prompt for the root password when the user chooses to boot into single-user mode:

```sh
Enter root password, or ^D to go multi-user
Password:
```

Changing this setting to `insecure` requires caution. If you forget the root password, you can still boot into single-user mode with the installation media, but users unfamiliar with the FreeBSD boot process may run into difficulties.

## Adjusting the Boot Interface and TTY Resolution

### Modifying “gop” (a General Method)

When the FreeBSD menu appears, press **ESC** to exit the boot and the `OK` prompt appears. Enter `gop list` to view the list of all supported resolutions:

```sh
OK gop list
mode 0: 1920x1080x32, stride=1920   # display mode 0, resolution 1920x1080, color depth 32 bits, row stride 1920
mode 1: 640x480x32, stride=640       # display mode 1, resolution 640x480, color depth 32 bits, row stride 640
mode 2: 800x600x32, stride=800       # display mode 2, resolution 800x600, color depth 32 bits, row stride 800
mode 3: 1024x768x32, stride=1024     # display mode 3, resolution 1024x768, color depth 32 bits, row stride 1024
mode 4: 1280x720x32, stride=1280     # display mode 4, resolution 1280x720, color depth 32 bits, row stride 1280
mode 5: 1280x1024x32, stride=1280    # display mode 5, resolution 1280x1024, color depth 32 bits, row stride 1280
```

Here choose `mode 0` to test the effect:

```sh
OK gop set 0
```

The effect displays immediately.

After confirming the effect is suitable, continue the boot:

```sh
OK menu
```

This command confirms the operation or enters the menu interface.

Write this configuration into the **/boot/loader.conf** file, setting the GOP mode to 0:

```ini
exec="gop set 0"
```

### `efi_max_resolution` (UEFI) or `vbe_max_resolution` (BIOS)

The resolution under UEFI or BIOS can also be set through configuration files. According to the documentation LOADER.CONF(5), these two variables accept the following values:

| Value | Resolution |
| ----- | ---------- |
| `480p` | 640x480 |
| `720p` | 1280x720 |
| `1080p` | 1920x1080 |
| `1440p` | 2560x1440 |
| `2160p` | 3840x2160 |
| `4k` | 3840x2160 |
| `5k` | 5120x2880 |
| `width x height` | width x height |

This section tests with the `efi_max_resolution` variable: writing `efi_max_resolution="1080p"` into the **/boot/loader.conf** file gives the same effect as the gop method after rebooting.

### References

- FreeBSD Project. loader.conf(5)[EB/OL]. [2026-04-17]. <https://man.freebsd.org/cgi/man.cgi?query=loader.conf&sektion=5>.
- FreeBSD Forums. gop set < mode > being ignored in **/boot/loader.conf**[EB/OL]. [2026-03-26]. <https://forums.freebsd.org/threads/gop-set-mode-being-ignored-in-boot-loader-conf.77779/>. Discusses the reasons and solutions for the GOP-mode setting in loader.conf not taking effect.
- FreeBSD Forums. How to find the valid values of efi_max_resolution[EB/OL]. [2026-03-26]. <https://forums.freebsd.org/threads/how-to-find-the-valid-values-of-efi_max_resolution.84840/>. Explores how to find the valid values of efi_max_resolution.

## Exercises

1. In FreeBSD, switch among multiple virtual consoles (ttyv0–ttyv3), log in as different users, use the `w` command to record the session information of each terminal, and analyze the differences in session management between virtual consoles and pseudo-terminals.
2. Look up the core source code of the TTY subsystem in the FreeBSD kernel (**sys/kern/tty\*.c** and **sys/sys/tty\*.h**), and analyze its input-output buffer management and line-discipline implementation.
3. Modify the contents of **/etc/motd.template** (**/etc/motd** is a symbolic link to **/var/run/motd**, generated from **/etc/motd.template** at boot; see motd(5)) and the display behavior (such as controlling it through the `hushlogin` feature of **/etc/login.conf**), and record the difference in the information output when users log in before and after the modification.
