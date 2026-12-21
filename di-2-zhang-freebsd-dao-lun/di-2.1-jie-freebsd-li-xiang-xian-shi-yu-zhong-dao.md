# 2.1 FreeBSD: Ideals, Reality, and the Middle Way

## Who Uses FreeBSD

The following are some typical cases of use.

![Who Uses FreeBSD](../.gitbook/assets/who-uses-freebsd.png)

Image source: [FreeBSD Foundation promotional image](https://i.imgur.com/qW0IePB.png).

- Warner Bros. The Matrix[EB/OL]. [2026-03-26]. <https://movie.douban.com/subject/1291843/>. The special effects for The Matrix were made on a cluster of FreeBSD machines. See also Urban M, Tiemann B. FreeBSD Unleashed[M]. Wisdom East Studio, trans. Beijing: China Machine Press, 2002: 2. ISBN: 978-7-111-10201-4. And FreeBSD Project. FreeBSD Press Release: April 22, 1999[EB/OL]. (1999-04-22)[2026-03-26]. <https://www.freebsd.org/press/press-rel-1/>
- The New Stack. Apple's Open Source Roots: The BSD Heritage Behind macOS and iOS[EB/OL]. [2026-03-26]. <https://thenewstack.io/apples-open-source-roots-the-bsd-heritage-behind-macos-and-ios/>. Apple's operating systems such as macOS and iOS draw heavily on the BSD (not only FreeBSD) technology stack. BSD can be called the open-source bedrock of macOS.
- Sony. FreeBSD Kernel[EB/OL]. [2026-03-26]. <https://www.playstation.com/en-us/oss/ps4/freebsd-kernel/>. The operating system used by Sony's game consoles the PlayStation 4 (PS4) and PlayStation 5 (PS5) is based on FreeBSD. The CellOS of the PlayStation 3 (PS3) and the operating system of the PlayStation Vita (PSV) are likewise built on FreeBSD and NetBSD.
- FreeBSD Foundation. Netflix Case Study[EB/OL]. [2026-03-26]. <https://freebsdfoundation.org/netflix-case-study/>. Nearly all of Netflix's network activity (content caching/CDN) runs on FreeBSD devices.
- QNX. Search Results[EB/OL]. [2026-03-26]. <https://www.qnx.com/developers/docs/8.0/search.html?searchQuery=freebsd>. The QNX operating system. QNX is a microkernel real-time operating system (RTOS) whose kernel is developed independently and is not based on FreeBSD. QNX was formerly the operating system of BlackBerry phones. QNX is now widely used as an automotive safety operating system: in mainstream cockpit architectures, the QNX Hypervisor is responsible for the safety-critical domain (such as the instrument cluster and ADAS), while running Android Automotive as a guest operating system in a virtual machine to provide infotainment functions (see: BlackBerry QNX. QNX Hypervisor 8.0[EB/OL]. [2026-04-17]. <https://blackberry.qnx.com/en/products/foundation-software/qnx-hypervisor>). QNX is widely adopted in new-energy vehicles in China and holds an important market share in automotive safety-critical systems. QNX reuses FreeBSD code in its next-generation network stack io-sock (from QNX 8.0 onward) and in some userland components; the older network stack io-pkt reused NetBSD code.
- Dell. PowerScale OneFS: Understanding Source-Based Routing[EB/OL]. (2024-05-28)[2026-03-26]. <https://www.dell.com/support/kbdoc/zh-cn/000020056/isilon-onefs-understanding-source-based-routing-sbr-in-isilon?lang=zh>. Dell EMC Isilon: the operating system OneFS used by Dell's Isilon (an enterprise NAS storage device) is based on FreeBSD (OneFS 8.2 is based on FreeBSD 11; the FreeBSD base version of OneFS 9.x is not public).
- Beckhoff. TwinCAT/BSD: operating system for Industrial PCs[EB/OL]. [2026-03-26]. <https://www.beckhoff.com/en-en/products/ipc/software-and-tools/twincat-bsd/>. TwinCAT/BSD, the operating system of Beckhoff's automation control systems, combines the TwinCAT real-time core with FreeBSD and is applied to industrial PC platforms.
- OpenHarmony. kernel_liteos_a[EB/OL]. [2026-03-26]. <https://gitee.com/openharmony/kernel_liteos_a/tree/master>. The OpenHarmony LiteOS kernel incorporates FreeBSD code for drivers and similar purposes.

### References

- FreeBSD Foundation. Read how organizations are using FreeBSD across the globe[EB/OL]. [2026-03-25]. <https://freebsdfoundation.org/end-user-stories/>. An official compilation of typical FreeBSD use cases across the fields, maintained by the FreeBSD Foundation.

## Why Choose FreeBSD

### Core reason: FreeBSD seeks the ideal middle way in this ever-changing world

Compared with most mainstream operating systems or kernels, FreeBSD keeps ABI stability within the STABLE branch, while its kernel API is not guaranteed to be compatible across versions.

The FreeBSD project as a whole is conservative in style and follows the Principle of Least Astonishment (POLA), that is, designs must match users' habits, expectations, and capabilities. Its configuration files and system components do not change frequently, and migration between major versions is handled with great care. FreeBSD also treats breaking changes with caution, requiring ABI stability within a major version.

FreeBSD remains stable not only over its lifetime but also in its major-version updates, which are coherent and stable, so that migration between major versions is convenient. Software versions on FreeBSD can be updated on a rolling basis, without being locked to a particular version (such as Python).

### General reasons for choosing FreeBSD

- Seeking both the stability and the novelty of software: needing both binary packages and the ability to install from source. Apart from FreeBSD, few open source systems have both of these characteristics (~~Void Linux, forget about it~~).
- BSD grants a purer freedom: rather than guaranteeing freedom by restricting freedom, it achieves true freedom through trust and openness.
- FreeBSD is the fruit of academic engineering practice and a modern continuation of the UNIX philosophy.
- Other operating-system ecosystems are growing increasingly fragmented, while FreeBSD's integrated design avoids the ongoing dilemma of choice; but this is not a restriction, and you may modify things freely as needed.
- BSD is a complete operating system, not merely a kernel. The kernel and the base system are maintained as one project. Lacking the concept of a base system brings constant confusion and a counter-intuitive experience.
- FreeBSD is completely BSD-ized: apart from third-party projects, its base system contains no GPL code.
- A single, unified central repository, rather than a separate kernel project.
- Convenient for readers to learn operating-system-related courses: in the past, most operating-system courses were really “kernel principles and practice,” **not** genuine “operating system” courses.
- The FreeBSD project is led by a core team.
- Both the FreeBSD community and its developers embrace the philosophy that “slow is fast, and fast is slow.” ~~We do need to slow down for a while, examine everything about ourselves, both knowledge and self. Spend some time on the flowers and pebbles by the roadside; perhaps that is not wasted time, and it is not idleness.~~

- Education and research: the FreeBSD project integrates the kernel and userland in the same code repository, which greatly facilitates research and learning; the code comments are clear and rich, making it easy to look up how a particular feature is implemented.

> **Tip**
>
> You can also look at the reasons for choosing FreeBSD from more perspectives:
>
> - From the perspective of Buddhism: because of affinity. All things arise from conditions and are empty in themselves; beings gather when conditions are present, and whoever meets is destined to part. All the myriad phenomena are like this.
>
> - From the perspective of Christianity: it is the Lord's guidance. God created the world in the eternal present. Just as in Exodus, it looks like a choice, but in fact it is the Lord's arrangement.
>
> - From the perspective of Hegel: through dialectical negation. FreeBSD is a direct descendant of UNIX, and many protocols in turn derive from UNIX, so it was destined to arrive here.

### Technical reasons for choosing FreeBSD

- FreeBSD separates the base system's configuration files from third-party software's configuration files, and separates system-level configuration files from user configuration files. FreeBSD's file-system hierarchy follows clear organizational principles. ~~No more having to use the `find` command everywhere to figure out where a particular `.conf` file was installed.~~

```sh
FreeBSD file-system hierarchy

/ (root directory)
├── /etc/          ← base-system configuration files
│   ├── rc.conf         system-level configuration
│   ├── sysctl.conf     kernel parameters
│   └── ...
├── /usr/
│   ├── /usr/local/ ← third-party software (Ports/Pkg)
│   │   ├── etc/         third-party software configuration
│   │   ├── bin/         third-party executables
│   │   └── ...
│   └── /usr/src/   ← system source code (optional)
├── /home/         ← user home directories (user-level configuration)
└── /var/          ← logs, caches, and other mutable data

System configuration and third-party configuration are strictly separated and do not interfere with each other
```

- Because the base system exists, third-party software hardly affects the system's stability. FreeBSD keeps a balance between software updates and system stability.
- The base system is completely BSD-ized and contains no GPL code. Note: only the third-party software in **sys/contrib** contains a small amount of GPL 2.0-licensed code, and no GPL 3.0-licensed code.
- Software can be compiled and installed from source through BSD's Ports, and configured freely.
- Software versions are not locked. Common system-dependency software such as Python and GCC are examples. But all FreeBSD systems share the same Ports, so the versions of third-party software are the same whether the system is old or new; only a few pieces of software and system versions are hard-bound, and everything else can be updated rolling.
- Because of the Ports system, older FreeBSD systems can still obtain and compile software normally; software updates are not cut off once a system reaches its end of life (EoL).
- In the FreeBSD project, documentation is not an afterthought. The FreeBSD doc project has equal standing with the src project, with no primary or secondary status.
- It is convenient to configure the root partition (**/**) to use the ZFS file system. ZFS is recognized as one of the most feature-complete file systems.
- A major-version release cycle of once every two years and a maintenance cycle of four years (adjusted from the original five years from FreeBSD 15 onward) guarantee FreeBSD's stability.
- Jail requires no extra installation or maintenance of an underlying virtualization stack, and does not need to start a complete operating-system kernel and userland for each instance, saving system resources; bhyve virtualization is likewise built into the base system, but, as a hypervisor, each instance must run a complete guest operating system.
- The traditional BSD init boot, returning to simplicity and to the transparency of plain text.
- The DTrace framework and the GEOM storage framework.
- The Linux binary compatibility layer can run Linux software; under syscall-intensive workloads there is a small performance overhead, while compute-intensive tasks run close to native performance.
- FreeBSD drivers exist as kernel modules, which can be loaded and unloaded dynamically, so that hardware can be managed on demand.
- FreeBSD embraces the idea that everyone may develop freely: you can [submit code](https://github.com/freebsd/freebsd-src/pulls) directly on GitHub, or register an account and submit large changes at <https://reviews.freebsd.org/>.
- FreeBSD's code style is BSD KNF (Kernel Normal Form), based on the CSRG's KNF specification; its brace layout is a variant of the K&R style (the opening brace of a function stands alone on its own line, while the opening brace of a control statement is on the same line as the statement), consistent with the K&R style used in Kernighan & Ritchie's classic *The C Programming Language* (Chinese edition: Kernighan B W, Ritchie D M. The C Programming Language[M]. Xu Baowen, Li Zhi, trans. 2nd ed. Beijing: China Machine Press, 2019. ISBN: 978-7-111-61794-5.).

#### References

- FreeBSD Foundation. Submitting GitHub Pull Requests to FreeBSD[EB/OL]. [2026-03-25]. <https://freebsdfoundation.org/our-work/journal/browser-based-edition/configuration-management-2/submitting-github-pull-requests-to-freebsd/>. Explains the flow and norms by which FreeBSD accepts contributions through GitHub.
- FreeBSD Project. Contribution Guidelines for GitHub[EB/OL]. [2026-03-25]. <https://github.com/freebsd/freebsd-src/blob/main/CONTRIBUTING.md>. The official guidance and requirements for contributing to the FreeBSD source code.
- Linux Kernel Documentation. Linus Torvalds is the final arbiter of whether a change enters the Linux kernel[EB/OL]. [2026-03-25]. <https://www.kernel.org/doc/html/latest/translations/zh_CN/process/submitting-patches.html>. Shows the centralized decision-making model of Linux kernel development.
- Linux Kernel Documentation. Linux kernel coding style[EB/OL]. [2026-03-25]. <https://www.kernel.org/doc/html/latest/process/coding-style.html>. The norms and formatting requirements for Linux kernel code style.
- Linux Kernel Documentation. Linux kernel development is a relatively closed process[EB/OL]. [2026-03-25]. <https://www.kernel.org/doc/html/latest/process/submitting-patches.html>. Explains the participation threshold and process of Linux kernel development.
- Cdaemon. Sandbox Your Program Using FreeBSD's Capsicum[EB/OL]. [2026-03-25]. <https://cdaemon.com/posts/capsicum>. The basic principles and usage of FreeBSD's security-sandbox framework.

### The social significance of choosing FreeBSD

#### The bias of the Linux ecosystem under Red Hat's influence

Mainstream Linux projects such as GNOME, Xorg (X11), D-Bus, systemd, PulseAudio, Wayland, and PipeWire are in fact significantly influenced by Red Hat, and most are hard to adapt fully to other UNIX-like operating systems.

The absence of FreeBSD desktop components today stems largely from a strong dependence on Linux-specific function libraries, for example the `iproute2` package that contains the `ip` command. A more important reason is that these desktops or components are deeply bound to or forcibly dependent on systemd, for example `NetworkManager`. Projects such as Samba are developed with Linux at their center and pay insufficient attention to compatibility with non-Linux platforms. The FreeBSD community calls this phenomenon “Linuxism.”

The consequences of such behavior are not yet known, but such programs are becoming more numerous and are trending toward the mainstream. Many developers (of programs such as `todesk`) no longer consider compatibility with traditional init systems. Java programs are also gradually losing portability; because of such binding problems, Eclipse updates on FreeBSD once lagged for a long time. If this trend continues, the portability of programs that can run on Linux may decrease further.

The difficulty FreeBSD faces today, other systems may face in the future.

- Choosing FreeBSD means choosing to keep the roots of free software.
- Choosing FreeBSD means choosing to keep a genuinely free operating system. The open-source cause can continue, and the true UNIX philosophy can be practiced.

##### References

- D'Pong P. Bug 562443 - SWT spams temp folder with innumerable folders[EB/OL]. (2020-05-26)[2026-04-05]. <https://gitlab.simantics.org/simantics/eclipse/eclipse.platform.swt/-/commit/19153b908d6d4cedcbd59824686717502cfde4f7>.
- FreshPorts. java/eclipse[EB/OL]. [2026-06-06]. <https://www.freshports.org/java/eclipse/>. As of 2026, the Port **java/eclipse** has resumed active maintenance.
- FreeBSD Forums. Are Linuxisms impossible to overcome when porting?[EB/OL]. [2026-06-07]. <https://forums.freebsd.org/threads/are-linuxisms-impossible-to-overcome-when-porting.45805/>.

#### A major donation event by the FreeBSD Foundation

> Last week I donated one million US dollars to the FreeBSD Foundation. The FreeBSD Foundation supports the open source operating system FreeBSD. FreeBSD helps millions of programmers follow their passions and realize their ideas. I am one of the beneficiaries. In the late 1990s, I began using FreeBSD; I was poor at the time and lived in government-provided housing. In a sense, FreeBSD helped me escape poverty—the main reason I could join Yahoo! was that they used FreeBSD, and that was my preferred operating system. Years later, when Brian and I began creating WhatsApp, we still used FreeBSD to support our server operations, and we do to this day.
>
> I am publishing this donation so that more people can see the beneficial work done by the FreeBSD Foundation and are inspired to support FreeBSD as well. We all benefit. If FreeBSD can continue to offer opportunities to people like me, help more children of immigrants rise out of poverty, and help even more start-ups succeed, even achieve transformative results.
>
> — Jan Koum, former CEO and founder of WhatsApp (FreeBSD Foundation. Updated! – FreeBSD Foundation Announces Generous Donation and Fundraising Milestone[EB/OL]. (2014-11-17)[2026-04-05]. <https://freebsdfoundation.org/blog/updated-freebsd-foundation-announces-generous-donation-and-fundraising-milestone/>.)

#### Honesty and Trustworthiness

A system like FreeBSD, which runs silently in the background so that few users ever notice it, is thoroughly proven. If it crashed with blue screens, kernel panics, or “internal errors,” or printed `You are in emergency mode`, `BusyBox (initramfs)`, or `grub rescue>` from time to time, that would at least remind users of its existence.

At present, some companies that use Linux as a dedicated-device operating system or build commercial products on other GPL software do not strictly comply with the GPL when publishing their modified code. Some domestic Chinese companies understand too little of the GPL, regarding “free” as the only consideration. Commercial products by companies that take measures to evade the GPL's mandatory open-source requirements have doubtful compliance and technical credibility. It is not rare to see open-source software trademarks being squatted. By comparison, companies that adopt FreeBSD are more standardized and reliable in license compliance and have genuinely promoted the wide reuse of BSD code. Although some consider FreeBSD to be in decline, in fact a great many users may have benefited all along from FreeBSD technology.

##### References

- Wang Bo. The Future of FreeBSD in China[M]// Wang Bo. *FreeBSD Usage Encyclopedia* (《FreeBSD 使用大全》). 2nd ed. Beijing: China Machine Press, 2002: Preface. ISBN: 978-7-111-10286-1. Discusses the development prospects and application prospects of FreeBSD in China.

## FreeBSD's current technical limitations

FreeBSD has many advantages, but it also faces real challenges.

- Large technology companies support FreeBSD insufficiently: for example, GitHub Actions requires third-party tools (such as `vmactions/freebsd-vm`) for CI/CD, and NVIDIA CUDA is unsupported, leaving a lag in the age of AI and LLMs.
- The FreeBSD project lacks attention and investment in regions outside Europe and North America.
- Compared with the “benevolent dictator for life” model in other open source projects, collective leadership shows no clear advantage in the FreeBSD project and can even lead to diffused responsibility and low efficiency (the “collective action problem”). Some core members responsible for FreeBSD subprojects understand and follow the project itself insufficiently, and find it hard to make effective decisions and take responsibility when facing several problems.
- The FreeBSD project as a whole is conservative in style; introducing new technologies often takes years and spans several major versions. Usually one must wait until an existing technology has been superseded by one or two generations before a new one is introduced, and even after introduction it often lacks follow-up attention and maintenance development.
- The FreeBSD system is in some respects not yet modernized and lacks certain features common to contemporary operating systems. There is still much room for improvement, especially in embedded areas.
- FreeBSD provides no preconfigured desktop environment in the base system.
- FreeBSD's hardware-driver support is relatively limited.
- There are relatively few learning resources about FreeBSD.
- There are fewer FreeBSD developers, and feedback to external contributors is often not timely.
- Feedback from the FreeBSD Foundation, journals, and bug-report systems to external contributors is also often not timely.
- The FreeBSD documentation project once stagnated for years; submissions by individual contributors, apart from quarterly reports, were in fact hard to accept, and the src and Ports projects are likewise hard to accept new individual contributors.
- Secure Boot is not fully supported; EFI binaries must be signed manually.
- Support for TPM is limited.
- Because some software depends on Linux-specific features (Linuxism), several pieces of software cannot be ported directly.
- The two main file systems supported by FreeBSD, ZFS and UFS, can usually only grow in storage space and are hard to shrink directly (ZFS can remove a mirror or a non-redundant top-level vdev with `zpool remove` since FreeBSD 13.0, but cannot remove a raidz vdev, and requires the `device_removal` feature flag to be enabled; UFS does not support shrinking).
- FreeBSD lacks an upper-layer application ecosystem for end users, and the virtualization technology bhyve also needs improvement.

### References

- FreeBSD Foundation. FreeBSD UEFI Secure Boot[EB/OL]. [2026-06-06]. <https://freebsdfoundation.org/freebsd-uefi-secure-boot/>.
- OpenZFS. zpool-remove(8)[EB/OL]. [2026-06-07]. <https://openzfs.github.io/openzfs-docs/man/v2.2/8/zpool-remove.8.html>. A mirror or a non-redundant top-level vdev can be removed with zpool remove, but a raidz vdev cannot be removed.

## Exercises

1. Look around you and analyze which products nearby are built on the FreeBSD operating system.
