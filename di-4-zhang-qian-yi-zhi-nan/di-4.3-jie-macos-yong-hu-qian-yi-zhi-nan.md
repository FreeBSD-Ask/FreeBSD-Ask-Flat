# 4.3 A Migration Guide for macOS Users

macOS shares a great deal of BSD infrastructure with FreeBSD, so moving from macOS to FreeBSD makes getting started with the command line easier than moving from Windows.

## The Shared BSD Lineage

From a historical point of view, the core layer (Darwin) of macOS (and the iOS, iPadOS, and other systems derived from it) is based on BSD code and incorporates other technologies.

```sh
Original Unix
        |
        V
     4.3 BSD ------------------------------------------------------+
        |                                                          |
        +----------------------+                                   | (Based on 4.3 BSD)
        |                      |                                   V
        V                      V                           CMU Mach Project
   4.3BSD-Reno             386BSD 0.1                              |
        |                      |                                   V
        |                      V                                 Mach
        V                 FreeBSD 1.0                              |
   4.4BSD-Lite                 |                   +---------------+---------------+
                               |                   |                               |
                               V                   V                               V
                        FreeBSD 4.x/5.x        OSFMK 7.3                     NeXT Mach 2.5
                               |            (Based on Mach 3.0)              (Integrated 4.3 BSD)
                               |                   |                               |
                               |                   |                       +-------+
                               |                   |                       |       |
                               |                   |                       |       V
                               |                   |                       |    NeXTSTEP
                               |                   |                       |       |
                               |                   |                       |       V
                               |                   |                       |    OPENSTEP
                               |                   |                       |       |
                               |                   |                       |       V
                               |                   |                       |    Rhapsody
                               |                   |                       |       |
                               +---+               |                       |       |
                                   |               |                       |       |
                                   V               V                       V       |
                               +-----------------------------------------------+   |
                               |                   XNU Kernel                  |   |
                               |                                               |   |
                               |        (OSFMK 7.3 Based on Mach 3.0          |   |
                               |        + FreeBSD VFS/Networking)              |   |
                               +-----------------------------------------------+   |
                                                       |                           |
                                                       V                           |
                                                     Darwin                        |
                                       (XNU Kernel + FreeBSD Userland)             |
                                                       |                           |
                                                       +---------------------------+
                                                                     |
                                                                     V
                                                                   macOS
                                                      (Darwin + Aqua UI + Cocoa)
```

The macOS family of operating systems can be seen as an independent, BSD-like branch, on equal footing with systems such as OpenBSD, NetBSD, and FreeBSD.

| Component | Source |
| --------- | ------ |
| XNU kernel | Based on the Mach microkernel (CMU), the NeXTStep/OpenStep architecture, integrating the BSD subsystem (originally from 4.3BSD, integrated via NeXTSTEP, with Apple continuously syncing code from newer FreeBSD versions) |
| Network stack | The BSD/FreeBSD TCP/IP stack as the core (IPv4/IPv6), including the IOKit driver interface; NKE (Network Kernel Extensions) |
| Virtual file system | Based on the BSD VFS, supporting file systems such as HFS+, APFS, and UFS |
| User-space tools | BSD user-space tools (such as `ls`, `cp`, `grep`), modified and enhanced by Apple |
| Memory management | Mach virtual memory management (VM), partially influenced by the BSD memory-management mechanisms, supporting paging, protection, and shared memory |
| Process model | Mach IPC, Security Trailors, and mandatory access control (MAC) mechanisms, supporting multitasking and security policies |

## Basic Comparison

| Feature | macOS | FreeBSD | Notes |
| ------- | ----- | ------- | ----- |
| shell | zsh | sh | FreeBSD can optionally support zsh |
| privilege escalation | sudo | Optional | FreeBSD can optionally support sudo |
| Software management (binary packages) | Optional, usually Homebrew | pkg | / |
| Software management (source-based) | MacPorts | Ports | MacPorts derives from Ports |
| Firewall | pf (Packet Filter) | Multiple firewalls including built-in pf (Packet Filter) | Optional |
| Service management | launchd (the `launchctl` command) | BSD init + the RC system | / |
| Compilers | Clang + LLVM | Clang + LLVM | / |
| Lifecycle | 3 years | 4 years | / |
| File system | APFS (default) | ZFS (default) | / |
| UNIX certification | Certified per version | Not certified | / |

> **Note**
>
> Many command-line tools in macOS (such as `sed`, `grep`, and `awk`) are older versions and differ from the current FreeBSD versions.

## Comparing APFS and ZFS File Systems

| Feature | APFS | ZFS |
| ------- | ---- | --- |
| Checksums | Metadata only | Metadata + data (end to end) |
| Snapshots | Supported | Supported |
| Copy-on-write | Supported | Supported |
| Compression | Supports transparent compression (such as LZFSE, enabled manually), not automatic real-time compression | Supported (LZ4, GZIP, ZSTD, etc.) |
| Encryption | Natively supported | Natively supported |
| Deduplication | No global deduplication | Supported |
| Clones | Supported | Supported |
| RAID | No | RAID-Z / RAID-Z2 / RAID-Z3 |
| Space sharing | Volumes share within a container | Datasets share within a storage pool |
| Maximum file size | 8 EiB | 16 EiB |
| Maximum pool/container size | 8 EiB | 2^128 bytes (theoretical addressing limit) |
| Case sensitivity | Insensitive by default | Case-sensitive by default (adjustable via properties) |

macOS's APFS is case-insensitive by default, while FreeBSD's ZFS and UFS are both case-sensitive by default.

## References

- Apple Inc. Darwin[EB/OL]. [2026-04-18]. <https://opensource.apple.com/>. Apple's open-source Darwin operating-system base, including the XNU kernel and BSD subsystems.
- LEVIN J. Mac OS X & iOS Internals[M]. Translated by ZHENG Siyao, FANG Peici. Beijing: Tsinghua University Press, 2014. ISBN: 978-7-302-34867-2.
- Jason Perlow. Apple's Open Source Roots: The BSD Heritage Behind macOS and iOS[EB/OL]. (2024-07-08)[2026-03-26]. <https://thenewstack.io/apples-open-source-roots-the-bsd-heritage-behind-macos-and-ios/>. The source for the comparison tables here.
- Apple Inc. File System[EB/OL]. [2026-04-18]. <https://developer.apple.com/documentation/foundation/about-apple-file-system>. Apple's official technical guide to APFS.
- OpenZFS. OpenZFS Documentation[EB/OL]. [2026-04-18]. <https://openzfs.org/wiki/Main_Page>. The OpenZFS project documentation.
