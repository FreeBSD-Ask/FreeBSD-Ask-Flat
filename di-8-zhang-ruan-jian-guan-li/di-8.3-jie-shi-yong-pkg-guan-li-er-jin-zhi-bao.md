# 8.3 Managing Binary Packages with pkg

FreeBSD's binary package manager is currently pkg (formerly pkgng); the name comes from the English word “Package,” short for software package.

## Installing the pkg Package Manager

> **Tip**
>
> To avoid backward-compatibility problems, the pkg(8) tool is not preinstalled in the base system.

The base system does not include pkg by default; you need to download and install pkg first:

```sh
# pkg # type pkg and press Enter
The package management tool is not yet installed on your system. # pkg is not yet installed
Do you want to fetch and install it now? [y/N]: y # type y and press Enter to confirm installation
Bootstrapping pkg from pkg+https://pkg.FreeBSD.org/FreeBSD:14:amd64/quarterly, please wait... # observe here: the source called by default is the quarterly branch
Verifying signature with trusted certificate pkg.freebsd.org.2013102301... done
Installing pkg-1.21.3...
Extracting pkg-1.21.3: 100%
pkg: not enough arguments # this error says arguments are missing, but it only serves to install the pkg itself; ignore it
Usage: pkg [-v] [-d] [-l] [-N] [-j <jail name or id>|-c <chroot path>|-r <rootdir>] [-C <configuration file>] [-R <repo config dir>] [-o var=value] [-4|-6] <command> [<args>]

For more information on available commands and options see 'pkg help'.
```

> **Tip**
>
> If it stays at `Bootstrapping pkg from ……, please wait...` for a long time, press **Ctrl + C** to interrupt the process and switch to a domestic source before retrying.

> **Tip**
>
> If it reports `00206176BC680000:error:0A000086:SSL routines:tls_post_process_server_certificate:certificate verify failed:/usr/src/crypto/openssl/ssl/statem/statem_clnt.c:1890:` (SSL certificate verification failure), calibrate the time first.

> ```sh
> # ntpd -q -g pool.ntp.org # synchronize the system time using pool.ntp.org
> ```
>
>> **Thinking Question**
>>
>> Against the background of the widespread use of SSL, any network problem always requires checking whether the local time is correct. Yet users often overlook this (sometimes it is even caused by a damaged encryption module in the CPU), and in most cases the error message is extremely unclear. Please think about how to solve this problem.

## Installing Software with pkg

