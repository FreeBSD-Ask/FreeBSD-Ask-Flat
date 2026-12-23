# Introduction

The Introduction provides an overall overview of this book, including the book's positioning, its requirements of the reader, its organizational structure, and the meanings of the commands and symbols used in the book.

## Positioning of This Book

This book covers the installation and day-to-day use of FreeBSD 15.x-RELEASE and 14.x-RELEASE, and aims for backward compatibility with earlier versions where possible, while also including some content on 16.0-CURRENT.

This book is aimed primarily at the amd64 (x86-64) and arm64 (AArch64) architectures, and supports other hardware architectures where possible.

The testing environment for this book is Windows 11, kept up to date.

> **Note**
>
> Information such as software version numbers, feature status, and compatibility details in this book reflects the state of affairs at the time of writing; later versions may already differ. When performing operations in practice, always defer to the current official documentation.

## Requirements of the Reader

The difficulty level of this book is calibrated to the standard of a qualified or above-average graduate in a general-computer-science undergraduate program.

However, the reader **does not need** any of the following foundational knowledge:

- Basic concepts of operating systems (processes, memory management, file systems, etc.)
- Experience with command-line operation
- Basic knowledge of computer networks
- English reading ability

We hope that the reader:

- Is alive, and lives happily

## Organizational Structure of the Book

**Chapter 1: First Encounter with FreeBSD**: Introduces what UNIX is, the GNU operating system and the free-software movement, Linux and UNIX-like systems, and what FreeBSD is.

**Chapter 2: Introduction to FreeBSD**: Explores FreeBSD's ideals, reality, and middle way, the FreeBSD project, the FreeBSD development model, and a brief history of FreeBSD.

**Chapter 3: An Overview of BSD Culture and BSD Distributions**: Introduces George Berkeley and the BSD cultural tradition, an overview of BSD licenses, and other BSD distributions such as NetBSD, OpenBSD, and DragonFly BSD.

**Chapter 4: Migration Guide**: Provides migration guides for Windows, Linux, and macOS users, helping users of different operating systems transition smoothly to FreeBSD.

**Chapter 5: FreeBSD Installation Basics**: Introduces preparatory work before installation, the FreeBSD 15 installation guide (AMD64), installation troubleshooting, and how to restore a USB boot drive to a normal storage device in Windows.

**Chapter 6: Installing FreeBSD on Virtualization Platforms**: Introduces how to install FreeBSD with VMware Workstation Pro, VirtualBox, and Hyper-V, as well as installation solutions based on Apple M1 with Parallels Desktop and VMware Fusion Pro.

**Chapter 7: The Command-Line Environment**: Covers virtual consoles and terminals, shell basics, switching shells, command-line basics, text editors, and the fundamentals of compression and decompression.

**Chapter 8: Software Management**: Introduces an overview of the FreeBSD package manager, FreeBSD software repositories, managing binary packages with pkg, installing software from source with Ports, tuning Ports builds, installing software from DVD, and the current state of FreeBSD mirror sites.

**Chapter 9: Network Management**: Introduces computer-networking fundamentals, basic network management, wireless network management, Bluetooth, USB network tethering, and how to configure a system proxy.

**Chapter 10: Graphics Drivers**: Introduces an overview of graphics drivers and the installation and configuration of Intel, AMD, and NVIDIA graphics drivers.

**Chapter 11: The X Window System**: Introduces an overview of the X Window System, display managers, system fonts, and remote desktop.

**Chapter 12: The Wayland System**: Introduces Wayland and Wayland display managers.

**Chapter 13: Desktop Environments**: Introduces the various desktop environments and window managers that run on FreeBSD, including KDE 6 (X11 and Wayland sessions), MATE, Xfce, Cinnamon, LXQt, GNOME, IceWM, and Budgie.

**Chapter 14: Multimedia and External Devices**: Introduces the use of sound cards, printers, webcams, human input devices, audio players, video players, multimedia processing, document viewers, and web browsers.

**Chapter 15: Localization and Input Methods**: Introduces the configuration of localization environment variables, locale configuration for specific languages, and the installation and setup of the Fcitx and IBus input method frameworks, as well as the Wubi input method.

