# 7.4 Command-Line Basics

The command-line interface (CLI) is the main interaction method of UNIX-like systems, providing a way to operate the system directly.

## Who Am I?

- View the username of the currently logged-in user:

```sh
$ whoami
ykla
```

> **Tip**
>
> `whoami` has been superseded by id(1) and is equivalent to `id -un`.

- View information about the groups the currently logged-in user belongs to.

```sh
$ id
uid=1001(ykla) gid=1001(ykla) groups=1001(ykla),0(wheel)
```

- View the terminal the current user is logged in to and the login time.

```sh
$ who
root             pts/0        Mar 19 15:00 (3413e8b6b43f)
```

BSD `who` differs considerably from GNU/Linux `who`; FreeBSD's `who` does not support Linux's `-d` (dead processes), `-p` (init active processes), `--lookup`, `--ips`, and other options.

## Where Do I Come From?

Show which users are currently logged in and what they are doing:

```sh
$ w
 3:02PM  up 21:52, 1 user, load averages: 0.01, 0.01, 0.00
USER       TTY      FROM           LOGIN@  IDLE WHAT
root       pts/0    3413e8b6b43f   3:00PM     - w
```

BSD `w` differs considerably from GNU/Linux `w`; FreeBSD's `w` does not support Linux `w`'s `-f`, `-s`, `-u`, and other options.

## Where Am I?

- View the current path.

`pwd` stands for `print working directory` and prints the current working directory.

```sh
$ pwd
/usr/ports/editors/vscode
```

BSD `pwd` is compatible with the POSIX standard and basically compatible with GNU/Linux `pwd`.

## Who Am I Really?

Account switching and logging out:

```sh
root@ykla:/ # su ykla ①
ykla@ykla:/ $ ②
ykla@ykla:/ $ su ③
Password: ④
root@ykla:/ #
root@ykla:/ # exit ⑤
ykla@ykla:/ $ exit ⑥
root@ykla:/ # exit ⑦

FreeBSD/amd64 (ykla) (ttyv0)

login:
```

The account-switching and logout flow is shown in the figure below:

![Account-Switching and Logout Flow](../.gitbook/assets/login-exit.png)

- ① Using `su username` (that is, `su` followed by a space and the username) switches to user ykla. If switching from root to ykla, ykla's password is not required:
  - `root@ykla:/`:
  - `root`: the current user is root
  - `@`: “who” is on the “xx” host
  - `ykla`: here it is the hostname, unrelated to user ykla. The hostname can be set by yourself
  - `:/`: indicates the current location is the `/` path
- ② Note the change in the prompt symbol: root is `#`, and a regular user is `$` (csh is `%`)
- ③ If you enter only `su` and press Enter, the command means switching from the current user to the root account (if you are already root, nothing changes). Users who are not members of the wheel group cannot `su` directly to root, otherwise the system returns a `sorry` error prompt, but they can `su` to other users.
- ④ Switching from a regular user to root requires the root account's login password.
- ⑤ Entering `exit` logs out the current user; if you are the only logged-in user, you are returned to the TTY login prompt.

> **Thinking Question**
>
> What users did ⑥ and ⑦ switch to, or what operations did they perform?

The `su` command switches to the login shell defined in **/etc/passwd** for the target user. Note: when using `su -m`, if the target user's shell is not in **/etc/shells** and the caller is not root, `su` fails. The `chsh` command, by contrast, can change the shell only to a standard shell listed in **/etc/shells**. `su -` or `su -l` not only switches the user but also changes the working directory to the target user's home directory and resets the environment variables.

Comparison of BSD and GNU `su` behavior:

| Item | FreeBSD `su` behavior | Linux `su` behavior |
| ---- | --------------------- | ------------------- |
| `-c` | Specifies the login class | Executes the specified command |
| `-s` | Sets the MAC label (mandatory access control label) | Specifies the login shell |
| Command execution | Passes the command as an argument to the target user's shell for execution | Uses `-c` to execute the command directly |

## Where Am I Going?

The `cd` command, that is, “change the working directory,” switches the current working directory.