> **Tip**
>
> If you need to check the specific situation of a software package in FreeBSD, you can use a search engine to search “freebsd ports package name,” or look it up directly on [FreshPorts](https://www.freshports.org/).

Take installing Chromium as an example:

```sh
$ pkg ins chromium # install the chromium browser with regular-user privileges
pkg: Insufficient privileges to install packages
```

“Insufficient privileges to install packages” means “insufficient privileges to install packages.”

Try again:

```sh
$ su # escalate privileges to root; this regular user must be in the wheel group
Password: # enter the root account password here!
# pkg ins chromium # install chromium again
Updating FreeBSD repository catalogue...
Fetching data.pkg: 100%   10 MiB 768.6kB/s    00:14
Processing entries: 100%
FreeBSD repository update completed. 36822 packages processed.
Updating FreeBSD-kmods repository catalogue...
Fetching data.pkg: 100%   31 KiB  32.3kB/s    00:01
Processing entries: 100%
FreeBSD-kmods repository update completed. 213 packages processed.
All repositories are up to date.
The following 6 package(s) will be affected (of 0 checked): # 6 packages will be affected

New packages to be INSTALLED:
        chromium: 142.0.7444.162 [FreeBSD]
        dconf: 0.49.0 [FreeBSD]
        harfbuzz-icu: 10.3.0 [FreeBSD]
        jsoncpp: 1.9.6_1 [FreeBSD]
        sndio: 1.10.0_1 [FreeBSD]
        speex: 1.2.1_1,1 [FreeBSD]

Number of packages to be installed: 6

The process will require 463 MiB more space.
127 MiB to be downloaded.

Proceed with this action? [y/N]: # enter y here and press Enter to install
```

> **Thinking Question**
>
>> [Add Concurrent Downloads of Multiple Packages](https://github.com/freebsd/pkg/issues/1628)
>
> As can be seen, pkg supports neither parallel download nor parallel installation. Read the source code, try to solve this problem, and submit a PR.

You may encounter this situation:

```sh
# pkg ins chromium  # install the Chromium browser
Updating FreeBSD repository catalogue.
Fetching meta.conf: 100%    179 B   0.2kB/s    00:01
Fetching data.pkg: 100%   10 MiB   2.7MB/s    00:04
Processing entries: 100%
FreeBSD repository update completed. 36804 packages processed.
Updating FreeBSD-kmods repository catalogue...
FreeBSD-kmods repository is up to date.
All repositories are up to date.
pkg: No packages available to install matching 'chromium' have been found in the repositories
```

“pkg: No packages available to install matching 'chromium' have been found in the repositories” means “pkg: no installable package matching chromium was found in the repositories.”

If it showed “FreeBSD repository update completed. 36804 packages processed.” earlier, the current software source is usable; it is just that the `chromium` package cannot be found.

This is the manifestation of the lack of “atomic updates” discussed below.

In addition, even if the system has i18n set up, pkg's output is still in English.

> **Thinking Question**
>
>> [Is it possible to add i18n multilingual support using po files?](https://github.com/freebsd/pkg/issues/2421)
>>
>> The FreeBSD base system does not have gettext, so there is no plan to do so; if a usable libintl kit appears in pkg later, it may be reconsidered.
>
> Read the pkg source code, locate the source of the problem, try to solve this problem, and submit a PR to make pkg support i18n.

## Updating Software with pkg

```sh
# pkg upgrade
```

An error appears: `You must upgrade the ports-mgmt/pkg port first` (the pkg itself must be updated first).

Solution (prefer upgrading through pkg itself, or compiling through Ports):

```sh
# pkg bootstrap -f      # force-reinstall pkg from the remote repository, without going through Ports
```

Or:

```sh
# cd /usr/ports/ports-mgmt/pkg
# make deinstall
# make install
```

## Viewing All Installed Software

```sh
# pkg info
```

## Uninstalling Software

`pkg delete` by default automatically adds packages whose dependencies cannot be satisfied to the deletion list and does not break dependencies; dependency checking is skipped only when the `-f` parameter is used. If you need to clean up “leaf” packages no longer depended on by other packages, install `pkg_rmleaves`, or use the built-in command `pkg autoremove` to remove automatically installed packages that no longer have dependencies.

```sh
# pkg install pkg_rmleaves
```

Or

```sh
# cd /usr/ports/ports-mgmt/pkg_rmleaves/
# make install
```

### How to Uninstall All Third-Party Software You Installed Yourself?

```sh
# pkg delete -fa # with the parameter f, the pkg package manager itself is also uninstalled, because pkg is also software the user initially installed
Checking integrity... done (0 conflicting)
Deinstallation has been requested for the following 87 packages (of 0 packages in the universe):

Installed packages to be REMOVED:
	alsa-lib: 1.2.12
	brotli: 1.1.0,1
	curl: 9.8.0
……(part omitted)……
	pcre2: 10.43
	perl5: 5.36.3_1
	pkg: 1.21.3   # with the parameter -f, pkg itself is also deleted, because pkg is also software the user initially installed
	png: 1.6.43
	xorg-fonts-truetype: 7.7_1
	xorgproto: 2024.1
	zstd: 1.5.6

Number of packages to be removed: 87

The operation will free 825 MiB.

Proceed with deinstalling packages? [y/N]: # enter y and press Enter to complete the uninstallation
```

#### References

- FreeBSD Project. pkg delete -- deletes packages from the database and the system[EB/OL]. [2026-03-25]. <https://man.freebsd.org/cgi/man.cgi?query=pkg-delete&sektion=8>. Provides the detailed specification and parameter description of the pkg command for deleting packages.
- FreeBSD Project. pkg(7) -- a utility for manipulating packages[EB/OL]. [2026-04-17]. <https://man.freebsd.org/cgi/man.cgi?query=pkg&sektion=7>. The FreeBSD package-management tool manual page.

## Listing the Files Installed by a pkg Package

> **Tip**
>
> The pkg download path is **/var/cache/pkg/**.

```sh
/
└── var/
    └── cache/
        └── pkg/ # the pkg download path
```

> **Note**
>
> Only the files of installed packages can be listed; this command cannot be used for packages that are not installed.

```sh
# pkg info -l xrdp
xrdp-0.10.2_2,1:
	/usr/local/bin/xrdp-dis
	/usr/local/bin/xrdp-dumpfv1
	/usr/local/bin/xrdp-genkeymap
	/usr/local/bin/xrdp-keygen
	/usr/local/bin/xrdp-sesadmin
	/usr/local/bin/xrdp-sesrun
	/usr/local/etc/pam.d/xrdp-sesman
	/usr/local/etc/rc.d/xrdp
	……(part omitted)……
```

## Finding Missing `.so` Files (for the Linux Compatibility Layer)

> **Warning**
>
> This section addresses only the problem of missing `.so` files in the Linux compatibility layer. If you encounter such a problem on FreeBSD, you should first update the system, then update the software sources and the software.

### Installing pkg-provides

```sh
# pkg install pkg-provides
```

Or:

```sh
# cd /usr/ports/ports-mgmt/pkg-provides/
# make install clean
```

### Configuring and Using pkg-provides

- View the configuration instructions:

```sh
# pkg info -D pkg-provides
```

Directory structure:

```sh
/usr/local/
├── etc/
│   └── pkg.conf # pkg configuration file
└── lib/
    └── pkg/ # pkg plugin directory
```

- Edit the **/usr/local/etc/pkg.conf** file, find a blank line, and write:

```ini
PKG_PLUGINS_DIR = "/usr/local/lib/pkg/";
PKG_ENABLE_PLUGINS = true;
PLUGINS [ provides ];
```

- Run `pkg plugins`:

```sh
# pkg plugins
NAME       DESC                                          VERSION
provides   A plugin for querying which package provides a particular file 0.7.4
```

- Refresh the database:

```sh
# pkg provides -u
Fetching provides database: 100%   19 MiB   6.6MB/s    00:03
Extracting database....success
```

### Example: Finding `libxcb-icccm.so.4`

```sh
# pkg provides libxcb-icccm.so.4
Name    : xcb-util-wm-0.4.2
Comment : Framework for window manager implementation
Repo    : FreeBSD
Filename: usr/local/lib/libxcb-icccm.so.4.0.0
          usr/local/lib/libxcb-icccm.so.4
```

## Troubleshooting and Loose Ends

### Cannot Find in pkg the Packages Mentioned in This Book

When installing packages explicitly mentioned in the textbook with pkg and being told they do not exist, the reasons can generally be summarized into the following two:

- Case one: the Port does not actually exist in Ports. Possible reasons include an error in the textbook content, the Port having been removed from the Ports collection, or the Port having been renamed.
- Case two: the Port does exist in Ports, but FreeBSD's pkg packages are built periodically (in sync with Ports' own updates), so there is often a temporary lack of the corresponding pkg binary package.

For the specific reason, it is recommended to check <https://www.freshports.org/>; it shows the software package's dependencies and the build status of the pkg package.

This book generally also lists the Ports installation method; for example, to look up the Port **x11/budgie**, the method is: visit <https://www.freshports.org/x11/budgie/> directly.

If the Port exists in Ports but is temporarily not in pkg, waiting 7–14 days is usually enough (packages that fail to build are automatically reported to the maintainer). If you want to install and use it immediately, use Ports.

### `ld-elf.so.1: Shared object "libmd.so.6" not found, required by "pkg"`

This problem is usually caused by the software source not having synchronized in time with changes to the base system's ABI.

For an ordinary RELEASE, updating the system resolves it. For a CURRENT/STABLE system, recompiling `pkg` resolves it.

#### RELEASE

First switch to the latest source, then reinstall pkg with the pkg package from the software source:

```sh
# pkg-static bootstrap -f  # force-initialize the pkg package manager
```

If that does not work, then:

```sh
# freebsd-update fetch        # download available FreeBSD updates
# freebsd-update install      # install the downloaded FreeBSD updates
# pkg-static update -f        # force-update the local package-repository index
# pkg-static upgrade -f pkg   # force-upgrade the pkg tool itself
```

#### CURRENT/STABLE

```sh
# pkg-static delete -f pkg # force-uninstall the current pkg
# cd /usr/ports/ports-mgmt/pkg # switch directory
# make BATCH=yes install clean # reinstall pkg using Ports
```

### `pw: user 'package' disappeared during update`

Example problem:

```sh
[1/1] Installing package…
===> Creating groups.
Creating group 'package' with gid '000'.
===> Creating users
Creating user 'package' with uid '000'.
pw: user 'package' disappeared during update
pkg: PRE-INSTALL script failed
```

The cause is that the user database is not synchronized.

Update the password database according to **/etc/master.passwd**:

```sh
# /usr/sbin/pwd_mkdb -p /etc/master.passwd
```

### `Shared object "x.so.x" not found, required by "xxx"`

This problem usually occurs because the ABI is broken; updating resolves it.

Install `bsdadminscripts2` with pkg:

```sh
# pkg install bsdadminscripts2
```

Or install `bsdadminscripts2` with Ports:

```sh
# cd /usr/ports/ports-mgmt/bsdadminscripts2/
# make install clean
```

Check whether the dynamic-library dependencies of the installed packages are complete:

```sh
# pkg_libchk
doxygen-1.9.6_1,2: /usr/local/bin/doxygen misses libmd.so.6
jbig2dec-0.20_1: /usr/local/bin/jbig2dec misses libmd.so.6
jbig2dec-0.20_1: /usr/local/lib/libjbig2dec.so misses libmd.so.6
```

According to the above package list, recompile them one by one with Ports (RELEASE can update directly with `pkg`).

#### Appendix: Additional Uses of `bsdadminscripts2` and References

- lonkamikaze. BSD Administration Scripts II[EB/OL]. [2026-03-25]. <https://github.com/lonkamikaze/bsda2>. Provides a set of FreeBSD system-administration helper tools, including functions such as package-integrity checking.

If PkgBase is used, `bsdadminscripts2` can **check the integrity of the system** and find which system files have been tampered with.

Verify the integrity and consistency of the installed packages:

```sh
# pkg_validate
FreeBSD-pkg-bootstrap-15.snap20241004232339: checksum mismatch for /etc/pkg/FreeBSD.conf
FreeBSD-runtime-15.snap20241004232339: checksum mismatch for /etc/group
FreeBSD-runtime-15.snap20241004232339: checksum mismatch for /etc/master.passwd
```

- `bsdadminscripts2` can also find outdated software on the current system:

```sh
# pkg_version -ql\<
akonadi-23.08.5_1
build2-0.17.0
chromium-128.0.6613.137
```

### `Newer FreeBSD version for package pkg`

Example problem:

```sh
Newer FreeBSD version for package pkg:
To ignore this error set IGNORE_OSVERSION=yes
- package: 1402843
- running kernel: 1400042
Ignore the mismatch and continue? [y/N]:
```

This usually happens on systems that have lost security support or on CURRENT/STABLE branch systems; it does not affect use, and entering `y` is enough.

To solve it at the root, uninstall pkg and install `ports-mgmt/pkg` from Ports; or update the entire system from source.

If you only need to hide this prompt, just write `IGNORE_OSVERSION=yes` into the **/etc/make.conf** file as prompted (create the file if it does not exist).

### `pkg: An error occurred while fetching package: No error`

Run `certctl rehash` with root privileges to refresh the certificates.

See: pkg(8): “An error occurred while fetching package: No error”[EB/OL]. [2026-03-26]. <https://forums.freebsd.org/threads/pkg-8-an-error-occured-while-fetching-package-no-error.96761/>.

## Appendix: The Difficulty and Current State of Atomic Updates for FreeBSD Packages

The software sources of FreeBSD mirror sites (whether official or unofficial) exhibit the following typical phenomena:

- Once a Port is updated, the pkg binary package derived from that Port is immediately withdrawn from the software source, until the next build produces a new pkg package, rather than retaining the old-version package;
- As soon as a new build starts, the old-version packages are immediately deleted from the pkg software source, until new-version pkg packages are built.

A feasible solution is to lock the packages at a fixed version stage (such as the quarterly branch), not update them for the time being, and switch versions directly.

The problem is that Port updates are irregular, and complex dependency relationships may trigger chain problems. Those who are able can try to propose new views and suggestions and feed them back below or to the [FreeBSD Forum](https://forums.freebsd.org/).

> **Thinking Question**
>
> - Related discussion [the disappearing pkg issue](https://www.reddit.com/r/freebsd/comments/1nlnwtd/the_disappearing_pkg_issue/)
> - The pkg project is at [freebsd/pkg](https://github.com/freebsd/pkg)
> - The build system for pkg packages is at [Poudriere](https://github.com/freebsd/poudriere)
>
> Try: help the FreeBSD project implement atomic updates for pkg binary packages?

## Exercises

1. Read the pkg source code, locate where parallel download and installation are implemented, try to add a parallel-download feature, and verify whether it can significantly improve installation speed.
2. Choose the atomic-update problem of pkg, design an experimental scheme, reproduce the problem, and propose a feasible solution.
3. Add i18n support to pkg.
