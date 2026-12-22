# 8.4 Installing Software from Source with Ports

Ports is FreeBSD's framework for building software from source, suitable for cases where you need to customize compilation options, apply patches, or install software not included in the pkg repository.

## Obtaining Ports

> **Note**
>
> `portsnap` has been removed from the base system since FreeBSD 14.0 and is no longer supported in FreeBSD 15.0. Users migrating from old tutorials should use the Git method described below to obtain Ports.

Using an archive can circumvent the “chicken-and-egg” problem (for example, when you need to install Git, but the system has neither Ports nor a desire to use pkg).

### Using the Ports Archive

The Ports archive can be downloaded from multiple mirror sources; several common source addresses are listed below.

- NJU:

```sh
# fetch https://mirrors.nju.edu.cn/freebsd-ports/ports.tar.gz
```

- Or USTC

```sh
# fetch https://mirrors.ustc.edu.cn/freebsd-ports/ports.tar.gz
```

- Or the official FreeBSD site

```sh
# fetch https://download.freebsd.org/ftp/ports/ports/ports.tar.gz
```

#### Extracting the Ports Archive

After the download is complete, extract the archive to the specified location.

```sh
# tar -zxvf ports.tar.gz -C /usr/ # extract to the /usr/ directory
# rm ports.tar.gz # delete the archive
```

### Obtaining Ports with Git

Git is the recommended way to obtain the Ports source code, and it makes it convenient to manage versions and updates.

#### Installing Git

First install the Git tool so that the source code can be pulled.

Install with pkg:

```sh
# pkg install git
```

#### Shallow-Cloning the Ports Repository (USTC)

The University of Science and Technology of China provides a FreeBSD Ports mirror; a shallow clone can be used to obtain the code quickly.

```sh
# git clone --filter=tree:0 https://mirrors.ustc.edu.cn/freebsd-ports/ports.git /usr/ports
```

> **Note**
>
> `--depth 1` (pulling only the latest log and commit records) imposes a large computational load on the server; please use the `--filter=tree:0` parameter as much as possible.

#### Shallow-Cloning the Ports Repository (Official FreeBSD)

You can also obtain the source code directly from the official FreeBSD repository.

```sh
# git clone --filter=tree:0 https://git.FreeBSD.org/ports.git /usr/ports
```

#### Fully Pulling the Ports Repository (Official FreeBSD) and Specifying a Branch

If you need the complete commit history and all branches, you can do a full clone.

```sh
# git clone https://git.FreeBSD.org/ports.git /usr/ports
```

For a detailed explanation of the quarterly branch and the latest (main) branch, see the other relevant chapters. As needed, you can switch to a specific branch, such as a quarterly branch.

Switch to the `2025Q1` branch:

```sh
# git switch 2025Q1
Updating files: 100% (14323/14323), done.
branch '2025Q1' set up to track 'origin/2025Q1'.
Switched to a new branch '2025Q1'
```

After switching, you can view the local branches to confirm.

View the local branches:

```sh
# git branch
* 2025Q1
  main
```

The Git branch has been switched successfully.

#### Synchronizing and Updating the Ports Git

After obtaining the Ports source code, synchronize and update it regularly to get the latest modifications.

```sh
# cd /usr/ports/ # switch to the target directory
# git pull -p # synchronize and update the upstream Ports (-p/--prune prunes deleted remote branches)
```

If it reports that the local copy has been modified, discard the local modifications and then update:

```sh
# git restore .
# git pull -p
```

#### Appendix: Invalid Certificate Caused by a Time Error

When using Git to pull code, you may encounter SSL certificate problems (errors such as `SSL certificate problem: certificate is not yet valid`); a common cause is an incorrect system time. Synchronizing the system time with `ntpd -q -g pool.ntp.org` resolves it. For detailed instructions, see the other relevant chapters of this book.

## Querying Software Paths with `whereis`

The `whereis` command helps quickly find the paths of a program's executable, source code, and manual pages.

Find the paths of the python executable, source code, and manual pages:

```sh
# whereis python
```

It outputs:

```sh
python: /usr/ports/lang/python
```

## Viewing Package Dependencies

The method for viewing package dependencies is as follows. You can view dependencies whether the software is installed or not.

When the package is already installed:

```sh
# pkg info -d screen
screen-4.9.0_6:
	indexinfo-0.3.1
```

When the package is not yet installed:

```sh
root@ykla:/usr/ports/sysutils/htop # make all-depends-list
/usr/ports/ports-mgmt/pkg
/usr/ports/devel/pkgconf
……(part omitted)……
```

## How to Delete the Current Port's and Its Dependencies' Configuration Files

If you need to clean up previously configured options, you can use the following command to delete the configuration files of the current Port and all its dependencies. This command recursively traverses the dependency tree and clears each Port's `make config` settings one by one, restoring the default build parameters.

```sh
# make rmconfig-recursive
```

## How to Download All Required Packages at Once

To avoid interruptions caused by network problems during compilation, you can first download all required packages at once. `fetch-recursive` recursively fetches the source packages of the main Port and all its dependencies, and works with `BATCH=yes` to skip interactive options.

```sh
# make BATCH=yes fetch-recursive
```

## Software Compiled with Ports Can Also Be Packaged as pkg Packages