**Chapter 16: System Booting**: Introduces boot loaders, boot messages (dmesg), boot managers and UEFI firmware, processes and daemons, and how to manage services in FreeBSD.

**Chapter 17: User Accounts and Permissions**: Introduces users and basic account management, permissions, user classes, and privilege-escalation tools.

**Chapter 18: System Management**: Explains the system directory structure, the bsdconfig configuration tool, OpenSSH, device resource hints, Cron and Periodic, system log management, the sysctl tool, NTP time synchronization and time zones, and system functions such as live images and system recovery.

**Chapter 19: Updating FreeBSD**: Introduces how to update FreeBSD with freebsd-update and from source, how to update the base system with PkgBase, and how to achieve multi-version coexistence with ZFS boot environments.

**Chapter 20: The Linux Compatibility Layer**: Introduces the architecture of FreeBSD's Linux compatibility layer, covering the building of compatibility environments for various Linux distributions such as Rocky Linux, Ubuntu/Debian/Kali Linux, Arch Linux, Slackware, and Gentoo, as well as how to run and troubleshoot Linux applications such as WeChat, QQ, and WPS Office.

**Chapter 21: Advanced FreeBSD Installation**: Introduces dual-boot installation (installing FreeBSD first and installing FreeBSD later), installing FreeBSD on Tencent Cloud Lightweight Cloud and KVM/QEMU and similar platforms (legacy boot and MBR partition tables), installing FreeBSD on Alibaba Cloud Lightweight Application Servers (UEFI and GPT partition tables), and installing RISC-V FreeBSD with QEMU (on an x86 Windows host).

**Chapter 22: Advanced Networking**: Introduces how to configure the TCP/IP protocol stack, bridges, link aggregation and failover, and VLANs.

**Chapter 23: Storage Management**: Introduces USB storage devices, virtual memory disks, automatic file-system mounting, adding swap partitions, and encrypted swap partitions.

**Chapter 24: The ZFS File System**: Covers the history and reality of ZFS, its features and terminology, storage pool management, updating ZFS storage pools, ZFS administration, ZFS tuning, ZFS delegated administration, updating OpenZFS, and boot environments.

**Chapter 25: The UFS File System**: Introduces an overview of the UFS file system, adding a UFS disk, expanding a UFS disk, UFS disk snapshots, UFS disk quotas, and UFS disk encryption.

**Chapter 26: Other File Systems**: Introduces the use of Windows, Linux, and macOS file systems.

**Chapter 27: Security**: Introduces an overview of information security, account authentication security, resource limits, security levels, and OpenSSL.

**Chapter 28: Security Auditing**: Introduces security event auditing, intrusion detection systems (IDS), third-party vulnerabilities and security advisories, and the Mandatory Access Control framework (MAC framework).

**Chapter 29: Firewalls**: Introduces an overview of firewalls and FreeBSD's built-in firewall systems, including the configuration of ipfirewall (IPFW), IPFilter (IPF), and Packet Filter (PF), as well as the use of tools such as Fail2Ban (based on IPFW, PF, and IPF) and blocklistd.

**Chapter 30: Jail Container Management**: Introduces the basic configuration of FreeBSD's native lightweight virtualization technology Jail, thick Jails, and the use of the Qjail management tool.

**Chapter 31: Linux Jails**: Introduces how to run Linux distributions in a FreeBSD Jail, covering the basics of Linux Jails and the creation of Jails such as Debian, Ubuntu, antiX Linux, and Alpine Linux, as well as GUI configuration in Linux Jails.

**Chapter 32: Virtualization and Container Management**: Introduces how to install Windows 11 with bhyve and vm-bhyve, how to manage bhyve virtual machines through BVCP's web interface, Podman container management, and how to install VirtualBox on FreeBSD.

**Chapter 33: Database Management**: Introduces an overview of databases and the installation and configuration of PostgreSQL, pgAdmin 4, MySQL, and MongoDB on FreeBSD.

**Chapter 34: File Transfer Protocol (FTP)**: Introduces an overview of the File Transfer Protocol (FTP) and the configuration of FTP servers such as Pure-FTPd (based on MySQL), ProFTPD (based on MySQL), and vsftpd.

