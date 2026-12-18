# 3.3 An Overview of NetBSD

This section introduces another member of the BSD family, NetBSD. NetBSD is an open source, portable UNIX-like operating system; as an important member of the BSD family, it originated from 4.3BSD Net/2 and 386BSD, and its first release, version 0.8, was published on April 19, 1993 (changes from 4.4BSD-Lite were also introduced thereafter).

NetBSD's academic origins can be traced to the Berkeley Software Distribution (BSD) project at the University of California, Berkeley (UC Berkeley), and it holds a place in the field of operating-system portability research.

This section introduces NetBSD's technical features, ecosystem, and practical applications.

## Technical Features and Ecosystem

NetBSD's [motto](https://www.netbsd.org/about/portability.html) is “Of course it runs NetBSD,” which reflects its technical pursuit of cross-platform compatibility.

NetBSD supports [multiple architectures](https://wiki.netbsd.org/ports/). Among them, Tier I architectures are the platforms officially supported as a strategic priority, and Tier II architectures are platforms that the community evolves and maintains autonomously. NetBSD currently supports 8 Tier I architectures and 49 Tier II architectures, and the breadth of its architecture support ranks among the top of similar operating systems.

NetBSD mainly targets technical enthusiasts and developers; for ordinary users it has a certain learning curve, and developers are the system's core users.

The [pkgsrc](https://www.pkgsrc.org/) package-manager framework developed by NetBSD also supports multiple operating systems such as macOS and Linux. pkgsrc implements cross-platform software management with portable build scripts, reflecting NetBSD's portability design philosophy.

NetBSD provides a Linux compatibility layer that can run some Linux binary programs, mainly supporting command-line tools and basic graphical applications.

In terms of hardware drivers, NetBSD ships with the i915 graphics driver and AMD-related drivers, and supports UEFI booting and NVMe storage devices.

NetBSD's NVIDIA graphics support extends roughly to the Pascal architecture (GeForce GTX 10 series). For related information, see [nouveau / NetBSD](https://nouveau.freedesktop.org/NetBSD.html) and [nouveau(4) - NetBSD Manual Pages](https://man.netbsd.org/nouveau.4) (for the specific hardware-support list).

## Ways to Support the Project

The simplest way to support the NetBSD project is to donate through [GitHub Sponsors](https://github.com/sponsors/netbsd). ~~You can also get a GitHub badge~~ [~~Public Sponsor~~](https://github.com/orgs/community/discussions/19916)~~.~~

> **Tip**
>
> After payment, the payment method will be bound. To unbind it, you can contact GitHub support to [submit a ticket](https://support.github.com/), which is usually handled within one working day.

You can also donate through [Donate using Stripe](https://www.netbsd.org/stripe.html), which supports payment methods such as China UnionPay and Google Pay.

## ZFS on NetBSD

ZFS (Zettabyte File System), as a fully featured enterprise-class file system, also has a corresponding implementation on NetBSD. The following are related resources:

- The manual page [zfs(8) - NetBSD Manual Pages](https://man.netbsd.org/zfs.8), providing the official command reference for the ZFS file system
- [Finish ZFS](https://wiki.netbsd.org/projects/project/zfs/), a progress report on the ZFS porting project
- [Google Summer of Code 2007](https://developers.google.com/open-source/gsoc/2007?hl=zh-cn), recording the early stages of the plan to introduce ZFS
- [Google Summer of Code zfs-port project](https://blog.netbsd.org/tnf/entry/google_summer_of_code_zfs), the official technical report on the ZFS porting project
- [Root On ZFS](https://wiki.netbsd.org/root_on_zfs/), providing a guide to installing on a ZFS root partition
- [NetBSD zfs Wiki](https://wiki.netbsd.org/zfs/), the NetBSD ZFS wiki, recording the process by which NetBSD introduced ZFS code—initially ported from OpenSolaris, imported into the NetBSD base system in 2009, and in 2018 re-based on FreeBSD's OpenZFS implementation for a more modern ZFS experience

In the NetBSD source code, the earliest visible ZFS commit is [Import Opensolaris source code used with zfs port. Zfs code si from date](https://github.com/NetBSD/src/commit/c1cb2cd89c023350f357f813e12b526f6f71002f) (2009). The NetBSD ZFS code was initially ported from OpenSolaris, imported into the base system in 2009, and in 2018 re-based on FreeBSD's OpenZFS implementation. As of 2026, the ZFS code is still maintained (for example, regular commits are visible under the src/external/cddl/osnet path), but there are several known issues (such as insufficient kernel stack space on some architectures and high ARC memory usage).

## References

- The NetBSD Foundation. Information about NetBSD 0.8[EB/OL]. [2026-04-14]. <https://www.netbsd.org/releases/formal-0.8/>. The official NetBSD project release page; it records that NetBSD 0.8 was published on April 19, 1993.
- The NetBSD Foundation. The History of the NetBSD Project[EB/OL]. [2026-04-18]. <https://www.netbsd.org/about/history.html>. The official NetBSD project history, recording that NetBSD originated from 4.3BSD via Net/2 and 386BSD.
- The NetBSD Foundation. NetBSD Portability[EB/OL]. [2026-04-14]. <https://www.netbsd.org/about/portability.html>. The official NetBSD portability statement, explaining the cross-platform support strategy.
- The NetBSD Foundation. Platforms Supported by NetBSD[EB/OL]. [2026-04-18]. <https://wiki.netbsd.org/ports/>. The official NetBSD architecture-support page, currently with 8 Tier I and 49 Tier II architectures.
- The NetBSD Foundation. pkgsrc -- The NetBSD Packages Collection[EB/OL]. [2026-04-14]. <https://www.pkgsrc.org/>. The official pkgsrc package-manager framework site, providing a cross-platform software-management solution.
- The NetBSD Foundation. zfs(8) -- NetBSD Manual Pages[EB/OL]. [2026-04-14]. <https://man.netbsd.org/zfs.8>. The manual page for the ZFS file system commands on NetBSD.
- The NetBSD Foundation. NetBSD ZFS Wiki[EB/OL]. [2026-04-14]. <https://wiki.netbsd.org/zfs/>. The NetBSD ZFS wiki, recording the ZFS porting progress and usage guide.
- Nouveau Wiki. Feature Matrix[EB/OL]. [2026-04-16]. <https://nouveau.freedesktop.org/FeatureMatrix.html>. The Nouveau driver feature-support list, listing a feature comparison across GPU architectures.
- Nouveau Project. CodeNames[EB/OL]. [2026-04-17]. <https://nouveau.freedesktop.org/CodeNames.html>. The nouveau GPU architecture and code-name mapping.

## Exercises

1. Analyze the evolution of the term “distribution.”
