# 8.1 An Overview of the FreeBSD Package Manager

## Software Source Overview

FreeBSD provides several types of software sources, each serving different system components and software-installation needs.

For readers familiar with Linux distributions, FreeBSD's package-management scheme can be compared to a combination of the package managers of two major Linux distributions:

- Arch Linux: Pacman corresponds to pkg (both uphold the KISS philosophy).
- Gentoo Linux: Portage corresponds to Ports (Portage itself borrowed from Ports).

`pkg install` can be abbreviated as `pkg ins`; the same applies to other commands.

The overall architecture of the FreeBSD software-management system is as follows:

![FreeBSD Software-Management System](../.gitbook/assets/freebsd-update-src.png)

The following table summarizes the basic information about each type of software source:

| Software source | Introduction | Notes |
| --------------- | ------------ | ----- |
| pkg | A package manager similar to those of traditional Linux, used to install binary packages | No configuration is needed if you do not need to install software in binary form. `pkg` is not installed by default; entering `pkg` and pressing Enter prompts installation. **All pkg packages except PkgBase are actually built directly from Ports** |
| Ports framework | Fetches the Port source-code directories (it does not contain the source code itself, only the description files, patch sets, and Makefiles for third-party software). Ports is the collection of Ports, maintained uniformly in the `freebsd-ports` repository | Gentoo's package manager Portage (the command is `emerge`) borrowed exactly from this, used to help users compile and install third-party software from source. In other words, Ports (the Port collection) is similar to Gentoo's [ebuild database](https://mirrors.ustc.edu.cn/help/gentoo.html) |
| Ports source | The Makefile in a Port defines the addresses of several software source packages; this software source is used to fetch those source codes (because fetching from the official upstream is sometimes slow) | Equivalent to Gentoo's [Distfiles source](https://mirrors.ustc.edu.cn/help/gentoo.html). If you do not need to compile software from source, you can leave it unconfigured |
| freebsd-update | Used to update the base system (kernel + user space) | Supports ALPHA, BETA, RC, and RELEASE versions; the STABLE/CURRENT branches do not provide binary updates |
| PkgBase | Packages the FreeBSD base system (kernel + user space) into pkg packages and manages the base system with pkg(8); it is a new way FreeBSD provides to install and update the base system | Introduced as a technical preview in FreeBSD 15.0: virtual machines and cloud images use PkgBase by default, while physical machines still use the traditional method by default. 14.x can be manually enabled for evaluation and testing. During installation you can choose to use PkgBase (the FreeBSD-base source) in bsdinstall(8); the original freebsd-update(8) and distribution-set methods remain supported during the 15.x lifecycle (they are planned to be removed in FreeBSD 16, when PkgBase will become the standard method). Use `pkg upgrade` for base-system upgrades/maintenance. For production environments, continue to evaluate its stability. You need to configure the FreeBSD-base source (see below). See the [PkgBase Wiki](https://wiki.freebsd.org/PkgBase). PkgBase is actually built from the `freebsd-src` repository and is completely unrelated to Ports. The FreeBSD base system is always self-contained, independent of Ports |
| kernel modules (kmods) | The kernel-module source (including wireless network-card drivers, Ethernet-card drivers, DRM graphics drivers, etc.), used to solve ABI incompatibility problems that may exist between minor versions | See: Possible solution to the drm-kmod kernel mismatch after upgrade from Bapt[EB/OL]. [2026-03-26]. <https://forums.freebsd.org/threads/possible-solution-to-the-drm-kmod-kernel-mismatch-after-upgrade-from-bapt.96058/#post-682984>, CFT: repository for kernel modules[EB/OL]. [2026-03-26]. <https://lists.freebsd.org/archives/freebsd-ports/2024-December/006997.html>. You can use the `fwget` command to automatically install the required firmware |
| FreeBSD (pub) | Provides ISO installation images, documentation, development materials, and `snapshots`, greatly helpful for system installation, system rescue, and development reference | The Pub here refers to the official <https://ftp.freebsd.org/pub/FreeBSD/>. Its nature is similar to an ordinary mirror-distribution repository, of the same type as debian-cd, ubuntu-releases, and so on. Currently known mirrors that fully sync the FreeBSD (pub) source: <https://mirrors.nju.edu.cn/freebsd>. It provides the complete directory structure (such as `snapshots`, `development`) and updates fairly promptly; see: FreeBSD.org ftp server[EB/OL]. [2026-03-26]. <https://ftp.freebsd.org/pub/FreeBSD/> directory structure |

## Understanding pkg's quarterly Branch and Rolling latest Branch

FreeBSD's pkg is divided into two sources: the quarterly branch (built from the XXXXQY branch of Ports) and the latest branch (rolling updates, built from the main branch of Ports). quarterly is currently FreeBSD's default pkg software branch.

```sh
# git clone https://git.FreeBSD.org/ports.git /usr/ports # clone the FreeBSD Ports repository into /usr/ports
Cloning into '/usr/ports'...
remote: Enumerating objects: 6715646, done.
remote: Counting objects: 100% (936/936), done.
remote: Compressing objects: 100% (120/120), done.
remote: Total 6715646 (delta 923), reused 816 (delta 816), pack-reused 6714710 (from 1)
Receiving objects: 100% (6715646/6715646), 1.50 GiB | 10.26 MiB/s, done.
Resolving deltas: 100% (4065984/4065984), done.
Updating files: 100% (168004/168004), done.
root@ykla:/home/ykla # cd /usr/ports/ # switch to the git Ports path
root@ykla:/usr/ports # git branch -a # list all local branches
* main
  remotes/origin/2014Q1
  remotes/origin/2014Q2
  remotes/origin/2014Q3
  remotes/origin/2014Q4

     ……(part omitted)……

  remotes/origin/2025Q2
  remotes/origin/2025Q3
  remotes/origin/2025Q4
  remotes/origin/HEAD -> origin/main # it can be seen that main is the default branch
  remotes/origin/main
root@ykla:/usr/ports # git for-each-ref --sort=-committerdate --format='%(committerdate:short) %(authorname) %(refname:short) %(objectname:short)' refs/remotes/ # list all branches with the last committer and time ①
2025-10-24 Hiroki Tagato origin be5283280c16
2025-10-24 Hiroki Tagato origin/main be5283280c16
2025-10-23 Colin Percival origin/2025Q4 060d3d65fcbb
2025-10-14 Bryan Drewery origin/2025Q3 9f09f84b2dd5
2025-07-01 FiLiS origin/2025Q2 c339266c40e5

  ……(part omitted)……

2015-07-23 Palle Girgensohn origin/2015Q2 7d7c2271f6c9
2015-04-09 Alonso Schaich origin/2015Q1 5bd325869bde
2014-10-01 Bryan Drewery origin/2014Q3 a0ccd6f83108
2014-06-28 Thomas Zander origin/2014Q2 a3377806e58e
2014-03-29 Lars Engels origin/2014Q1 5f4d6e1d6b07
root@ykla:/usr/ports # git merge-base origin/main origin/2025Q4 # find the nearest common-ancestor commit of the two branches
6c256c6adb790f0588b920d41a5fe4dfa550079f
root@ykla:/usr/ports # git branch -r --contains 6c256c6adb790f0588b920d41a5fe4dfa550079f # list which remote branches contain this commit in their history ②
  origin/2025Q4
  origin/HEAD -> origin/main
  origin/main
root@ykla:/usr/ports # for branch in $(git branch -r | grep -v HEAD); do # check when the branches were created ③
>   mb=$(git merge-base origin/main $branch)
>   date=$(git show -s --format='%ci' $mb)
>   echo "$branch created around $date"
> done

origin/2014Q1 created around 2013-12-16 08:00:15 +0000
origin/2014Q2 created around 2014-04-01 12:02:40 +0000
origin/2014Q3 created around 2014-07-01 10:13:26 +0000
origin/2014Q4 created around 2014-10-01 06:43:32 +0000
origin/2015Q1 created around 2015-01-01 14:35:03 +0000
origin/2015Q2 created around 2015-04-01 12:19:37 +0000
origin/2015Q3 created around 2015-07-01 12:12:08 +0000
origin/2015Q4 created around 2015-10-01 19:24:12 +0000

……(part omitted)……

origin/2024Q4 created around 2024-10-07 20:46:12 +0200
origin/2025Q1 created around 2025-01-05 11:22:53 +0100
origin/2025Q2 created around 2025-04-01 12:58:51 +0200
origin/2025Q3 created around 2025-07-01 22:32:34 +0300
origin/2025Q4 created around 2025-10-01 21:27:17 +0200
origin/main created around 2025-10-24 12:43:02 +0900
```

The content of quarterly is cut from the main branch (latest); a new branch is released every January, April, July, and October ③ (cut from the main branch at a specific point in time ①), in the form `2024Q3`, `2025Q1`. This is to make it convenient to pull the needed branch directly via git, but the Ports management team (portmgr) maintains only the latest branch, and old branches no longer accept any merges. ②

quarterly is actually similar to Debian's Stable version, where Stable here means not only “stable” but also “fixed.” It is necessary to distinguish the two words “stable” and “fixed”:

According to [Merriam-Webster](https://www.merriam-webster.com/dictionary/stable) and the [Cambridge Dictionary](https://dictionary.cambridge.org/us/dictionary/english/stable), Stable has the meaning “fixed.” Consulting *Modern Chinese Dictionary (7th Edition)*, page 1374, the first definition of “stable” (稳定) is “adjective: steady and secure, without change”; page 470 gives “fixed” (固定) as “verb: not changing or not moving (as opposed to 'flowing').” Therefore, “fixed” is a means to achieve “stable,” and “stable” is an end.

> **Tip**
>
> Debian achieves **stability** by **fixing** package versions and accepting only security updates, not feature updates. Its software sources are **fixed**—Debian also has branches such as testing. Common distributions achieve the **Stable** version by **fixing** software. Because these packages have already gone through testing and development across multiple branches from unstable (that is, sid, on which Ubuntu is based) to testing, the packages are naturally fairly **stable**. During the system lifecycle of the **Stable** version, virtually no software receives major-version updates or feature updates.

The quarterly branch is similar to Debian's Stable version: it fixes package versions and accepts only security updates and bug fixes, providing a predictable and stable user experience. No feature updates are ever backported to the quarterly branch.

> **Note**
>
> Not all sources provide `quarterly` and `latest`.

### References

- FreeBSD Project. Ports/QuarterlyBranch[EB/OL]. [2026-03-25]. <https://wiki.freebsd.org/Ports/QuarterlyBranch>. Explains the creation rules and maintenance strategy of the Ports quarterly branches.
- FreeBSD Project. pkg -- package manager[EB/OL]. [2026-04-17]. <https://man.freebsd.org/cgi/man.cgi?query=pkg&sektion=8>. The FreeBSD package-manager manual page.
- Debian. DebianStability[EB/OL]. [2026-03-26]. <https://wiki.debian.org/DebianStability>. That is, the meaning of stable.
- Debian. Chapter 3. Choosing a Debian distribution[EB/OL]. [2026-03-26]. <https://www.debian.org/doc/manuals/debian-faq/choosing.en.html#s3.1.1>. According to this, it actually means fixed.
- Debian. Choosing a Debian release[EB/OL]. [2026-03-26]. <https://www.debian.org/doc/manuals/debian-faq/choosing.zh-cn.html>. The Chinese version of Chapter 3.
- Debian. 2.2. Are there package upgrades in “stable”?[EB/OL]. [2026-03-26]. <https://www.debian.org/doc/manuals/debian-faq/getting-debian.en.html#updatestable>. This points out that the software receives no feature updates.
- FreeBSD Project. pkg.freebsd.org[EB/OL]. [2026-03-26]. <https://pkg.freebsd.org/>. Not all architectures provide a pkg source either; this is related to the platform-support tier.

## An Overview of Ports and Port

### The History of Ports

Ports is a framework for building software from source (it also supports closed-source binary packages). The framework was created by Jordan K. Hubbard (<jkh@FreeBSD.org>) and was first publicly released in August 1994.

```sh
# git log --reverse --max-parents=0 --pretty=format:"commit: %h%nAuthor: %an%nDate: %ci%n%n%B" # view the repository's first commit
commit: d27f048e966a
Author: Jordan K. Hubbard
Date: 1994-08-21 13:12:57 +0000

Commit my new ports make macros.  Still not 100% complete yet by any means
but fairly usable at this stage.
Submitted by:   jkh
```

“Submitted the new make macros written for Ports. Although far from complete, they are already usable at this stage.”

> **Tip**
>
> The above example shows: for open-source projects, no matter which version-control system is used, preserving complete commit records is very important.

NetBSD and OpenBSD also use Ports, but their implementations are not interchangeable.

#### References

- FreeBSD-Ports-Announce. Happy 20th birthday FreeBSD ports tree![EB/OL]. (2014-08)[2026-03-25]. <https://lists.freebsd.org/pipermail/freebsd-ports-announce/2014-August/000088.html>. Commemorates the 20th anniversary of the birth of FreeBSD Ports, reviewing its historical evolution and development.

### The Meaning of Ports and Port

The collection of files related to one piece of software (patch files, checksums, Makefile, etc.) is called a Port, and the collection of all Ports (ported software) is the Ports Collection or Ports Tree, abbreviated as Ports. From the perspective of terminology definitions, a Port refers to the porting build configuration of a single piece of software, while Ports refers to the entire collection of ported software.

Project structure

```sh
/usr/
└── ports/ # the Ports directory
    ├── accessibility/ # category directory
    ├── arabic/
    ├── archivers/
    ├── astro/
    ├── audio/
    ├── benchmarks/
    ├── biology/
    ├── cad/
    ├── chinese/
    ├── comms/
    ├── converters/
    ├── databases/ # the database category
    │   ├── postgresql18-server/ # an example single Port
    │   │   ├── Makefile # the main file
    │   │   ├── distinfo # the checksum file
    │   │   ├── pkg-descr # the software description
    │   │   ├── files/ # the patch-file directory
    │   │   └── pkg-plist-* # the installed-file list
    │   └── ……other Ports……
    ├── deskutils/
    ├── devel/
    ├── dns/
    ├── editors/
    ├── emulators/
    ├── filesystems/
    ├── finance/
    ├── french/
    ├── ftp/
    ├── games/
    ├── german/
    ├── graphics/
    ├── hebrew/
    ├── hungarian/
    ├── irc/
    ├── japanese/
    ├── java/
    ├── korean/
    ├── lang/
    ├── mail/
    ├── math/
    ├── misc/
    ├── multimedia/
    ├── net/
    ├── net-im/
    ├── net-mgmt/
    ├── net-p2p/
    ├── news/
    ├── polish/
    ├── portuguese/
    ├── print/
    ├── russian/
    ├── science/
    ├── security/
    ├── shells/
    ├── sysutils/
    ├── textproc/
    ├── ukrainian/
    ├── vietnamese/
    ├── www/
    ├── x11/
    ├── x11-clocks/
    ├── x11-drivers/
    ├── x11-fm/
    ├── x11-fonts/
    ├── x11-servers/
    ├── x11-themes/
    ├── x11-toolkits/
    ├── x11-wm/
    ├── ports-mgmt/
    ├── Mk/
    ├── Templates/
    ├── Tools/
    ├── Keywords/
    ├── distfiles/ # the downloaded-source directory
    ├── COPYRIGHT
    ├── GIDs
    ├── UIDs
    ├── README
    ├── CHANGES
    ├── MOVED
    ├── UPDATING
    ├── Makefile
    └── CONTRIBUTING.md
```

View the Ports framework structure:

```sh
$ cd /usr/ports # switch to /usr/ports
$ ls # list all files in this directory  ①
accessibility	COPYRIGHT	GIDs		misc		README		www
arabic		databases	graphics	Mk		russian		x11
archivers	deskutils	hebrew		MOVED		science		x11-clocks
astro		devel		hungarian	multimedia	security	x11-drivers
audio		dns		irc		net		shells		x11-fm
benchmarks	editors		japanese	net-im		sysutils	x11-fonts
biology		emulators	java		net-mgmt	Templates	x11-servers
cad		filesystems	Keywords	net-p2p		textproc	x11-themes
CHANGES		finance		korean		news		Tools		x11-toolkits
chinese		french		lang		polish		UIDs		x11-wm
comms		ftp		mail		ports-mgmt	ukrainian
CONTRIBUTING.md	games		Makefile	portuguese	UPDATING
converters	german		math		print		vietnamese
$ ls databases/ # switch to the databases category directory
adminer						php-xapian
adodb5						php81-dba

    ……(part omitted)……

mongodb60					py-apache-arrow
mongodb70					py-apsw
mongodb80					py-asyncmy
mongosh						py-asyncpg
$ cd databases/postgresql18-server # switch to the postgresql18-server directory
ykla@ykla:/usr/ports/databases/postgresql18-server $ ls ②
distinfo		pkg-descr		pkg-plist-contrib	pkg-plist-pltcl
files			pkg-install-server	pkg-plist-plperl	pkg-plist-server
Makefile		pkg-plist-client	pkg-plist-plpython
```

- ① The **/usr/ports** folder as a whole is called Ports; it includes dozens of different category directories, each containing several Ports.
- ② The **/usr/ports/databases/postgresql18-server** folder as a whole is called a Port, composed of `distinfo` (the checksum file), `pkg-descr` (the software description file), `Makefile` (the main file, containing the build method, version number, and download method, etc.), `pkg-plist` (the installed-file list and their permissions and group information), `files` (generally patch files; this Port also contains the post-installation message file `pkg-message`), and so on.

The reason it is called “Ports Collection” (the collection of ports; it should not be understood as the “collection of ports” in the network sense) is that the vast majority of this software is not controlled, managed, or maintained by FreeBSD. The main work of a Port submitter is to update the Port on FreeBSD to the latest version provided by the upstream developer and to delete Ports for software that upstream no longer maintains. If upstream does not accept BSD-specific PR patches, or if it is difficult to build directly through the existing Ports framework, the Port maintainer also needs to fork a branch to maintain it themselves.

## The Flow of Building pkg Packages from Ports

The Ports framework can compile source code and package it into binary packages in pkg format. The complete build flow is shown in the figure below.

![pkg Build Flowchart](../.gitbook/assets/portstopkg.png)

> **Note**
>
> Ports and pkg can be used at the same time, and most users do so. But note that Ports and pkg should use the same branch: if Ports uses the main branch, pkg should use the latest source; if Ports uses the quarterly branch, pkg should use the quarterly source. Inconsistent branches cause dependency problems (such as SSL). The latest source is also released later than Ports under the main branch (its packages are built from main), so even with the latest source the above problems may occur. If you encounter problems, uninstall the packages installed by pkg and recompile with Ports.

> **Warning**
>
> If you changed a Port's default build parameters through `make config` and want to keep that custom setting, you should not later update that software via pkg; otherwise the package installed by pkg will overwrite the custom parameters.

The figure below shows the detailed flow of building software packages from Ports:

![Ports Flowchart](../.gitbook/assets/ports-pkg.png)

> **Tip**
>
> The Ports download path is **/usr/ports/distfiles/**.

```sh
/usr/ports/
└── distfiles/ # the Ports download path
```

## PkgBase Source Categories

To help readers better configure PkgBase sources, the PkgBase information of the official FreeBSD sources is organized below, including the update frequency of each branch and the corresponding URL address.

| Branch | Update frequency | URL address |
| ------ | ---------------- | ----------- |
| main (16.0-CURRENT) | Twice a day | <https://pkg.freebsd.org/${ABI}/base_latest> |
| stable/14 | Twice a day | <https://pkg.freebsd.org/${ABI}/base_latest> |
| stable/14 | Once a week: Sunday | <https://pkg.freebsd.org/${ABI}/base_weekly> |
| stable/15 | Twice a day | <https://pkg.freebsd.org/${ABI}/base_latest> |
| stable/15 | Once a week: Sunday | <https://pkg.freebsd.org/${ABI}/base_weekly> |
| releng/14.4 (RELEASE) | Released with errata and security updates | <https://pkg.freebsd.org/${ABI}/base_release_4> |
| releng/15.0 (RELEASE) | Released with errata and security updates | <https://pkg.freebsd.org/${ABI}/base_release_0> |

The update frequencies above are based on the freebsd-base(7) manual page: development branches (CURRENT and STABLE) are built twice a day, and RELEASE branches are released with errata and security updates. The main branch provides only base_latest and does not provide base_weekly (see Baptiste Daroussin's explanation on the freebsd-pkgbase mailing list).

If the official source is slow to download, you can consider switching to a domestic mirror. You only need to replace the `https://pkg.freebsd.org` part.

## Exercises

1. Analyze the technical reasons why Portsnap was removed in FreeBSD 15 (you can expand on dimensions such as security, branch support, disk usage, and offline capability), and explain the advantages of Git as an alternative.
2. Compare the metadata-signing chain mechanisms of the FreeBSD pkg repository, the Debian APT repository, and the Arch Linux pacman repository, and analyze the differences in protection capability of each scheme under supply-chain attack scenarios.
3. The software-source mirror system is a decentralized distribution architecture. Analyze the advantages and disadvantages of the volunteer mirror-site operating model and the commercial CDN model in the three dimensions of sustainability, censorship resistance, and distribution efficiency, and propose a hybrid distribution scheme.
