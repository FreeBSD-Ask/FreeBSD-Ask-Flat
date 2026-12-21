# 4.2 Migration Guide for Linux Users

Linux is a UNIX-like operating system that incorporates a great deal of System V thinking, while BSD is a derivative system that grew out of research into UNIX v7. The two therefore differ fundamentally in kernel architecture, package-management philosophy, and system-design philosophy. It is not easy to deeply understand how BSD is built and why, and the resulting disappointment is inevitable.

## The Lost World

Many core concepts and technical practices of the Linux world were first proposed and practiced by BSD systems. This means there is a great deal of cultural appropriation in the Linux world, including:

- The prototype of container technology can be traced to the FreeBSD Jail mechanism;
- The conceptual framework of the distribution: understand why BSD (Berkeley Software Distribution) should be translated as the “Berkeley Software Distribution” rather than the “Berkeley Software Suite”;
- The sudo tool was originally aimed at 4.1BSD;
- The Ports package-management methodology adopted by Gentoo traces its technical origins to the BSD Ports framework;
- Gentoo's World set (Portage set) concept actually originates from BSD's World (the user space);
- BSD was the earliest practitioner of the open-source ideal;
- The BSD license is also one of the earliest free-software licenses in history (earlier than the 1989 GPL, but later than the 1985 GNU Emacs license).

> **Thinking Question**
>
>> “All genuine history is contemporary history.”
>
> How does the reader understand this sentence? How would you define “genuine” and “not genuine”?

### References

- FreeBSD Foundation. FreeBSD: The Torchbearer of the Original Operating System Distribution[EB/OL]. [2026-04-04]. <https://freebsdfoundation.org/blog/freebsd-the-torchbearer-of-the-original-operating-system-distribution/>. BSD was the first to propose and practice the conceptual framework of the “distribution.”
- Linux Foundation. A Brief Look at the Roots of Linux Containers[EB/OL]. [2026-04-18]. <https://www.linuxfoundation.org/blog/blog/a-brief-look-at-the-roots-of-linux-containers>. This article points out: “In 2000, FreeBSD extended chroot to FreeBSD Jails,” so the prototype of container technology can be traced to the FreeBSD Jail.
- Amadio G, Xu B. Portage: Bringing Hackers' Wisdom to Science[EB/OL]. arXiv preprint arXiv:1610.02742, 2016. [2026-04-18]. <https://arxiv.org/abs/1610.02742>. This paper points out: “Portage, written in Python and inspired by the ports system from FreeBSD” and “Portage is a GPLv2 package management system based on FreeBSD's ports collection,” so Gentoo Portage's technical origins can be traced to BSD Ports.
- Gentoo Wiki. World set (Portage)[EB/OL]. (2026-06-09)[2027-07-27]. <https://wiki.gentoo.org/wiki/Package_sets>. Points out: “The @world set contains all packages installed on the system: that is, packages defined by the system administrator and packages defined by the Gentoo development team.”
- FreeBSD Project. Why you should use a BSD style license for your Open Source Project[EB/OL]. [2026-04-18]. <https://www.freebsd.org/doc/en/articles/bsdl-gpl/>. This article records that since the late 1970s the BSD license has practiced the open-source ideal through freely distributing source code, earlier than the 1985 GNU Emacs license and the 1989 GPL.
- Red Hat. What is a Linux container?[EB/OL]. [2026-04-04]. <https://www.redhat.com/zh/topics/containers/whats-a-linux-container>. Introduces the basic concepts and technical principles of Linux containers.
- Open Source Initiative. The Open Source Definition[EB/OL]. [2026-04-17]. <https://opensource.org/osd>. Although the term “Open Source” was not formally proposed by Christine Peterson until 1998, the BSD license has been practicing this ideal through freely distributing source code since the 1980s.
- Croce B. Theory and History of Historiography[M]. Translated by TIAN Shigang. Beijing: China Social Sciences Press, 2018. Raises the central thesis that all genuine history is contemporary history and explores the contemporaneity of historical understanding.

## Understanding the Operating-System Nature of FreeBSD: It Is Not a Distribution

FreeBSD is a complete operating system, consisting of two mutually independent major parts: the base system (user space + kernel) and the Ports framework.

![FreeBSD Operating System Structure Diagram](../.gitbook/assets/freebsd-src.png)

### The Self-Contained, Self-Standing Base System

freebsd-src = base system repository = user space + kernel.

FreeBSD version branches fall into three main series:

| Branch | Type | Corresponding branch example |
| ------ | ---- | ---------------------------- |
| CURRENT | Development version | main |
| STABLE | Stable branch | stable/15 |
| RELEASE | Official release version | releng/15.0 |

New features are first committed to CURRENT (the main branch), then MFC'd to the STABLE branch after testing, and finally enter point releases of RELEASE. The stable/ branch is cut from the main branch; the releng/ branch for major versions (dot-zero versions) is cut from the stable/ branch, while point releases are published from the stable/ branch.

PkgBase is built directly from freebsd-src:

```sh
# cd /usr/src # requires pulling freebsd-src to this path in advance
# make -j8 buildworld # the world is the user space
# make -j8 buildkernel # the kernel
# make -j8 packages # build the PkgBase binary packages
```

### The Ports Framework for Installing Third-Party Software and the pkg Package Manager

freebsd-ports = the collection of third-party software (a single one is called a Port) = the Ports framework repository.

A Port is a collection of several files, consisting of source-package checksums, description files, patches, and so on, with the Makefile as the core. Arch's PKGBUILD or Gentoo's ebuild is similar to this; in fact, they were inspired by the Ports framework.

pkg is built directly from freebsd-ports through the poudriere build system.

The main branch of freebsd-ports is the latest source, such as a branch like 2026Q1 (the latest quarter) is the quarter branch. The quarter branches are cut directly from main by quarter.

By default, the base system does not contain any Port software, not even the pkg package manager itself (in the traditional installation mode). Most hardware firmware has also been moved from the base system to Ports.

### The init System

FreeBSD uses the BSD init rather than systemd; the BSD init also differs from the traditional SysVinit—BSD has no runlevels and no **/etc/inittab**, and all of these are controlled by the rc system.

Running init as a user process can simulate the behavior of AT&T System V UNIX: the superuser can specify the desired runlevel on the command line, and this init process sends specific signals to the original (PID 1) init process to carry out the corresponding operations.