**Chapter 35: Servers**: Introduces how to set up services such as Rsync data synchronization, Samba file sharing, Network File System (NFS), zero-configuration networking (mDNS/DNS-SD), and the Webmin management platform.

**Chapter 36: Web Servers**: Introduces the deployment of Apache, Nginx, and Caddy web servers, the configuration of PHP, Tomcat, and WildFly application servers, and the deployment of Nextcloud cloud services (based on PostgreSQL), OnlyOffice (based on PostgreSQL), GitLab Enterprise Edition, and OpenList.

**Chapter 37: Monitoring Systems**: Introduces the Zabbix monitoring system (based on PostgreSQL), the deployment of Prometheus monitoring, and the architecture of the Telegraf, InfluxDB, and Grafana monitoring platform.

**Chapter 38: Gaming, Scientific Computing, and Professional Tools**: Introduces the Godot open-source game engine, the Minecraft server and client, the Steam client, the R language, Wine configuration, and the use of research and professional computing tools.

**Chapter 39: Artificial Intelligence**: Introduces artificial-intelligence terms and concepts, the mathematical foundations of Transformers and program demonstrations, selected original readings in the philosophy of AI, and the local deployment of large models and AI programming tools (llama.cpp, Ollama, Claude Code, GitHub Copilot CLI).

**Chapter 40: Development Environments**: Introduces how to set up development environments for languages such as C/C++, Java, Qt, Python, Rust, Go, and Node.js.

**Chapter 41: Development Tools**: Introduces the code-server and clangd development environment, the Vim development environment, debugging FreeBSD with IDA Pro, and the use of the DTrace dynamic tracing tool.

**Chapter 42: Embedded Platforms and Development Environments**: Introduces the installation and use of FreeBSD on the Raspberry Pi, Linux compatibility-layer configuration, the Radxa X4 x86 development board, and how to set up embedded development environments such as STM32, ESP-IDF, and Arduino.

**Chapter 43: The FreeBSD Kernel Architecture**: Introduces the FreeBSD source tree structure, kernel file structure, annotations for machine-dependent and machine-independent kernel options, annotations for GENERIC kernel options (AMD64), how to build a custom kernel, and how to cross-build FreeBSD on Linux.

**Appendix I: Tools and Resources**: Includes the bug-reporting process, subscribing to FreeBSD mailing lists, a guide to participating in FreeBSD development, a brief introduction to microSD card specifications, and how to configure V2Ray and Mihomo.

**Appendix II: References and Glossary**: Lists the core references and the glossary of the whole book.

**Afterword**: Collects literary content related to FreeBSD, including personal stories and reflections.

## The Meaning of Commands and Symbols in This Book

### Permission Indicators

`#` indicates operations performed with `root` privileges, usually obtained through `su`, `sudo`, or `doas`.

`$`, `%` indicate the privileges of an ordinary user. This book typically uses `$` as the prompt for an ordinary user; the FreeBSD official documentation (for example, the Handbook) also often uses `%` as the prompt for an ordinary user.

### Prompt Blocks

#### Note Prompt Block

> **Note**
>
> Content the reader should not ignore.

#### Tip Prompt Block

> **Tip**
>
> Methods that help improve efficiency or shift one's perspective.

#### Warning Prompt Block

> **Warning**
>
> If this is not understood or not performed as required, the operation cannot be completed or may cause serious harm.

### Discussion Questions