```sh
ykla@ykla:~ $ pwd
/home/ykla
ykla@ykla:~ $ cd .
ykla@ykla:~ $ pwd
/home/ykla
ykla@ykla:~ $ cd ..
ykla@ykla:/home $ pwd
/home
ykla@ykla:/home $ cd ..
ykla@ykla:/ $ pwd
/
ykla@ykla:/ $ cd /home/ykla
ykla@ykla:~ $ cd ../..
ykla@ykla:/ $ pwd
/
```

Based on the output above, please think: what do `.` and `..` represent?

> **Tip**
>
> In FreeBSD's sh(1), the behavior of `cd` is specified by the POSIX standard.

## Command-Line Format

The names of most command-line commands have a clear meaning, such as `ls` for `list` and `wget` for `get` through the web; there are also a few commands whose function is hard to infer from the name, such as the `thefuck` command (used to automatically correct spelling mistakes).

The basic syntax structure of the command line follows the POSIX Shell Command Language specification ([IEEE Std 1003.1](https://pubs.opengroup.org/onlinepubs/9799919799/)). Its general format is as follows:

```sh
# command option  arg 1       arg 2
# ls   -l   /home/ykla /tmp
/home/ykla:
total 317
  ……(part omitted)……
drwxr-xr-x  2 ykla ykla        2 Mar  9 20:45 Downloads
drwxr-xr-x  2 ykla ykla        2 Mar  9 20:45 Desktop

/tmp:
total 6
drwxrwxrwt  2 root    wheel  3 Mar 18 17:23 .ICE-unix
-r--r--r--  1 root    wheel 11 Mar 18 17:10 .X0-lock
```

Here `ls` (lowercase L) means listing the files in the current directory or the specified directory; the option `-l` (lowercase L) means printing detailed information, in long (*long*) format. Multiple short options can be combined, such as `-a -l` being equivalent to `-al`.

Options modify the command's behavior; arguments are the objects the command operates on.

> **Tip**
>
> After a command executes, it returns an exit status: 0 means success, and non-zero means failure.

Note the difference between Chinese and English writing conventions: Chinese prose does not use spaces to separate, while English words must be distinguished by spaces. For this reason, the components of a command line should be separated by a space ` `. The number of spaces is generally unrestricted, but there should be at least one, that is, ` `.

> **Thinking Question**
>
> If a command line were not separated by spaces or some other means (such as other symbols), how would the software understand the whole sentence?
>
> If there were no spaces, from the point of view of natural language, from a human perspective, what would the sentence `Whatwelovedeclarespubliclywhoexactlyweare.` feel like?
>
> Now look at: `ls-l/home/ykla/tmp`, `ls/`?
>
> ```sh
> # ls-l/home/ykla/tmp
> -sh: ls-l/home/ykla/tmp: not found
> # ls/
> -sh: ls/: not found
> ```
>
> As can be seen, the shell parses and executes the entire string as one executable command.

Note also that the command line itself has no automatic error correction; even if only one letter is misspelled or one character is missing, the command cannot execute correctly.

```sh
# LS # test an all-uppercase command name
-sh: LS: not found
# Ls # test mixed case
-sh: Ls: not found
# ls /hom1 # the actual path should be /home
ls: /hom1: No such file or directory
# ls -z /home # the option -z does not exist
ls: invalid option -- z
usage: ls [-ABCFGHILPRSTUWZabcdfghiklmnopqrstuvwxy1,] [--color=when] [-D format] [--group-directories=] [file ...]
```

> **Tip**
>
> Windows is insensitive not only to filename case but also to command-name case.
>
> ```powershell
> PS C:\Users\ykla> cd C:\ # here cd is lowercase
> PS C:\> CD D:\ # here CD is uppercase
> PS D:\> CD c:\ # here the C drive is lowercase
> PS C:\> dir # lowercase dir, lists the directory, equal to ls
>
>    Directory: C:\
>
> ……(part omitted)……
>
> PS C:\Users\ykla> TREE # uppercase tree, shows the path relationships
> Folder PATH listing
> Volume serial number is 2A90-E989
> C:.
> ├─.android
> ├─.cache
> │ ├─selenium
> ……(part omitted)……
> ```

> **Tip**
>
> What does the `#` in front of a command mean? In the shell, `#` usually serves as a comment (specified by [POSIX.1-2024](https://pubs.opengroup.org/onlinepubs/9799919799/utilities/V3_chap02.html)), equivalent to `//` in the C language. It means the following text only serves as an explanation and has no actual effect.

## Command Execution and Interruption

Unlike Windows and graphical-interface software, the vast majority of command-line programs do not display a progress indicator during execution. Usually there are only the following two outcomes:

- Successful execution:

```sh
# cp test /root/mydir/


```

- Interrupted execution:

```sh
# cp test9 /root/mydir/
cp: test9: No such file or directory
```

There are many possible situations for an interrupted execution; the above is only one of them (the specified file or directory does not exist).

As can be seen, the command line produces a prompt only when execution is interrupted; if execution completes, no prompt is produced at all. This UNIX design philosophy aims to keep terminal output concise.

## Where shell Commands Come From

### Linux

In Linux, most common commands come from user-space software packages such as GNU; the Linux kernel itself does not provide user-level commands. The verification process is as follows:

```bash
$ dpkg -S /bin/mv
coreutils: /bin/mv
$ dpkg -S /bin/cp
coreutils: /bin/cp
$ dpkg -S /bin/ls
coreutils: /bin/ls
$ dpkg -S /bin/pwd
coreutils: /bin/pwd
$ dpkg -S /bin/cat
coreutils: /bin/cat
$ dpkg -S /usr/sbin/chroot
coreutils: /usr/sbin/chroot
$ dpkg -S /bin/kill
procps: /bin/kill
$ dpkg -S /usr/bin/free
procps: /usr/bin/free
$ dpkg -S /bin/su
util-linux: /bin/su
```

It can be seen that in Linux these common commands generally come from the GNU software coreutils, util-linux, or procps. Historically these software packages are GNU's reimplementations of UNIX software.

At the same time, the shell itself also has some built-in commands:

```bash
$ type cd
cd is a shell builtin
```

List all shell built-in commands:

```bash
$ compgen -b
.
:
[
alias
bg
bind
break
builtin
caller
cd
command
compgen
……(part omitted)……
ulimit
umask
unalias
unset
wait
```

### FreeBSD

```sh
$ type cd
cd is a shell builtin
```

In FreeBSD, apart from the shell built-in commands above (see: sh(1)[EB/OL]. [2026-03-26]. <https://man.freebsd.org/cgi/man.cgi?query=sh&sektion=1>), the common commands are all part of the base system and do not belong to any package. For example, the `ls` command's source code is at `freebsd-src/bin/ls/`[EB/OL]. [2026-03-26]. <https://github.com/freebsd/freebsd-src/tree/main/bin/ls>. This shows that the FreeBSD system is an organic whole, rather than a simple patchwork of software packages maintained by different people or teams.

If PkgBase is configured, the output is similar to:

```sh
# pkg which /bin/ls # query the package to which /bin/ls belongs
/bin/ls was installed by package FreeBSD-runtime-15.snap20250313173555
```

If a command is missing, it can generally be obtained by installing the corresponding package, for example the `lspci` command, which comes from the package `sysutils/pciutils`. However, many commands also have Linux-specific problems and are incompatible with other operating systems, for example the `ip` command, which comes from the package iproute2.

## Common Commands

### The `cd` Command

`cd` (change working directory)

Switch to **/home**:

```sh
$ cd /home # switch to /home
$ pwd # view the current path
/home
```

### The `ls` Command

The basic usage of the `ls` (list) command was introduced earlier; the following demonstrates how to make `ls` display file sizes in a human-readable way:

The option `-h`, that is, `human`, needs to be combined with `-l` (`long` output).

```sh
# ls -hl /home/ykla
total 326 KB
-rw-------  1 ykla ykla   50B Mar 18 17:23 .Xauthority
drwx------  6 ykla ykla    6B Mar 10 16:21 .cache
drwx------  9 ykla ykla   12B Mar 19 15:01 .config
-rw-r--r--  1 ykla ykla  1.0K Feb 24 12:18 .shrc
drwxr-xr-x  2 ykla ykla    2B Mar  9 23:48 .themes
-rw-r--r--  1 root ykla    0B Mar 19 15:13 abc.TXT
drwxr-xr-x  3 root ykla    7B Mar 19 15:17 vscode
-rw-------  1 ykla ykla   17M Mar 18 17:09 xrdp-chansrv.core
drwxr-xr-x  2 ykla ykla    2B Mar  9 20:45 Downloads
……(part omitted)……
```

In UNIX systems, files or directories beginning with `.` (such as `.Xauthority` above) are hidden. The same is true of Android phones—you can check for yourself with the [MT file manager](https://mt2.cn/).

The option `-a` can be used to display hidden directories and files:

```sh
$ ls -a
.		.cshrc		.login		.profile	Public		Videos
..		.dbus		.login_conf	.sh_history	Pictures	Music
.Xauthority	.face		.mail_aliases	.shrc		Documents
.cache		.icons		.mailrc		.themes		Desktop
.config		.local		.mozilla	Downloads	Templates
```

Without the option `-a`:

```sh
ykla@ykla:~ $ ls
Downloads	Public	Pictures	Documents	Desktop	Templates	Videos	Music
```

hidden files are not shown.

### The `touch` File-Creation Command

The literal meaning of `touch` is “to touch,” indicating a slight change to a file's timestamp.

FreeBSD's `touch` is compatible with the POSIX standard and first appeared in Version 7 AT&T UNIX.

Create a file named `test`:

```sh
$ touch test
```

> **Tip**
>
> As can be seen, the command above creates `test`, not `test.txt`, `test.word`, `test.pdf`, or the like. In fact, the `.txt` part is called the file extension, mainly used to hint the file type to the user rather than for the system to recognize it. Are many things we think are clear and obvious really as we think they are?
>
> Even without the corresponding extension, the file type can still be recognized in a UNIX-like system; this is determined by the file's magic numbers:
>
> ```sh
> $ file book
> book: PDF document, version 1.7
> ```

The `file` command determines the file type through three sets of tests in sequence: a file-system test (based on stat(2)), a magic-number test (based on the fixed-format identifiers in **/usr/share/misc/magic.mgc**), and a language test (based on text pattern matching). The concept of “magic numbers” originates from the UNIX executable-file format, where a fixed identifier stored at a specific offset in the file header indicates the file type.

You can create multiple files at once with multiple arguments (this usage is almost universal and is not repeated here):

```sh
$ touch test test1 test2 test3
```

### `mkdir` Creating Directories

`mkdir` stands for `make directories`, creating directories.

Create a directory named ykla.

```sh
$ mkdir -v ykla # the -v option shows file-change details; it is the abbreviation of verbose, meaning outputting detailed information
ykla
```

If the file already exists:

```sh
$ mkdir ykla
mkdir: ykla: File exists # indicates that the directory already exists.
```

---

If you want to create the directory `ykla/ykla1/ykla2/ykla3`, how should you do it?

```sh
$ mkdir ykla/ykla1/ykla2/ykla3
mkdir: ykla/ykla1/ykla2: No such file or directory
```

The system returns the above error; in this case the argument `-p` is needed; `p` means `parents`, that is, if the parent directory does not exist, create it as well.

```sh
$ mkdir -vp  ykla/ykla1/ykla2/ykla3
ykla/ykla1
ykla/ykla1/ykla2
ykla/ykla1/ykla2/ykla3
```

FreeBSD's `mkdir` is basically compatible with GNU/Linux's `mkdir`.

### The `rm` Delete Command

> **Warning**
>
> The FreeBSD command-line interface has no recycle bin; once a command is executed, it cannot be undone. The `rm` command-line operation carries high risk.

`rm` is the abbreviation of the English `remove`, meaning delete.

---

Delete the file `test`:

```sh
$ rm test
```

If the file `test` does not exist:

```sh
$ rm test
rm: test: No such file or directory # reports that the specified file or directory does not exist
```

---

Delete the path **/home/ykla/test**

- If the directory is empty (contains no files; it is only an empty directory)

```sh
$ rm /home/ykla/test
$
```

You can also use the command `rmdir` (remove directory, that is, delete a directory, and it can delete only empty directories):

```sh
$ rmdir /home/ykla/test
$
```

- If the directory is not empty

```sh
$ rm /home/ykla/test/
rm: /home/ykla/test/: is a directory # indicates that /home/ykla/test/ is a directory
```

Use the argument `-r` (recursively) and the argument `-f` (force):

> **Tip**
>
> What is recursion?
>
> “Once upon a time there was a mountain, and on the mountain there was a temple, and in the temple an old monk was telling a story to a young monk. The old monk said: 'Once upon a time there was a mountain, and on the mountain there was a temple…'” This is an example of recursion.
>
> In this operation, it means first entering the deepest subdirectory under **/home/ykla/test/** (if any), deleting the files in it and the subdirectory itself, then repeating the process layer by layer upward, until **/home/ykla/test/** is deleted. This uses the depth-first search algorithm (DFS).

```sh
$ rm -rf /home/ykla/test/
```

> **Warning**
>
> Using `rm -rf` is a rather dangerous operation and is irreversible. If you mistakenly type a space in the command, for example mistyping **/home/ykla/test/** as **/home/ykla /test/**, you will delete the wrong path:
>
> ```sh
> # rm -rf /home/ykla /test
> # ls /home/ykla
> ls: /home/ykla: No such file or directory # indicates that the ykla directory no longer exists
> ```

> **Warning**
>
> There are often claims on the Internet that `sudo rm -rf /*` is some command that performs a specific operation, misleading others into causing irreversible catastrophic damage to the system. This command essentially deletes everything under **/** and its subdirectories with root privileges (~~thankfully FreeBSD has no sudo by default~~). Now let us show the result:
>
> ```sh
> # rm -rf /*
> rm: /boot/efi: Device busy
> rm: /boot: Directory not empty
> rm: /dev/reroot: Operation not supported
> rm: /dev/input: Operation not supported
> rm: /dev/fd: Operation not supported
> ……(part omitted)……
> #
> ```
>
> ![Boot Error](../.gitbook/assets/no-efi-partition.png)
>
> After rebooting, you will find that the boot entry is gone.
>
>> **Thinking Question**
>>
>> Do you now have a deeper appreciation of the statement “root is the highest privilege in UNIX”? Does this show the consistency of power and responsibility? If power is abused, it not only harms others but ultimately also causes oneself to lose the reality of existence.

### The `mv` Move/Rename Command

`mv` is the abbreviation of the English `move`, meaning move.

---

Move the file `test` to **/home/ykla**:

```sh
$ mv -v test /home/ykla # the -v option shows file-change details; it is the abbreviation of verbose, meaning outputting detailed information
test -> /home/ykla/test
```

Move a directory and its subdirectories to **/home/ykla**

---

- Renaming

Rename `test5.pdf` to `test5.txt`:

```sh
$ mv -v  test5.pdf test5.txt
test5.pdf -> test5.txt
```

Rename `test2` to `test2.pdf`:

```sh
$ mv -v test2 test2.pdf
test2 -> test2.pdf
```

### The `cp` Copy Command

`cp` is the abbreviation of the English `copy`, meaning copy.

---

Copy the file `test` to **/home/ykla**

```sh
$ cp test /home/ykla/
```

If the trailing **/** is missing and the subdirectory ykla does not exist, `test` will be renamed to `ykla` (ykla was supposed to be a directory), so the trailing **/** cannot be omitted:

```sh
$ cp test /home/ykla/
cp: directory /home/ykla does not exist # if / is added, it reports that the directory does not exist
```

If the trailing **/** is missing:

```sh
$ cp -v test /home/ykla # the -v option shows file-change details; it is the abbreviation of verbose, meaning outputting detailed information
test -> /home/ykla
```

> **Thinking Question**
>
> Do other commands have similar problems? Try them.

---

Rename a file and change its extension while copying:

```sh
$ cp -v test /home/ykla/abc.TXT
test -> /home/ykla/abc.TXT
```

This command is usually used to back up configuration files.

---

Copy a directory and its subdirectories:

```sh
$ cp -v /usr/ports/editors/vscode /home/ykla
cp: /usr/ports/editors/vscode is a directory (not copied).
```

Copying directly does not work; the system reports that the target is a directory rather than a file.

Therefore the option `-r` is also needed. `r` means the English `recursively`:

```sh
$ cp -vr /usr/ports/editors/vscode /home/ykla
/usr/ports/editors/vscode -> /home/ykla/vscode
/usr/ports/editors/vscode/distinfo -> /home/ykla/vscode/distinfo
……(part omitted)……
```

### The Wildcard `*`

Sometimes an operation needs to select everything, and you can use the wildcard `*`.

- Delete all files whose names start with `test`:

```sh
$ rm test*
rm: test: is a directory
rm: test4: is a directory
```

As can be seen: directories are not processed.

- Delete all files **and directories** whose names start with `test`:

```sh
$ ls test*  # confirm the matching files
$ rm -rf test*
```

- Delete all files **and directories**:

```sh
$ ls *  # confirm the matching files
$ rm -rf *
```

### The Logical Operator `&&`

`&&` (logical AND): the following command is executed only if the command before `&&` executes successfully; if the command before `&&` fails, the following command is not executed.

Its semantics: only when the previous command executes successfully (returns exit status 0) is the next command executed; otherwise the following commands are skipped.

Use case: executing a chain of commands with dependencies. For example, the software sources must be refreshed before the system can be updated, and only then can it be rebooted. Taking Ubuntu as an example: `sudo apt update -y && sudo apt upgrade -y && sudo reboot`. Only if the preceding command executes successfully is the following command executed.

### The Logical Operator `||`

`||` (logical OR): the following command is executed only if the command before `||` fails; if the command before `||` executes successfully, the following command is not executed.

Its semantics: only when the previous command fails (returns a non-zero exit status) is the next command executed; otherwise the following commands are skipped.

Use case: if a command keeps failing but needs to be run repeatedly, you can chain multiple `||` to avoid having to manually run the command again after each failure, for example:

```sh
make BATCH=yes install || make BATCH=yes install || make BATCH=yes install || make BATCH=yes install
```

When one `make BATCH=yes install` fails, the next `make BATCH=yes install` is still executed. That is, if the preceding command fails, the following command is executed instead.

> **Tip**
>
> `&&` and `||` have the same precedence and are evaluated from left to right.

> **Thinking Question**
>
> What does `touch a.txt && touch b.txt || touch c.txt || reboot` mean?
>
> If `touch a.txt` fails, which of the following operations is executed?

### dc (Desk Calculator)

Since version 13, FreeBSD has used the bc/dc implementation developed by Gavin D. Howard, which integrates `bc` and `dc` into the same binary, with `dc` accessed through a symbolic link, and no longer follows the traditional preprocessor architecture.

#### Postfix Notation (Reverse Polish Notation, RPN)

Understanding postfix notation is the foundation for using the dc calculator.

From the very beginning of learning mathematics, the commonly used calculation expression is infix notation. For example, to compute the sum of 3 and 4, one writes `3 + 4`, with the operator in the middle of the operands; this is the mathematical expression notation humans are most accustomed to.

In postfix notation, the operator is placed after the operands. For example, if the above expression were changed to postfix notation, it would be written `3 4 +`. If there are multiple operators, the operator is placed after the second operand; the conventional infix expression `3 - 4 + 5` is written `3 4 - 5 +` in postfix notation.

Postfix notation is easier for computers to process and can exploit the stack structure to reduce memory access; it is widely adopted in compiler design and calculator implementations.

For example, the infix expression `5 + ((1 + 2) * 4) - 3` becomes `5 1 2 + 4 * + 3 -` in postfix notation.

The above example can be computed with `dc` by entering the following command in the terminal:

```sh
$ dc -e '5 1 2 + 4 * + 3 - p'
```

Use dc to compute the expression `5 + ((1 + 2) * 4) - 3` and output the result.

The result is `14`.

## Redirecting Input and Output

The UNIX shell also enables users to execute commands, redirect their output, redirect their input, and combine multiple commands to optimize the final output.

Shell redirection is the operation of sending a command's output or input to another command or file. For example, to capture the output of the ls(1) command into a file, you can redirect the output like this:

```sh
$ ls -l > test.txt
```

View the contents of the `test.txt` file:

```sh
total 1
drw-------  2 ykla ykla 2 Apr 28 00:24 test
-rw-r--r--  1 ykla ykla 0 Apr 28 00:43 test.txt

```

At this point, the original contents of the `test.txt` file are cleared first (if the file exists), and then the `ls` command is executed to save the listed directory contents directly into the `test.txt` file.

> **Tip**
>
> Some commands can read input, such as sort(1). To sort the list, you can redirect input like this:

```sh
$ sort < test.txt
-rw-r--r--  1 ykla ykla 0 Apr 28 00:43 test.txt
drw-------  2 ykla ykla 2 Apr 28 00:24 test
total 1
```

The sorted input is displayed on the screen. To redirect that input to another file, you can redirect the output of sort(1) out, as follows:

```sh
$ sort < test.txt > sorted.txt
$ cat sorted.txt
-rw-r--r--  1 ykla ykla 0 Apr 28 00:43 test.txt
drw-------  2 ykla ykla 2 Apr 28 00:24 test
total 1
```

In all the examples above, commands redirect through file descriptors. Every UNIX® system has file descriptors, including standard input (stdin), standard output (stdout), and standard error (stderr). Each descriptor has its purpose; for example, input can be a keyboard or mouse, used to provide input; output can be a screen or paper from a printer; and standard error is used to output diagnostic or error information. All three are regarded as I/O-based file descriptors, sometimes also called streams.

By using these descriptors, the shell allows output and input to be passed between multiple commands and redirected to or read from files. Another redirection method is the pipe operator.

The UNIX® pipe operator `|` allows one command's output to be passed directly or redirected to another program. Simply put, a pipe allows the standard output of one command to be passed as standard input to another command, for example:

```sh
$ cat test.txt | sort | less
-rw-r--r--  1 ykla ykla 0 Apr 28 00:43 test.txt
drw-------  2 ykla ykla 2 Apr 28 00:24 test
total 1
```

In this example, the contents of `test.txt` are sorted, and the output is then passed to less(1). This lets the user browse the output at their own pace and prevents it from scrolling off the screen.

## Shutting Down and Rebooting

Shutdown:

The correct command to shut down and power off is `poweroff`, equivalent to the command `shutdown -p now`.

Reboot:

It is recommended to use `shutdown -r now` to reboot.

> **Note**
>
> Under FreeBSD, `shutdown` can be executed by the root user and members of the operator group, but `reboot` and `halt` are restricted to the root user. When shutdown is executed, it broadcasts a warning message to all logged-in users and creates **/var/run/nologin** 5 minutes before the specified time to prevent new logins (if the shutdown time is less than 5 minutes away, it is created immediately).

> **Tip**
>
> For the differences in the behavior of `reboot`, `halt`, and `poweroff` between FreeBSD and Linux, and the execution flow of the **/etc/rc.shutdown** script at shutdown, see the other relevant chapters.

## References

- FreeBSD Project. make -- maintain program dependencies[EB/OL]. [2026-04-17]. <https://man.freebsd.org/cgi/man.cgi?query=make&sektion=1>. The BSD make manual page, describing the syntax and usage of the build tool.
- FreeBSD Project. grep -- file pattern searcher[EB/OL]. [2026-04-17]. <https://man.freebsd.org/cgi/man.cgi?query=grep&sektion=1>. The manual page of the text-search tool.
- FreeBSD Project. sed -- stream editor[EB/OL]. [2026-04-17]. <https://man.freebsd.org/cgi/man.cgi?query=sed&sektion=1>. The stream-editor manual page.

## Exercises

1. Compare the differences between BSD-style sed/awk/grep and the GNU versions in common options, write a compatibility comparison table, and give a strategy for implementing cross-platform scripts on FreeBSD.
2. Look up the source-code implementation of the `ls` command in FreeBSD (`bin/ls/`), and compare it with `ls` in GNU coreutils in terms of option parsing and output formatting.
3. Write a shell script that uses pipes to combine several FreeBSD base commands (such as `ls`, `grep`, `sort`, and `awk`) to implement a practical system-information summary function.
