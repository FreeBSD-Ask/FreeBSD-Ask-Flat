# 3.5 An Overview of DragonFly BSD

DragonFly BSD (Chinese: 蜻蜓 BSD) is a UNIX-like system derived from FreeBSD 4.8. The project was launched by Matthew Dillon (an Amiga developer in the late 1980s to early 1990s, and a FreeBSD developer from 1994 to 2003) in June 2003, and officially announced in July 2003 on the [FreeBSD mailing list](https://lists.freebsd.org/pipermail/freebsd-current/2003-July/006889.html).

Dillon launched the DragonFly BSD project because he disagreed with the judgment behind the SMP (symmetric multiprocessing) parallel-computing architecture adopted in FreeBSD 5. SMP is an architecture design in which multiple processors share the same memory space, and he believed this design might introduce unnecessary performance overhead. This technical divergence led to discussions with the FreeBSD core development team and ultimately to an independent project. Despite the difference in technical paths, the DragonFly BSD and FreeBSD projects still maintain a collaborative relationship in areas such as bug fixes and driver updates.

DragonFly BSD inherits FreeBSD 4's technical path while making innovative designs at several key system levels, including a lightweight kernel-thread implementation mechanism and core components such as the HAMMER/HAMMER2 file systems. Some of DragonFly BSD's design ideas were inspired by the AmigaOS architecture.

As of June 2026, DragonFly BSD's latest version is 6.4.2 (released May 2025). The 6.4 series adds support for NVMM, a Type-2 hypervisor, the amdgpu graphics driver, and experimental support for remotely mounting HAMMER2 volumes.

In terms of current hardware support, DragonFly BSD ships with the i915 graphics driver; its architecture supports only the x86-64 platform and provides no Linux compatibility layer. Its DPorts package system is basically compatible with FreeBSD Ports, and the current version is based on the FreeBSD Ports 2024Q3 branch, moving toward 2025Q2. Note that DragonFly BSD's driver support is relatively lagging, especially because graphics-driver updates are slower.

To sponsor DragonFly BSD: [Sponsoring projects](https://www.dragonflybsd.org/donations/), which currently supports only international PayPal.

DragonFly BSD's documentation is relatively outdated, but this does not reflect its actual development progress. DragonFly BSD development is still active, and one should not abandon it because the official documentation is outdated.