Software compiled and installed with Ports can also be packaged into binary packages in pkg format, making it convenient to deploy on other machines and avoid repeated compilation. The packaged file is output to the current directory by default and can be copied to the target machine and installed with `pkg add`.

```sh
# pkg create nginx
```

## Updating FreeBSD Packages/Ports

Before updating, synchronize and update the Ports Git first.

List the outdated Ports:

```sh
# pkg version -l '<'
chromium-127.0.6533.99             <
curl-8.9.1_1                       <
ffmpeg-6.1.2,1                     <
vlc-3.0.21_4,4                     <
w3m-0.5.3.20230718_1               <
```

### Installing portmaster

portmaster is a common Ports update tool that helps manage and update installed software.

- Update installed Ports:

```sh
# cd /usr/ports/ports-mgmt/portmaster && make install clean	# install portmaster
# portmaster -a # automatically upgrade all software
# portmaster screen # upgrade a single piece of software
```

To skip interactive confirmation, use options similar to BATCH=yes, `-a -G --no-confirm`:

```sh
# portmaster -a -G --no-confirm
```

### Viewing Port Dependencies

Before updating software, you can first view the Port's dependencies to understand which software the update will affect.

```sh
# portmaster sysutils/htop  --show-work

===>>> Port directory: /usr/ports/sysutils/htop

===>>> Starting check for all dependencies
===>>> Gathering dependency list for sysutils/htop from ports

===>>> Installed devel/autoconf
===>>> Installed devel/automake
===>>> NOT INSTALLED		devel/libtool
===>>> NOT INSTALLED		devel/pkgconf
===>>> NOT INSTALLED		lang/python311
===>>> Installed ports-mgmt/pkg
```

### References

For more information, see the following official documentation.

- FreeBSD Project. portmaster -- manage your ports without external databases or languages[EB/OL]. [2026-03-25]. <https://man.freebsd.org/cgi/man.cgi?query=portmaster&sektion=8>. The complete description of the Ports management tool that requires no external database.

## Setting Ports Build Options Globally

The FreeBSD Ports framework supports global control of build options and dependencies in **/etc/make.conf**.

### How to Globally Disable MySQL

If you do not want to use MySQL-related options, you can disable it in the global configuration.

```sh
# echo "OPTIONS_UNSET+= MYSQL" >> /etc/make.conf
```

For the complete OPTIONS list, see <https://cgit.freebsd.org/ports/tree/Mk/bsd.port.mk>. For the complete DEFAULT_VERSIONS list, see <https://cgit.freebsd.org/ports/tree/Mk/bsd.default-versions.mk>.

## Appendix: Port Installation Examples

### Installing python3

Now take installing python3 as an example to demonstrate how to compile and install software with Ports.

```sh
# cd /usr/ports/lang/python
# make BATCH=yes install clean
```

Here `BATCH=yes` (batch) means building with the default parameters.

### How to Configure All Required Dependencies

Before compiling software, you sometimes need to set the configuration options of all dependencies first.

```sh
# make config-recursive
```

### How to Install Dependencies with pkg

To save compilation time, you can use pkg to install the required dependencies and use Ports only to compile the package itself.

Do not use Ports to compile the dependencies; use Ports only to compile the package itself:

```sh
# make install-missing-packages
```

The example uses `chinese/fcitx`:

```sh
# cd /usr/ports/chinese/fcitx
# make install-missing-packages
Updating FreeBSD repository catalogue...
FreeBSD repository is up to date.
Updating FreeBSD-base repository catalogue...
FreeBSD-base repository is up to date.
All repositories are up to date.
Updating database digests format: 100%
The following 2 package(s) will be affected (of 0 checked):

New packages to be INSTALLED:
	e2fsprogs-libuuid: 1.47.1 [FreeBSD]
	enchant2: 2.2.15_5 [FreeBSD]

Number of packages to be installed: 2

94 KiB to be downloaded.

Proceed with this action? [y/N]:
```

## Troubleshooting and Loose Ends

### `autoconf-2.72 Invalid perl5 version 5.42.`

This can also be understood as errors of the “xxx-yy Invalid zz version aa” kind.

Example: when installing openjdk21 with Ports, the error is as follows:

```sh
[root@Server /usr/ports/java/openjdk21]# make install clean
===> openjdk21-21.0.4+7.1 depends on executable: zip - found
===> openjdk21-21.0.4+7.1 depends on package: autoconf>0 - not found ①
===> autoconf-2.72 Invalid perl5 version 5.42. ②
*** Error code 1

Stop.
make[1]: stopped in /usr/ports/devel/autoconf
*** Error code 1

Stop.
make: stopped in /usr/ports/java/openjdk21
```

Observing the whole flow, openjdk21 depends on autoconf, but it is not installed in the system. So the dependencies of autoconf are looked up recursively, revealing that autoconf depends on perl5; combined with ②, perl5 already exists in the system, but it reports `Invalid version`, meaning the perl5 version does not meet the requirement.

This problem generally requires updating Ports first, then updating the perl5 version through `pkg install -f perl5` or `pkg upgrade`.

#### References

- FreeBSD Forums. Invalid perl5 version 5.32[EB/OL]. [2026-03-25]. <https://forums.freebsd.org/threads/invalid-perl5-version-5-32.77628/>. The same problem as above occurred.