### Shell

The default shell for all users in FreeBSD is sh (before FreeBSD 14, root's default was csh), not Bash (though it can be switched if needed).

### De-GNU-ifying the Base System

The FreeBSD base system contains almost no software incompatible with the BSD license.

### References

- MYSQLZOUQI. A Brief Analysis of the Linux init System, Part 1: sysvinit Part 2: UpStart Part 3: Systemd[EB/OL]. [2026-03-25]. <https://www.cnblogs.com/MYSQLZOUQI/p/5250336.html>. This is an archive; the original is lost. It systematically introduces each initialization system.
- FreeBSD Project. init -- process control initialization[EB/OL]. [2026-03-25]. <https://man.freebsd.org/cgi/man.cgi?query=init&sektion=8>. The FreeBSD init manual page. BSD init has no SysV-style runlevels and **/etc/inittab**, and the runlevel-signal correspondence when running init as a user process.
- FreeBSD Project. ttys -- terminal initialization information[EB/OL]. [2026-04-17]. <https://man.freebsd.org/cgi/man.cgi?query=ttys&sektion=5>. The terminal-initialization configuration-file manual page.
- Gentoo. Comparison of init systems[EB/OL]. [2026-03-25]. <https://wiki.gentoo.org/wiki/Comparison_of_init_systems>. A comparison chart of major init systems, as a reference for system selection.
- FreeBSD Project. GPL Software in FreeBSD Base[EB/OL]. [2026-03-25]. <https://wiki.freebsd.org/GPLinBase>. The GPL software in the FreeBSD base system, systematically sorting out the license compatibility of the base system.
- FreeBSD Project. FreeBSD 14.0-RELEASE Release Notes[EB/OL]. [2026-04-18]. <https://www.freebsd.org/releases/14.0R/relnotes/>. “The default shell for the root user is now sh(1)”; from FreeBSD 14 onward, the default root shell changed from csh/tcsh to sh.
- FreeBSD Project. Ports Quarterly Branch[EB/OL]. [2026-04-18]. <https://wiki.freebsd.org/Ports/QuarterlyBranch>. “quarterly is the familiar name for ports branched from main,” the main branch is the latest source, and the quarter branches are named by the YYYYQn scheme.
- FreeBSD Core Team. Change to FreeBSD release scheduling and support period[EB/OL]. (2024-07-16)[2026-04-18]. <https://lists.freebsd.org/archives/freebsd-announce/2024-July/000143.html>. “the FreeBSD core team has approved reducing the stable branch support duration from 5 years to 4 years starting with FreeBSD 15.”
- FreeBSD Wiki. Desktop[EB/OL]. [2026-04-18]. <https://wiki.freebsd.org/Desktop>. “NetworkManager itself cannot be ported due to a monolithic architecture and extensive Linux syscall use,” the real reason NetworkManager cannot be ported.

## Basic Comparison

| Operating system | Release/lifecycle (major version) | Major package manager (command) | License (primary) | Toolchain | Shell | Desktop |
| ---------------- | --------------------------------- | ------------------------------- | ----------------- | --------- | ----- | ------- |
| Ubuntu | [2 years/5 years (standard LTS support), 10 years (with Ubuntu Pro)](https://ubuntu.com/about/release-cycle) | [apt](https://ubuntu.com/server/docs/package-management) | [GNU](https://ubuntu.com/legal/intellectual-property-policy) | gcc | Bash | GNOME |
| Gentoo Linux | Rolling updates | [Portage (emerge)](https://wiki.gentoo.org/wiki/Portage) | GNU | gcc | Bash | Optional |
| Arch Linux | Rolling updates | [pacman](https://wiki.archlinux.org/title/pacman) | GNU | gcc | Bash | Optional |
| RHEL | [10 years standard/~13 years (with ELS add-on subscription)](https://access.redhat.com/zh_CN/support/policy/updates/errata) | [RPM (yum, dnf)](https://www.redhat.com/sysadmin/how-manage-packages) | GNU | gcc | Bash | GNOME |
| FreeBSD | [~2/4 years](https://www.freebsd.org/security/) (FreeBSD 14 and earlier were 5 years; shortened to 4 years from FreeBSD 15) | pkg/Ports | BSD | clang | sh | Optional |

Linux widely uses GNU tools, so in theory, anything that does not depend on specific Linux libraries can run on FreeBSD.

| Linux command/GNU software | BSD Port/command | Description | Notes |
| -------------------------- | ---------------- | ----------- | ----- |
| `lsusb` | `sysutils/usbutils` | Displays USB information | You can also roughly use `cat /var/run/dmesg.boot` |
| `lspci` | `sysutils/pciutils` | Displays PCI information | You can also roughly use `cat /var/run/dmesg.boot` |
| `lsblk` | `sysutils/lsblk` | Displays disk usage | / |
| `free` | `sysutils/freecolor` | Displays memory usage | The `free` command depends on Linux features (usually provided by the `procps` package), so FreeBSD does not provide it. If you really need `free`, you can use <https://github.com/j-keck/free>; other alternative commands include `vmstat` |
| `lscpu` | `sysutils/lscpu` | Displays processor information | / |
| glibc | FreeBSD libc | C library | / |
| GCC | LLVM + Clang | Compiling programs and the compilation toolchain | If you have special needs, you can also install `devel/gcc` |
| `vim` | `editors/vim` | Text editor | FreeBSD's `vi` is not a symlink to `vim` but the earlier `nvi` |
| `wget` | `ftp/wget` | Downloader | The system's default download tool is `fetch` |
| bash | `shells/bash` | Shell | The system's default shell is `sh` (not a symlink). It can be changed by yourself. |
| NetworkManager | `net-mgmt/networkmgr` | Network connection tool | NetworkManager cannot be directly ported to FreeBSD because of its monolithic architecture and extensive dependence on Linux system calls |
| `lsmod` | `kldstat` | Lists loaded kernel modules | / |
| `strace` | `truss` | Traces system calls | / |
| `modprobe` | Load a kernel module: `kldload`; unload a kernel module: `kldunload` | Loads a kernel module, unloads a kernel module | / |

### References

- FreeBSD Foundation. Navigating FreeBSD's New Quarterly and Biennial Release Schedule[EB/OL]. [2026-04-16]. <https://freebsdfoundation.org/blog/navigating-freebsds-new-quarterly-and-biennial-release-schedule/>. This blog explains the FreeBSD release-cycle change.

## FHS and the FreeBSD Directory Structure

The Filesystem Hierarchy Standard (FHS) was originally maintained by the Linux Standard Base (LSB) working group of the Linux Foundation; since 2025 it has been hosted and managed by FreeDesktop.org. It defines the specifications for directory structure and directory contents in UNIX-like operating systems; the current version is FHS 3.0 (first released in 2015, with the latest revision released on April 8, 2026).

FreeBSD's directory hierarchy is defined by hier(7). Compared with the FHS, FreeBSD's directory structure has the following differences:

| Item | FHS | FreeBSD |
| ---- | --- | ------- |
| **/usr/local** | Used by the administrator to install software locally, initially empty | The default path for pkg/Ports to install third-party software |
| Configuration files | Third-party **/etc/opt**, subdirectories recommended | Third-party **/usr/local/etc**, system **/etc** |
| **/bin**, **/sbin**, **/lib** | Independent directories, separate from **/usr** | Independent directories, separate from **/usr** |
| **/libexec** | Optional, choose one of **/usr/lib**, stores internal binaries | Present under both **/** and **/usr**, system auxiliary programs |
| **/rescue** | Undefined | Statically linked emergency repair tools |
| **/srv** | Data for system-provided services (ftp, www, etc.) | Undefined |
| **/media** | Mount points for removable media | Managed by automount(8) or bsdisks(8) |
| **/opt** | Required, **/opt/package** | Undefined, uses **/usr/local** uniformly |
| **/mnt** | Temporary mount point | Temporary mount point |
| **/run** | Required (3.0), PID files and UNIX domain sockets | None, continues to use **/var/run** |
| **/sys** | Linux sysfs (§6.1.7) | None, uses sysctl(8) |
| **/proc** | Linux procfs (§6.1.5) | procfs(4) is not used by default and is kept only for compatibility purposes |
| Shared libraries | **/lib** critical libraries, **/usr/lib** non-critical and programming libraries, **/lib** compatible | **/lib** critical libraries, **/usr/lib** shared/ar libraries, **/usr/lib32** |
| Kernel | **/** or **/boot** | **/boot/kernel/**, backup **/boot/kernel.old/** |
| **/home** | Optional, user home directories | User home directories |
| **/var/empty** | Undefined | Used by sshd(8) privilege separation chroot |
| **/nonexistent** | Undefined | A placeholder for accounts with no home directory |

The FHS layers files along two dimensions: shareable/non-shareable and static/variable: **/usr** is shareable and read-only, **/var** is variable, and the root file system needs only to satisfy the minimum needs of booting, recovery, and repair. FreeBSD follows this principle, confining the base system to the directories defined by hier(7) and third-party software to **/usr/local**.

POSIX (IEEE 1003.1)/SUS (UNIX 03) has no similar requirements on directory structure. POSIX.1-2008 explicitly removed the descriptions of **/bin**, **/usr/bin**, **/lib**, **/usr/lib**, and others—the reason being that they are of no use to applications. POSIX requires only that **/**, **/dev** (including **/dev/null**, **/dev/tty**, **/dev/console**), and **/tmp** exist, and recommends locating temporary files through the `TMPDIR` environment variable. The FHS notes its consistency with POSIX only in individual entries; the rest of the directory specifications are defined by the FHS itself and are outside the scope of POSIX.

### References

- Linux Foundation. Filesystem Hierarchy Standard 3.0[EB/OL]. (2015-06-03)[2026-04-23]. <https://refspecs.linuxfoundation.org/fhs.shtml>. The Filesystem Hierarchy Standard contains a set of requirements and guidelines for the placement of files and directories in UNIX-like operating systems. These guidelines are intended to support interoperability among applications, system administration tools, development tools, and scripts, and to enhance the consistency of the documentation of the above systems.

## Appendix: A Comparison of GNU/Linux Distributions

The large-scale launch of the GNU open-source movement and the flourishing of Linux have confined most people's understanding of open source to the GPL license and the Linux system, and they have had less contact with the BSD world such as FreeBSD. Some community organizations that fly the banner of open source also carry out their activities mainly in the Linux field, with few explorations beyond that scope.

This is not to say these users or groups have done anything wrong. Beyond criticism, “When the time and the force of heaven are with you, all things are of one force; when the time and the force of heaven turn against you, even a hero is not free.” Li Bai could never become a politician of the High Tang; from childhood he practiced swordsmanship, loved the cultivation of immortality, and in his youth intended to become a wandering hero of the jianghu who could “kill a man in ten steps and leave no trace in a thousand miles.” Later he wanted to become a great minister who could “support the altars of the state and the people.” But Taibai ultimately was “no match for ten thousand men with a sword, and his fame borrowed his literary gifts from all under heaven.” The fate of an operating system is closely tied to the pulse of the times, and market demand is also constantly shaping the features and interaction patterns that have become commonplace today.

> **Thinking Question**
>
>> Knowing that one cannot speak, yet wishing to roost on Pengying.
>>
>> Bending the bow, I fear the Wolfstar; with arrow drawn, I dare not loose.
>>
>> Wiping tears at the Gold Terrace, I cry out to the King of Zhao.
>>
>> No one values a fine horse's bones; thus the lü'e gallops in vain.
>>
>> If Yue Yi were reborn today, he too would flee and be lost.
>
> How does the reader understand the parallels between Li Bai and the FreeBSD project, the related community, and the people involved? Have you, at some moment, also felt a sense of powerlessness in the face of the times?

This appendix compares mainstream GNU/Linux distributions to help readers understand each distribution more comprehensively.

### Why It Is Called a GNU/Linux Distribution

GNU itself has no independent kernel but uses Linux as its kernel—GNU Hurd is the exception, which is still under development.

Different operating systems/distributions, different worldviews. It is not easy to give a precise and unified definition of “distribution.”

> **Thinking Question**
>
> How do you understand the sentence “different operating systems/distributions, different worldviews”?

Some point out that “the seemingly diverse Linux distributions are, in fact, an illusion. They may even lack the power to make their own decisions. For example, if the upstream adopts the systemd initialization system, the distribution usually follows suit. Otherwise it may be unable to continue using some third-party software, and the consequence is that it is itself eliminated. Linux distributions never really existed.”

> **Thinking Question**
>
> The claim that “Linux distributions never really existed” has certain limitations, but it gives an important insight. How should it be understood?

What is the focus of the maintenance work of the common Linux distributions and some domestic operating systems based on Linux? They are usually not the original maintainers of upstream projects such as the file system, the Linux kernel, the GNU C library (glibc), systemd, or the desktop environments; for a large number of third-party packages, their work mainly consists of integration and adaptation. Even package managers and software sources are mostly based on upstream tools and community resource configuration and management.

Red Hat Enterprise Linux (RHEL) has invested a great deal of resources in long-term support and stability. This is an important feature that distinguishes it from many other distributions. RHEL guarantees the long-term stability of the Application Binary Interface (ABI) and the Kernel Application Binary Interface (kABI), providing a support period of up to ten years, which differs significantly from the support strategies of many other distributions. Relevant references are as follows:

- Red Hat. Red Hat Enterprise Linux 10: Application Compatibility Guide[EB/OL]. [2026-03-25]. <https://access.redhat.com/articles/rhel10-abi-compatibility>.
- Red Hat. What is Kernel Application Binary Interface (kABI)?[EB/OL]. [2026-03-25]. <https://access.redhat.com/solutions/444773>.

Many distributions do not directly maintain or fully test the above software and tools, nor do they necessarily continuously write patches or documentation. Relatively few distributions directly trace modifications back upstream and contribute them; Ubuntu is a typical example. At the same time, even if a distribution maintainer intends to contribute code upstream, they may face the challenge that patches are hard for upstream to accept, because they have no direct decision-making power over the upstream project.

Many commercial distributions (such as RHEL) do indeed contribute a large amount of code to upstream projects (such as the Linux kernel); this is an objective fact. However, this does not fully resolve the broad problem of insufficient resources for maintaining basic tools. At the same time, commit-based analysis shows that commercial companies account for a large proportion of code contributions, with Red Hat being one of the major contributors. This reflects the structural changes in community and commercial-organization contributions to and governance of projects, and reveals the substantive transfer of dominance in open-source projects by open-source communities. This phenomenon is often discussed using the Xorg project as a case; currently its maintenance and development direction are dominated by a few core maintainers and the related organizations, and the project's overall focus is gradually shifting to new display-technology paths such as Wayland. The influence of commercial distributions on the Linux ecosystem is not positive in all cases; there may be tension between their commercial goals and the development direction of some open-source projects—and it is against this backdrop that the GPL's institutional design produced a self-dissolving effect.

> **Thinking Question**
>
> > Serious commercial distributions seek stability above all and require centralized unified management; while most basic Linux tools emphasize an agile development strategy, stability is often not the highest priority, and control of these tools is extremely decentralized.
>
> Fundamentally, is the contribution of commercial distributions to open-source projects for the sake of developing the projects, or for the sake of thoroughly eliminating them? Why?

Users seemingly have many distributions to choose from, but under the constraints of compatibility, dependencies, and ecosystems, the range actually available to them is far more limited than it appears. In some scenarios, there is even no choice at all. The choices users make seem autonomous, but the options are often preset by others. Most readers have the ability—and are even already maintaining—their own distribution; so, what exactly are they maintaining? In terms of technical substance, there is almost no component that can be maintained independently. This is a reality determined by the current ecosystem structure.

> **Thinking Question**
>
> > Free will and God's predestination do not conflict. This is a matter of faith, not logic.
>
> Please discuss the relationship between individual choice and the constraints of social productive forces.
>
> Analysis: Why can seemingly free choices have long since been “predestined”?

### Ubuntu

Some users report that an “[internal error](https://www.google.com/search?q=internal+error+ubuntu+site:askubuntu.com)” prompt appears in the Ubuntu system. Some believe this is Ubuntu's unified way of presenting error messages. It should be noted that during development, Ubuntu introduces packages from the Debian SID (unstable branch) in stages, which can cause its stability to fluctuate at certain stages (whether for the regular version or LTS). For example, when upgrading across major or minor versions, some users report a risk of upgrade failure—even with a clean initial environment, it can still happen.

The following commands can be used to query the association information between Ubuntu 24.04 and the Debian version:

```bash
ykla@ykla-ubuntu:~$ cat /etc/debian_version	# view the current Debian system's version number
trixie/sid # trixie is Debian 13, released on August 9, 2025, and is the current stable version. Debian 12 bookworm is the oldstable.
ykla@ykla-ubuntu:~$ cat /etc/lsb-release	# view detailed information about the current Linux distribution
DISTRIB_ID=Ubuntu
DISTRIB_RELEASE=24.04
DISTRIB_CODENAME=noble
DISTRIB_DESCRIPTION="Ubuntu 24.04 LTS"
```

I tested the Ubuntu 24.04 LTS version (released on April 25, 2024, London local time) in a VMware Workstation 17 Pro virtual machine and found that the overall user experience has declined compared with earlier versions. Error prompts appeared during installation, and in subsequent use I encountered problems such as abnormal window display, a disappearing mouse cursor, and input boxes unable to gain focus. After installation, the system frequently popped up “internal error” prompts.

![Ubuntu 24.04 Internal Error](../.gitbook/assets/nbcw.jpg)

![Ubuntu 24.10](../.gitbook/assets/ubuntu24-10.png)

### Fedora Linux

Fedora has the unofficial nickname “waste oil” in some communities.

Fedora is the upstream distribution of Red Hat Enterprise Linux (RHEL); its positioning emphasizes technical verification and cutting-edge feature testing, and its fundamental purpose is to serve as an experimental platform for the new designs and new architectures of the RHEL system (this community is wholly dominated by Red Hat). Once features have stabilized, they are introduced into RHEL.

Therefore, stability is not the main design goal of this distribution. Fedora has a high failure rate when directly upgrading across major versions. This means that after long-term use, users may need to do a fresh installation and reconfigure the environment. Users can hardly obtain long-term stability support on this distribution. Unlike Debian-based distributions, because software dependency changes frequently, Fedora's software sources between different major versions are usually not interoperable. Its various versions are closer in positioning to a continuously iterating development branch. All its versions contain a large number of new features, and their stability performance is fairly close to the continuous-integration [nightly](https://openqa.fedoraproject.org/nightlies.html) version, with little difference. Their stability characteristics have similarities with rolling-update distributions. In some test scenarios, their stability performance may fall short of Ubuntu. For example, after turning off the screensaver and lock-screen sleep functions and running a long, high-load compilation task, the Fedora system may become unresponsive after a few hours, while under the same conditions the Ubuntu system runs normally.

Some open-source software projects adopt the development path of “the community tests, and once mature, it enters commercial or enterprise products,” such as Wine and CrossOver.

> **Thinking Question**
>
> How should one view this development model, which is always tested and fed back by the open-source community, then introduced into its commercial products while a new round of projects or components to be tested is launched? Is this not a formalistic open source—that is, the open-source community invests substantial labor, but the results are seized by capital, community users always get defective products, and they receive no compensation or honor at all. Commercial companies use this model to shift the costs of testing and customer service that they should bear onto the open-source community.

In recent years, Fedora's requirements for system resources have increased. In a VMware virtual-machine environment, allocating only 4 GB of memory may fail to complete the installation, and 6 GB to 8 GB of memory must be allocated to avoid the installation process stalling.

### CentOS/Rocky Linux/RHEL

CentOS has changed from a stable distribution rebuilt from the RHEL source code to a midstream development and testing branch of RHEL (that is, CentOS Stream), with a positioning similar to that of Fedora. It has many alternatives, including Huawei's commercial distribution EulerOS (whose open-source community version is openEuler); EulerOS once passed The Open Group's UNIX 03 certification. Rocky Linux is also one of these alternatives.

These systems are widely deployed in the server field; their characteristic is that they trade the novelty of software versions for stability, so the software versions they contain are usually rather old. Likewise, they usually do not support direct cross-major-version upgrades, and their security-update strategy is relatively conservative.

### Debian

![Debian Logo, image from https://www.debian.org/](../.gitbook/assets/debian.png)

The name and logo of Debian occasionally get the informal joke “shit” in the Chinese context (from the homophone of “/ˈde.bi.ən/”).

If you set the root password during Debian installation, the system by default may not install the sudo tool. This design is usually for the sake of security. But this may be in tension with the convention of desktop environments such as GNOME and most display managers, which by default forbid the root account from logging in directly.

At the same time, in some versions (such as Debian 12.6), although sudo is installed, the first ordinary user created is by default not added to the `sudo` group. This causes inconvenience in actual use; for example, the ordinary user cannot directly restart network services through the sudo command. The user needs to switch to a tty console to log in to the root account to operate, which to some extent reduces the convenience of using the default graphical interface (GUI) installation environment.

> ```sh
> ykla@debian:~$ sudo su # switch to the root user
> [sudo] ykla's password:
> ykla is not in the sudoers file.
> ykla@debian:~$ id # display the current user's UID, GID, and group information
> uid=1000(ykla) gid=1000(ykla) groups=1000(ykla),24(cdrom),25(floppy),29(audio),30(dip),44(video),46(plugdev),100(users),106(netdev),111(bluetooth),113(lpadmin),116(scanner)
> ykla@debian:~$ hostnamectl # display or set the system hostname and related information
> Static hostname: debian
>       Icon name: computer-vm
>         Chassis: vm
>      Machine ID: 9b3107b788dd461f94ca93150474946e
>         Boot ID: 081c39d5ac4748fa9ec0b2157c9a5beb
> Virtualization: vmware
> Operating System: Debian GNU/Linux 12(bookworm)
>          Kernel: Linux 6.1.0-22-amd64
>    Architecture: x86-64
> Hardware Vendor: VMware, Inc.
> Hardware Model: VMware Virtual Platform
> Firmware Version: 6.00
> ```

The above problems are fairly prominent during actual installation and use. For example, the installer may not synchronize-update the `debian-security` source when configuring the software sources, but by default tries to update the system over the network (this problem also exists in Ubuntu and can be bypassed during the advanced Debian installation), which can sometimes cause the installation to fail.

In addition, its network management tool [NetworkManager](https://wiki.debian.org/NetworkManager) may conflict with some functions integrated with systemd. This kind of design easily causes user distress in actual use.

The process for an ordinary user to submit a bug report to the Debian community and get timely feedback is rather complicated. Debian's [bug-reporting process](https://www.debian.org/Bugs/Reporting), compared with some open-source projects that place more emphasis on user-friendliness, has a high barrier for ordinary users.

The Debian Stable distribution's package policy focuses on stability; after most software is released, its major version number is usually not upgraded within its lifecycle, and the software version is locked, so Stable should be understood as both “stable” and “fixed.” If you need newer software versions, you must switch to the Testing or Unstable (Sid) branch, but this sacrifices the overall stability of the system.

The Debian Stable distribution is characterized by system stability, and its package versions are relatively old. In pursuing stability and the agedness of package versions, it is similar to RHEL.

### openSUSE

After installing the full openSUSE on a physical machine, some users report that the system becomes laggy. The related performance problems may be related to certain features or configuration of the default Btrfs file system. Tested on multiple physical machines of different Intel generations, the lag was observed. In the short time after installation, the system may respond sluggishly. Therefore, users' evaluations of their experience with it may differ. Some users avoid this problem by switching the root file system from Btrfs to ext4. Searching the web for “openSUSE btrfs hang” finds similar reports, indicating this may not be an isolated phenomenon.

openSUSE is nicknamed “the big lizard” in the community because of its logo.

Its version-number naming once had an amusing story: to commemorate the number “42” mentioned by the British writer Douglas Adams in The Hitchhiker's Guide to the Galaxy (hailed as “the Answer to the Ultimate Question of Life, the Universe, and Everything”), openSUSE jumped its version numbers from 13.x to 42.x, then dropped back to 15.x. This created a logical problem in the version numbers: because 42 is greater than 15, when upgrading from 42.x to 15.x, the package manager may misjudge it as a downgrade because 15 < 42 and refuse the operation. This rise-then-fall version-number jump is rare among distributions.

openSUSE sometimes introduces experimental features into the packages of its stable version without clear notice. This may cause users to report them as software defects (bugs). The user may need to submit a bug report before learning from the maintainer that this behavior is an experimental feature.

> **Thinking Question**
>
> In a serious commercial distribution, would changes of this kind and untested behavior without the user's explicit approval be allowed? Please think about it.
>
> Can this be used to argue that community distributions are merely experimental fields for corporate distributions?

openSUSE's native package manager is `zypper`. Some users, comparing it with Fedora's `dnf`, think that `zypper`'s interactive response speed or performance in some scenarios needs optimization ~~count how many letters are there?~~, and that `zypper` compared with `dnf` has obvious lag and delay. Moreover, these two package managers have a competitive relationship in some cases, see: Bug 1213158 - Packages install failed with ndb backend[EB/OL]. [2026-03-26]. <https://bugzilla.opensuse.org/show_bug.cgi?id=1213158>.

### Gentoo Linux

Gentoo calls itself a “metadistribution.” Its traditional installation method is to **compile** all software from source. Although it has provided official binary-package support in recent years, its dependency management still has a certain complexity, and the binary packages are extremely limited in generality.

The shortcoming of Gentoo's package management system is that if a package fails to compile, it cannot be installed, and compilation failures happen from time to time. If the system is not updated for a long time, complex **circular dependency** problems may be encountered when updating again. At the same time, Gentoo is difficult to standardize and deploy on a large scale, and its use in server environments is relatively rare.

Gentoo's Portage package manager is mainly written in the [Python](https://github.com/gentoo/portage) language. When computing the dependencies of a large software set (such as the KDE desktop environment), it may take a long time. On processors with limited performance, this computation process may take anywhere from several minutes to several hours, with noticeable performance overhead. Because of possible circular dependencies and similar problems, the dependency-resolution process often needs multiple iterations, and sometimes cannot be resolved automatically, causing the installation operation to fail. As the number of installed packages in the system increases, the time spent on package-management operations (such as dependency computation) grows geometrically.

Gentoo's package-management philosophy is unique, but its learning curve is rather steep, and its barrier to use for ordinary users is high. ~~Gentoo's package manager is fun but not easy to use—it should be the most interesting package manager.~~

Overall, Gentoo's highly flexible USE flag system and source-compilation mechanism give users great control while also bringing high complexity. Dependency problems (including circular dependencies) can affect system stability and make software installation, upgrading, and removal difficult.

Gentoo's highly customized philosophy requires users to invest more effort in system management and maintenance.

If Arch Linux may encounter problems in rolling updates, then Gentoo may find the update process itself difficult to carry out because of dependency conflicts and similar issues. If the system is not updated for a long time, attempting to update again may be impossible because of dependency hell. The complex USE flag system is something even experienced Gentoo users have to deal with day after day; resolving dependency problems is a common technical discussion topic in the Gentoo community.

Gentoo's philosophy has a certain parallel with C++ philosophy:

> “C++ is a language, not a complete system. It provides comprehensive support for every style that should be supported and does not try to force anyone to do anything.”

> “If a tool **forces the user** to operate in a specific way, then the tool is actually fighting the user rather than serving the user. **We have all experienced situations where a tool imposes its own will on us.** This is wrong and goes against Gentoo's philosophy.”

Just as no one in the world dares claim to have mastered C++, the same is true of Gentoo. Free choice is indeed a nature that humans long for, but it also brings people endless anxiety and depression.

> **Thinking Question**
>
> Is forcing freedom a feasible means to realize freedom, or is it formalism and fascism?
>
> On this foundation, please revisit the GPL license and the BSD license.

Gentoo's bug-tracking and feedback process may not be friendly enough to ordinary users. In individual cases, the related issue may be marked as no longer applicable only after a long time, along with the removal of the software. Its bug-reporting platform's search and use experience need optimization. Sometimes searching through an external search engine (such as Google) with the “site:bugs.gentoo.org” syntax may be more effective than using the platform's built-in search. The [advanced search](https://bugs.gentoo.org/query.cgi) function is also rather complex to use.

### Deepin/UOS/NeoKylin

The relationship between UOS and Deepin is similar to that between Red Hat Enterprise Linux (RHEL) and Fedora: the former commercializes and deeply customizes the community version of the latter.

The Deepin system has been heavily criticized by users for insufficient testing of some update packages. Feedback reports that some problematic updates were not promptly withdrawn after being pushed, and the official side only responded by releasing fix tutorials. This handling affected the user experience. For example, some users reported that the system crashed immediately after upgrading right after a fresh installation of the system.

In earlier versions, the Deepin system would sometimes lag or become unresponsive when performing basic desktop operations such as copying files.

Similar insufficient update testing has been reported by users of the UOS system. Such situations are not occasional; users have encountered situations where the UOS update server went down or was misconfigured, causing the client to malfunction (such as the browser opening dozens or even hundreds of UOS home pages in an infinite loop), while official status announcements were sometimes not timely enough.

UOS has limited server carrying capacity, so UOS has restricted the mirror-download method, making it impossible for ordinary users to download with Thunder. User tests report that its download servers have limited bandwidth, and users of some network operators (such as China Mobile) may have trouble connecting.

The problem is that many of UOS's system functions (such as developer-mode activation) require an online account login and interaction with the server; if the server connection is unstable, it directly affects the use of these functions. From a technical point of view, adopting a more efficient mirror-distribution method (such as BitTorrent) could potentially improve the download experience. The official side occasionally provides Baidu Netdisk for users. ~~So it comes down to whether you choose 100 K/s or 101 K/s…~~

> **Thinking Question**
>
>> “From a technical point of view, by adopting a more efficient mirror-distribution method (such as BitTorrent), it would be possible to improve the download experience.” Given that a more efficient distribution method existed (before PCDN poisoning), why was it hard to push technology to deliver?
>
> How does one understand whether modern individuals have a sense of nihilistic responsibility and professional ethics toward companies?
>
>> In the end, the two are only an employment relationship. Is professional ethics and the halo of honor a social construct, or an indispensable spiritual support of human civilization? If everything were leveled out, that would run counter to common sense.
>
> How do you understand this?

This problem can also be observed from the default configuration policy: the default installation scheme of early UOS versions allocated only about 20 GB of space to the system disk, which is quickly exhausted in daily use. Users usually need to study on their own how to customize partitions, and often need to reinstall the system shortly after getting the device. The remaining 50% of the unallocated space is designed for system backup and restore functions, whose mechanism is closer to a full system-image restore. If a user adopts a custom-partition scheme, they may lose the factory-provided system-restore function. This is a dilemma. Although later versions have supported adjusting the system-partition size, the default installation scheme remained unchanged for a long time.

The NeoKylin system was criticized by users for failing to promptly fix common basic problems such as garbled decompression of ZIP compressed packages.

For offline-deployed machines on an intranet, installing security patches in time may be difficult. Because Linux system updates (especially those involving low-level libraries) often have complex dependencies, installing a security patch alone in a fixed-version intranet environment may run into unsatisfied dependencies. This is a universally existing challenge in offline-environment software maintenance, and it is hard to fully avoid under the current dependency-management model. The presentation format of its security-vulnerability announcement pages went through several iterations before becoming standardized.

> **Thinking Question**
>
> What is the root community of the Linux operating system?
>
> - Built from the Linux kernel and other open-source components, not relying on any upstream distribution community
>
> - Adopts the open-source community operating model, with a large number of external individual contributors and corporate participation
>
> - Widely recognized, with different branches or downstream communities derived from it
>
> - Communicates smoothly with each open-source component community and continuously feeds capabilities back
>
> ——white777. Deep Community's Complete New Plan: Building a Desktop-System Root Community Led by China![EB/OL]. (2022-05-19)[2026-04-04]. <https://bbs.deepin.org/post/237175>.
>
> > ① If an operating system looks like Debian, runs software that all comes from Debian, and has the same kernel, on what grounds is it said to be Ubuntu?
> >
> > ② Where exactly is the “root” of a root community? What “root” do they actually maintain? Has their “root” complied with the GPL?

### Arch Linux/Manjaro

Arch Linux has some informal nicknames in the Chinese community: “**cult**” and “**shampoo**.” It is a Linux distribution known for its rolling-update mode, which attracts many users with its high degree of customization and software novelty.

However, the rolling-update mode also means the system may face a higher risk of instability. As the number of installed packages in the system increases, the probability of problems from dependency conflicts or version incompatibilities may also rise. Some believe that most problems can be avoided by carefully reading the official update announcements. But this requires users to have a high degree of proactive maintenance awareness and troubleshooting ability.

Arch Linux's main advantage is that its package versions are very new. But not all software is like this; some specialized-domain tool packages (such as certain R language packages) may not be updated as promptly as those of other distributions (such as FreeBSD). Arch Linux has high recognition in the technical community.

The software packages in Arch Linux's Official Repository are limited in number; users usually need to enable the Arch User Repository (AUR) to get richer software. But the AUR source has not undergone any code review. In fact, there is a lack of systematic centralized review: malicious or high-risk scripts are often submitted into it. Although the build process runs in a restricted environment, there is no guarantee that the resulting packages themselves are safe. This is similar to any software source that has not been strictly audited (including some official app stores) possibly containing malicious software.

This is not alarmism; malicious packages have indeed existed in the AUR.

As the FreeBSD developer Warner Losh said, “The working environment for open-source projects is becoming increasingly harsh these days, and some seemingly superfluous steps are often necessary.”

### NixOS

First, readers need not be confused by the series of terms NixOS proposes, some of which are easily misunderstood in actual use.

Its core idea is not a simple “OS as Code”; its package management and configuration methods have certain similarities to Node.js's dependency management. ~~It's not “OS as Code” but “OS as Node.js.”~~

For users familiar with declarative configuration and functional package-management concepts (especially those with Node.js ecosystem experience), this system is simpler to use than most Linux distributions, and not necessarily as obscure and hard to use as some promotions describe.

Essentially, NixOS applies the declarative and functional dependency-management paradigm to the whole operating-system level. ~~NixOS is making Node.js into a system.~~

NixOS emphasizes reproducible system builds. Its configuration file (such as **/etc/nixos/configuration.nix**), dependency locking (such as the `flake.lock` file), and similar mechanisms are conceptually similar to Node.js's `package.json` and `package-lock.json`: in some cases, error messages do not intuitively reflect the problem itself, such as reporting a missing dependency as a syntax error.

- **Declarative configuration**: all of the system's configuration is gathered in one declarative file (such as **/etc/nixos/configuration.nix**), similar to a Node.js project's `package.json`.
- **Flakes**: an experimental feature that provides more reproducible dependency management and project structure, whose lock file (`flake.lock`) plays a role similar to `package-lock.json`.
- **Reproducibility**: based on declarative configuration and locked dependencies, the entire system environment can be reproduced precisely.
- **No dependency conflicts**: conflicts are avoided by creating an independent storage path for each dependency. But this may lead to large storage usage, and old-version packages need manual cleaning. ~~There is a lot of redundant storage similar to node_modules, and the cleanup cost is high.~~
- **Rollback**: each system update (via `nixos-rebuild switch`) generates a new system generation (that is, a new boot option), allowing users to easily roll back to any historical version. After switching, a reboot is usually needed for the change to take full effect.

Node.js dependencies are stored in the **node_modules** directory, while all packages in Nix/NixOS are stored in the **/nix/store** directory.

Similar to the Node.js ecosystem having multiple package managers (such as npm, yarn, bun, pnpm), the Nix ecosystem also has different tools and front ends (such as Nix, NixOS with Flakes, Nix with Home Manager), bringing diversity of choice but also possibly causing ecosystem fragmentation. ~~From the current state, NixOS is rewalking Node.js's old road.~~

~~Therefore, people who like Node.js will surely like this system, and people who dislike Node.js will naturally not take a liking to NixOS.~~

### References

- ykla. Setting the root password will not install sudo[EB/OL]. (2020-02-05)[2026-04-04]. <https://lists.debian.org/debian-cd/2020/02/msg00000.html>. Records the association between setting the root password during the Debian installation and the installation of the sudo package.
- Debian. About Debian[EB/OL]. [2026-04-04]. <https://www.debian.org/intro/about>. The pronunciation of Debian.
- Debian. Debian Installation Manual, Appendix A.3[EB/OL]. [2026-04-18]. <https://www.debian.org/releases/bookworm/i386/apas03.en.html>. “If you do not specify a password for the 'root' user, this account will be disabled but the sudo package will be installed later,” confirming the relationship between setting the root password during Debian installation and sudo installation.
- Moegirl Wiki. Fedora娘[EB/OL]. (2025-05-03)[2026-04-04]. <https://zh.moegirl.org.cn/zh-hans/Fedora%E5%A8%98>. Fedora's nickname “waste oil.”
- Moegirl Wiki. Arch Linux 娘[EB/OL]. (2023-08-24)[2026-04-04]. <https://zh.moegirl.org.cn/zh-hans/Arch_Linux%E5%A8%98>. The origin of the Arch Linux “cult” label.
- Arch Linux Chinese Forum. Return to Shampoo[EB/OL]. [2026-04-04]. <https://bbs.archlinuxcn.org/viewtopic.php?id=694>. An example of using the Arch Linux “shampoo” term.
- Gentoo Foundation. About Gentoo[EB/OL]. [2026-04-04]. <https://www.gentoo.org/get-started/about/>. The statement that Gentoo Linux is a metadistribution comes from here.
- Bugzilla – Bug 1213157 repo <https://download.opensuse.org/update/leap/15.5/oss>. metadata expired[EB/OL]. [2026-03-26]. <https://bugzilla.opensuse.org/show_bug.cgi?id=1213157>.
- Arch Linux Wiki. Arch User Repository[EB/OL]. [2026-04-04]. <https://wiki.archlinux.org/title/Arch_User_Repository>. The wiki states: “Warning: AUR packages are user-produced content. These PKGBUILDs are completely unofficial and have not been thoroughly vetted. Any use of the provided files is at your own risk.”, translation: “Warning: The packages in the AUR are produced by other users; these PKGBUILDs are unofficial and have not been thoroughly audited. Using these files is at your own risk.”
- Linux Uprising. Malware Found On The Arch User Repository (AUR)[EB/OL]. (2018-07-09)[2026-04-04]. <https://www.linuxuprising.com/2018/07/malware-found-on-arch-user-repository.html?m=1>. Malicious packages have indeed existed in the AUR.
- BleepingComputer. Malware Found in Arch Linux AUR Package Repository[EB/OL]. (2018-07-10)[2026-04-18]. <https://www.bleepingcomputer.com/news/security/malware-found-in-arch-linux-aur-package-repository/>. Reports that in 2018, at least three packages such as acroread in the AUR were implanted with malicious code.
- LWN.net. Malware found in the Arch Linux AUR repository[EB/OL]. (2018-07-10)[2026-04-18]. <https://lwn.net/Articles/759461/>. LWN's independent report on the same event, cross-verifying the fact of malicious packages in the AUR.
- openSUSE. Version naming question: 13 -> 42 -> 15 - Why?[EB/OL]. [2026-04-17]. <https://forums.opensuse.org/t/version-naming-question-13-42-15-why/131061>. Discussion in the openSUSE community about the upgrade problems caused by the version number dropping from 42 to 15.
- The Open Group. Register of UNIX® Certified Products[EB/OL]. [2026-04-17]. <https://www.opengroup.org/openbrand/register/brand3622.htm>. EulerOS (not the openEuler community version) passed UNIX 03 certification. “Product Name: Huawei EulerOS 2.0, Registered on: 8-Sep-2016”.
- Gentoo. Benefits of Gentoo[EB/OL]. [2026-03-25]. <https://wiki.gentoo.org/wiki/Benefits_of_Gentoo>. Explains the advantages of Gentoo's source-compilation model in flexibility and performance optimization.
- Gentoo. The philosophy of Gentoo[EB/OL]. [2026-03-25]. <https://www.gentoo.org/get-started/philosophy/>. Introduces Gentoo's design philosophy, centered on user-choice freedom and compilation customization.
- Arch Linux. Arch compared to other distributions[EB/OL]. [2026-03-25]. <https://wiki.archlinux.org/title/Arch_compared_to_other_distributions>. Compares Arch Linux with other distributions in package management and rolling-update strategy.
- Stroustrup B. The Design and Evolution of C++[M]. Translated by QIU Zongyan. Beijing: Posts & Telecom Press, 2020. ISBN: 978-7-115-49711-6. The creator of the C++ language details in detail the design decisions and evolution of the language.
- UnionTech Security Response Center. deepin-devicemanager Command Injection Vulnerability Security Advisory (UTSA-2024-003941)[EB/OL]. [2026-04-04]. <https://src.uniontech.com/#/security_advisory_detail?utsa_id=UTSA-2024-003941>. Discloses the technical details and impact scope of the deepin device-manager command-injection vulnerability.
- Fedora Project. Fedora Council Charter[EB/OL]. [2026-04-04]. <https://docs.fedoraproject.org/en-US/council/>. The Fedora project is wholly controlled by Red Hat.
- Fedora Project. Fedora and Red Hat Enterprise Linux[EB/OL]. [2026-04-18]. <https://docs.fedoraproject.org/en-US/quick-docs/fedora-and-red-hat-enterprise-linux/>. “Fedora is a kind of 'upstream' of Red Hat Enterprise Linux,” Fedora is RHEL's upstream.
- CentOS Project. CentOS Stream documentation[EB/OL]. [2026-04-18]. <https://docs-centos-org-b1e6ff.gitlab.io/stream-docs/>. This documentation describes CentOS Stream's positioning as RHEL's midstream development branch.
- mdd3135. Do the deepin developers not test?[EB/OL]. Deepin Technology Forum. (2021-04-03)[2026-04-04]. <https://bbs.deepin.org/post/218041>. Community users' questioning and discussion of the Deepin system's software quality.
- Gentoo Foundation. Gentoo offers a full range of binary packages[EB/OL]. (2023-12-29)[2026-04-04]. <https://www.gentoo.org/news/2023/12/29/Gentoo-binary.html>. Gentoo binary packages.
- NixOS Wiki. NixOS[EB/OL]. [2026-04-18]. <https://wiki.nixos.org/wiki/NixOS>. NixOS's declarative configuration model and the `nixos-rebuild switch` mechanism.

## Exercises

1. In FreeBSD, build a simple Port and write a Makefile that can download, compile, and install a minimal program, verifying the complete build flow of the Ports framework.
2. Use the `tree` or `find` command to traverse FreeBSD's directory tree, and compare and analyze it with the latest LTS version of Ubuntu in terms of how the **/etc**, **/usr**, and **/var** directories are organized.
3. From the standpoint of technical ontology, analyze: when each component of a Linux distribution (kernel, package manager, desktop environment, etc.) can be replaced independently, on what basis is the unity of the concept of “distribution” grounded?