> **Discussion Questions**
>
>> The Digital Identity Guidelines issued by the National Institute of Standards and Technology (NIST) (NIST. NIST SP 800-63B-4: Digital Identity Guidelines: Authentication and Authenticator Management[EB/OL]. (2025-07)[2026-04-04]. <https://pages.nist.gov/800-63-4/sp800-63b.html>) state:
>>
>> When a password is used as a single-factor authentication mechanism, it must be required to be at least 15 characters long. Passwords used only as part of a multi-factor authentication process may be shorter, but must be required to be at least 8 characters long.
>>
>> The maximum password length should be allowed to be at least 64 characters.
>>
>> All printable ASCII characters (RFC 20) and space characters should be accepted as part of a password.
>>
>> Unicode characters [ISO/IEC 10646] should be accepted as part of a password. When evaluating password length, each Unicode code point must be counted as one character.
>>
>> Other composition rules (for example, requiring a mix of different character types) must not be enforced for passwords.
>
>> Subscribers must not be required to change their passwords periodically. However, if there is evidence that an authenticator has been compromised, a password change must be forced.
>
>> Subscribers must not be allowed to store hints (for example, reminders about how a password was created), and such hints must not be accessible to unauthenticated claimants.
>
>> When a user chooses a password, knowledge-based authentication (KBA) must not be prompted (for example, "What was your first pet's name?") or security questions used.
>
>> Passwords must be provided in full (not partially), and the entire submitted password must be verified (for example, passwords must not be truncated).
>
>> "In recent years, although many experts have repeatedly criticized the drawbacks of current password rules, banks, Internet platforms, and government agencies largely still cling to these outdated, ineffective, and even harmful rules." (GoUpSec. "Is 'changing your password regularly' the stupidest password rule?"[EB/OL]. (2024-09-27)[2026-04-04]. <https://www.goupsec.com/news/17579.html>.)
>
> Question: Does the "knowledge" we take for granted really have a solid and reliable foundation? What we cling to—is it a legacy of inheritance, or is it a bad custom? How does one draw the line between the two?

Discussion Questions are intended to help readers who are willing to explore and to keep questioning. This form resembles common after-class exercises, with the difference that the placement of Discussion Questions is random. It should be noted that, although certain positions and understandings may be presupposed, the answers are usually open and depend on the reader themselves. In addition, if a reader feels tired, they may choose to skip them.

### Special Sections

```text
Troubleshooting and Unfinished Business
```

Intended to leave in place existing problems, directions for improvement, or unresolved mysteries, in the hope of later generations' wisdom.

```text
After-Class Exercises
```

Purely theoretical chapters are usually followed by "After-Class Exercises" to help readers deepen their study of the chapter's content.

### Strikethrough

~~Why must people live? The more one seeks to explore the meaning of life, the more one sinks into confusion.~~ — "Caligula" (Junichi Wada, dir. Caligula[V]. Japan: Caligula Production Committee, 2018. <https://www.bilibili.com/bangumi/media/md77552>.), title of Episode 3.

~~Right-clicking in KDE 6 on Wayland causes the screen to go black~~ (Note: In July 2025, this issue was fixed via a qt6-wayland patch)

Strikethrough indicates outdated content or playful text; it does not belong to the main text. If you cannot understand the allusion involved, you may skip it directly without affecting your reading.

## pkg and Ports

FreeBSD provides two ways to install software: pkg (binary package management) and Ports (source-code compilation). Each of these two approaches has its own advantages; you may choose to use one according to actual needs, or mix them.

pkg is FreeBSD's binary package manager, which provides fast, convenient installation through precompiled software packages and is suitable for most users' daily use. Ports, meanwhile, provides a way to compile and install from source code, allowing users to customize configuration options as needed, and is suitable for scenarios that require customization or optimization.

> **Please Note**
>
> Ports usually correspond to the HEAD branch. It is recommended to keep pkg and Ports on the same mainline, that is, to choose `latest` for both. You may also use the quarterly branch of Ports that corresponds to pkg yourself, such as `2025Q1`.

If you want to install the software `yyy`, and `yyy` is `xxx/yyy` in Ports, then the path is **/usr/ports/xxx/yyy**.

You may first install a binary software package with pkg, which works the same as with most Linux distributions:

```sh
# pkg install yyy
```

You may also use the following form:

```sh
# pkg install xxx/yyy
```

Or use the abbreviated form:

```sh
# pkg ins yyy
```

You may also compile and install with Ports:

```sh
# cd /usr/ports/xxx/yyy
# make install clean
```

The system will successively pop up configuration windows for the user to choose from. If you adopt the default options, you may run the following command:

```sh
# cd /usr/ports/xxx/yyy
# make BATCH=yes install clean
```

If you need to configure all dependencies at once:

```sh
# cd /usr/ports/xxx/yyy
# make config-recursive # Ask recursively until all dependency configuration is complete
# make install clean
```
