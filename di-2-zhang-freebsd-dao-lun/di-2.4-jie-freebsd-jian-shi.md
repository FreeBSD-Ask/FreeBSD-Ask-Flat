# 2.4 A Brief History of FreeBSD

```text
Key milestones in FreeBSD's development

1961 │ CTSS time-sharing system
1969 │ UNIX is born
1973 │ The UNIX kernel is rewritten in C
1978 │ 1BSD is released
1983 │ 4.2BSD is released
1991 │ Net/2
1992 │ 386BSD
1993 │ The FreeBSD project is founded (June 19)
1994 │ FreeBSD Ports; USL lawsuit settled
2000 │ Jail; FreeBSD Foundation founded; kqueue
2008 │ ZFS enters FreeBSD
2012 │ Clang/LLVM becomes the default compiler
2020 │ The src repository migrates to Git
2025 │ PkgBase is introduced (15.0-RELEASE)
2026 │ A truly free operating system: GPL code fully removed from the base system
```

- 1961: The time-sharing operating system

In the early 1960s, the time-sharing operating system was born. In November 1961, Fernando Corbató of MIT first demonstrated the Compatible Time-Sharing System (CTSS) on an IBM 709, one of the earliest time-sharing systems. Around the same time, the Atlas supervisor was implemented on the Atlas computer designed by the University of Manchester; that system went into operation on December 7, 1962, and was the first practical use of virtual memory—although the concept of virtual memory had first been proposed by the German physicist Fritz-Rudolf Güntsch in his doctoral thesis in 1957 (see: Denning P J. Virtual Memory[J]. ACM Computing Surveys, 1970, 2(3): 153-189). In that era, a time-sharing system meant two people sharing the same computer, usually with an hourly schedule arranged to plan the time of use.

- 1964: MULTICS (**Multiplexed** Information and Computing Service)

The initial planning and development of Multics began in 1964 in Cambridge, Massachusetts. Initially, Multics was a project led by MIT (the MAC project led by Fernando Corbató); in August 1964, General Electric signed on as the hardware supplier; in November of the same year, Bell Laboratories joined, forming a three-party collaboration. Multics was developed on the General Electric 645 computer, designed specifically for operating systems; the GE 645 prototype was delivered to MIT in January 1967, and Multics first booted on that hardware in December of the same year.

- 1969: UNIX (the UNIX operating system)

Before Bell Laboratories withdrew from the Multics project, Dennis Ritchie and Ken Thompson had already recognized Multics's potential. In 1969, Ken Thompson began developing a new program, Unics (Uniplexed Information and Computing Service), on an idle PDP-7 computer. Then, in early 1970, they submitted a purchase request under the pretext of developing text processing; with the support of research-department heads Lee McMahon and Doug McIlroy, they obtained funding, placed the order in May of the same year, received a PDP-11/20 computer at the end of the summer, and ported Unics to this more powerful machine.

- 1973: The UNIX code moves to the C language

Dennis Ritchie decided to develop a high-level language for UNIX whose statements could compile into a few machine instructions. This led him to develop the C programming language. In the summer of 1973, the fourth edition of Research Unix (Research Unix V4) rewrote the kernel in C (Thompson had attempted this in 1972 but gave up). This gave UNIX portability and thus rewrote the history of operating systems.

- 1974: The University of California, Berkeley, adopts UNIX

In 1974, Professor Bob Fabry of the University of California, Berkeley, obtained a UNIX source-code license from AT&T. Bob Fabry had seen UNIX Version 4 at the 1973 Association for Computing Machinery (ACM) Symposium on Operating Systems Principles and was interested in bringing it to Berkeley. In 1979, Bob Fabry founded the Computer Systems Research Group (CSRG) at Berkeley. In April 1980, after the US Defense Advanced Research Projects Agency (DARPA) signed a contract with Berkeley, the CSRG began systematic modification and improvement of AT&T Research Unix and called the modified version “BSD Unix” or “BSD.”

- March 9, 1978: 1BSD is released

The Berkeley Software Distribution created on the basis of UNIX (1BSD) was an add-on component to UNIX Version 6, not a standalone complete operating system. About 30 copies of this version were distributed.

- May 10, 1979: 2BSD is released (final version)

The second Berkeley Software Distribution (2BSD) was first released in 1978 and, after additions, fully released in May 1979. It involved software updates to 1BSD and two programs newly developed by Bill Joy that are still used on UNIX systems today: the vi text editor (a visual version of ex) and Csh. 2BSD was the last BSD version in which Bill Joy took part in PDP-11-related work; about 75 copies were distributed.

- April 1980: DARPA's sponsorship

In early 1980, DARPA (Defense Advanced Research Projects Agency) was looking for an operating system useful for military projects. Building on 3BSD's success, Bob Fabry submitted a proposal to DARPA in the autumn of 1979, suggesting that Berkeley develop an enhanced version of 3BSD for the DARPA community. In April 1980, DARPA signed an 18-month contract with Berkeley and began sponsoring the related work.

- August 1983: 4.2BSD is released

After Bill Joy left Berkeley and co-founded Sun Microsystems (1982), 4.2BSD was officially released in August 1983; it was the first version after Bill Joy's departure. In 1984, the cover of *Unix System Manager's Manual*, published by USENIX for 4.2BSD, first used the BSD mascot image drawn by John Lasseter, an image that later became BSD's most widely known symbol. More than 1,000 copies of this version were distributed, meaning that a great many computers were already using it.

- June 1988: 4.3BSD-Tahoe

As developers gradually retired the aging VAX platform, 4.3BSD-Tahoe released a version for the Power 6/32 platform (TAHOE). That platform was developed by Computer Consoles Incorporated under the code name Tahoe; although it was not commercially successful, it was the first port of BSD to a non-VAX architecture, separating machine-dependent code from machine-independent code and laying the foundation for the portability of later systems.

- 1991: Net/2, and 1992: 386BSD

Keith Bostic initiated a project to reimplement most standard UNIX software without using AT&T code. The result was Networking Release 2 (Net/2)—an operating system that was almost entirely freely distributable. On the basis of Net/2, BSD was ported in two versions for the Intel 80386 architecture: the free 386BSD, developed by William Jolitz and Lynne Jolitz, and the proprietary BSD/386 (later renamed BSD/OS), developed by Berkeley Software Design (BSDi). 386BSD itself was short-lived but became the code base for the NetBSD and FreeBSD projects launched soon afterward.

- 1992: The USL lawsuit

BSDi soon became embroiled in a legal dispute with AT&T's UNIX System Laboratories (USL) subsidiary, which at the time owned the System V copyright and the UNIX trademark. USL's lawsuit against BSDi was filed in 1992 and led to an injunction against distributing Net/2. The lawsuit was settled in January 1994. One of the settlement terms was that the University of California, Berkeley, acknowledged that three files in Net/2 were “encumbered code,” because those files were owned by Novell (which had earlier acquired those rights from AT&T) and had to be removed. In exchange, Novell “recognized” the code that would be declared unencumbered when 4.4BSD-Lite was released, and strongly recommended that all existing Net/2 users migrate to 4.4BSD-Lite. FreeBSD was among them, and the project was required to stop releasing products based on Net/2 by the end of July 1994. Under the agreement's terms, the project was allowed one final release before the deadline, FreeBSD 1.1.5.1. Of BSD's roughly 18,000 files, only three had to be removed, and another 70 files were modified to add USL's copyright notice. The settlement paved the way for the first FreeBSD RELEASE based on 4.4BSD-Lite.

- June 1993: The FreeBSD project is founded

The FreeBSD project originated in early 1993, partly from the idea of the last three coordinators of the unofficial 386BSD patchkit: Nate Williams, Rod Grimes, and Jordan Hubbard. Their initial goal was to produce an intermediate snapshot of 386BSD to solve some problems that the patchkit mechanism could not solve. The project's early working name was 386BSD 0.5 or 386BSD Interim, which reflected this fact. 386BSD was the operating system developed by Bill Jolitz. At the time, the system had been available for nearly a year but had been seriously neglected. As the patchkit grew increasingly bloated, they decided to help Bill out of his predicament by providing a 386BSD transitional project. However, without clearly offering an alternative, Bill Jolitz suddenly decided to withdraw from the 386BSD transitional project, and their plan was forced to stall. The three believed the project was worthwhile even without Bill's support, so they adopted the name “FreeBSD,” coined by David Greenman. To improve FreeBSD's distribution channels, Jordan Hubbard then contacted Walnut Creek CDROM. Walnut Creek CDROM not only supported distributing FreeBSD on CD but also provided a working machine and a high-speed Internet connection for the project. Without Walnut Creek CDROM's nearly unprecedented trust in this then completely unknown project, FreeBSD would very likely not have grown to today's scale so quickly. On June 19, 1993, the project was formally named “FreeBSD.” The first FreeBSD RELEASE (FreeBSD 1.0) was released in November 1993, based on the 4.3BSD Net/2 (Networking Release 2) tape and including many components provided by 386BSD and the Free Software Foundation.

- August 1994: FreeBSD Ports

FreeBSD's Ports and packages give users and administrators an easy way to install applications. Ports currently provides as many as 37,000 Ports. They first appeared in 1994, when Jordan Hubbard committed “port make macros” to FreeBSD's CVS repository in order to patch his package-installation suite's **Makefile**.

- November 22, 1994: IPFW

ipfirewall (IPFW) was introduced with FreeBSD 2.0-RELEASE; this firewall, which uses “first match” rules, has since become an important part of the system. ipfw also served as the built-in packet-filtering firewall in Mac OS X (versions 10.0 to 10.6); from Mac OS X 10.7 “Lion” onward, Apple replaced the default firewall with PF.

- May 1998: Soft Updates

In May 1998, FreeBSD adopted the Soft Updates dependency-tracking system. Soft Updates aims to maintain the integrity of file-system metadata by tracking and enforcing dependencies among metadata updates, preventing corruption caused by crashes or power loss.

- October 17, 1999: The first BSD conference

The first FreeBSD conference (FreeBSDCon'99) was held in Berkeley, California. More than 350 developers and users from around the world attended, marking an important milestone in FreeBSD's popularity and influence.

- March 14, 2000: FreeBSD Jail

FreeBSD Jail was introduced with FreeBSD 4.0, released in early 2000. Jail is an operating-system-level virtualization mechanism that allows administrators to divide a FreeBSD system into multiple independent subsystems, isolated from one another.

- March 28, 2000: The FreeBSD Foundation is founded

The FreeBSD Foundation is a US-based nonprofit organization registered as a 501(c)(3) institution, dedicated to supporting the FreeBSD project, its development, and its community. Funding comes from donations by individuals and companies and is used to sponsor developers for specific activities, purchase hardware and network infrastructure, and provide travel grants for developer summits. The foundation was founded by Justin Gibbs and others on March 28, 2000.

- July 27, 2000: kqueue(2)

kqueue(2) is an innovative solution intended to replace select/poll, introduced on July 27, 2000 with FreeBSD 4.1-RELEASE. This scalable event-notification interface has similarities in goal and design approach to the epoll mechanism later introduced into the Linux kernel.

- September 2000: The first core-team election

Although a self-selected core team had existed before, the first core team formed through an election was in September 2000. A team of nine members was appointed at that time, and elections have been held every two years since.

- November 2001: EuroBSDCon

EuroBSDCon 2001 was held in Brighton, England, from November 9 to 11, 2001 (EuroBSDCon. Short History of EuroBSDCon[EB/OL]. [2026-04-18]. <https://2024.eurobsdcon.org/history.html>.). As the global community continued to grow, EuroBSDCon aimed to bring together users and developers working on the BSD operating-system family and related projects.

- January 12, 2004: 5.2-RELEASE

After version 5.1 experimentally supported the amd64 architecture, 5.2-RELEASE formally provided support for amd64. amd64 became the first 64-bit platform listed as a Tier 1 architecture.

- March 2004: The first AsiaBSDCon; May 2004: The first BSDCan

Following EuroBSDCon's success, the first AsiaBSDCon was held from March 13 to 15, 2004, at Academia Sinica in Taiwan, followed by BSDCan from May 13 to 16 in Ottawa, Canada. As the FreeBSD community continued to grow, so did the global demand for BSD-themed conferences.

- November 6, 2004: 5.3-RELEASE ports PF

PF (Packet Filter), originally designed for OpenBSD, was ported to FreeBSD in March 2003 and integrated into the base system by Max Laier on February 26, 2004, shipping with 5.3-RELEASE.

- November 6, 2004: Libarchive

Libarchive was originally developed for FreeBSD 5.3 and shipped with that version. It is a library written in C that provides streaming access to a variety of archive formats.

- 2005: Google Summer of Code

The FreeBSD Foundation participated in the first year of Google Summer of Code. Google Summer of Code began in 2005 and gives new developers an opportunity to take part in open source programming projects. After the program ended, many of the students who participated became FreeBSD contributors.

- August 2005: The first executive director

Deb Goodkin joined the foundation in August 2005 as its first employee and later served as executive director. She had previously worked for more than 20 years in marketing, sales, and development in the data-storage-device field.

- November 1, 2005: The new FreeBSD logo

The project held a logo design contest, and the logo designed by Anton K. Gural won (it is still in use).

- 2005: jemalloc

Jason Evans began conceiving jemalloc in early 2004; it was integrated into FreeBSD's libc in September 2005 and became the default memory allocator with FreeBSD 7.0-RELEASE (February 27, 2008), replacing the previous phkmalloc. The tool improved FreeBSD's scalability and fragmentation behavior.

- February 2008: ZFS

ZFS was developed by Sun Microsystems starting in 2001 as a system integrating a file system and a logical volume manager. The system has good scalability and provides strong data-integrity protection and efficient data compression. The OpenSolaris version of ZFS was imported into the FreeBSD source tree by Pawel Jakub Dawidek on April 6, 2007, and first entered the FreeBSD system with FreeBSD 7.0-RELEASE, released on February 27, 2008.

- January 4, 2009: DTrace

Sun Microsystems developed DTrace, which can debug kernel and application problems in production systems in real time. Although the tool was originally developed for Solaris, it became a standard part of FreeBSD with FreeBSD 7.1-RELEASE (released January 4, 2009), and FreeBSD provides comprehensive support for DTrace.

- August 2010: Capsicum

Capsicum is a lightweight operating-system capability and sandbox framework that can sandbox applications, decompose large software architectures into isolated components, and limit the impact of software vulnerabilities. Capsicum was originally developed by the University of Cambridge; its first paper was presented at the USENIX Security symposium in August 2010, and it was subsequently released as an optional feature in FreeBSD 9.0 and later became a default feature in FreeBSD 10.0.

- 2012: CHERI

The CHERI (Capability Hardware Enhanced RISC Instructions) project grew out of DARPA's CRASH/CTSRD program, which began in September 2010 as a collaboration between the University of Cambridge and SRI International, with principal investigators including Robert N. M. Watson and others (the same researcher as Capsicum). In March 2012, CHERI's first paper, “CHERI: a research platform deconflating hardware virtualization and protection,” was presented at the RESoLVE'12 workshop in London. CHERI brings a hybrid capability model into the CPU-architecture field, enabling fine-grained isolation within a process's address space and supporting current software designs.

- July 2012: Ports begins migrating from CVS to Subversion, completed in February 2013

Ports entered a period of parallel CVS and SVN operation from July 2012; the project formally closed CVS access on February 28, 2013, completing the transition to Subversion.

- August 2012: Poudriere

Poudriere is a tool that tests Ports through Jail and builds FreeBSD images; it was developed by Baptiste Daroussin and first released in August 2012.

- November 2012: Clang/LLVM

The LLVM project is a set of modular, reusable compiler and toolchain technologies. The Clang project provides the C-language front-end infrastructure for the LLVM project. FreeBSD made Clang the default compiler for the i386 and amd64 architectures in November 2012, formally shipping it with FreeBSD 10.0-RELEASE.

- September–November 2012: Hackers intrude into the FreeBSD cluster (possibly from September 19; discovered November 11)

The FreeBSD project cluster detected a hacker intrusion; the attack was carried out by stealing a developer's SSH key and affected the third-party package-build system, not the base-system source code. The project spent months auditing and restoring.

- September 17, 2013: The OpenZFS project starts

The OpenZFS project grew out of OpenSolaris. On September 17, 2013, the ZFS open-source project announced that OpenZFS would become the community-led successor to ZFS and created a formal community to sustain development and support. At this time, however, FreeBSD still used the original OpenSolaris ZFS.

- January 20, 2014: pkg becomes the default package manager

pkg first appeared in 9.1-RELEASE. In 10.0-RELEASE, pkg became the default package manager, replacing `pkg_*` and a series of related commands.

- January–February 2014: The first issue of the FreeBSD Journal

As the voice of the FreeBSD community and an important way to learn about FreeBSD's latest releases and new developments, the first issue of the FreeBSD Journal was the January/February 2014 issue, focusing on FreeBSD 10. It was initially distributed by paid subscription; only in January 2019 did the FreeBSD Journal become a free publication, after which it was also posted on the foundation's website (in both HTML and PDF).

- June 19, 2017: A new “FreeBSD Day”

International FreeBSD Day is an annual celebration praising FreeBSD's pioneering and continuing impact on technology and commemorating the values it carries. On June 15, 2017, the registrar of National Day Calendar announced that June 19 would be National FreeBSD Day each year.

- 2018: The Chinese FreeBSD Community (CFC) is founded

Several Chinese-language communities existed in the 2000s but gradually declined. Some core members of those early communities, though still active in the FreeBSD project, no longer focused on Chinese-community affairs and turned instead to their personal careers and families. The Chinese FreeBSD Community (CFC) grew out of the FreeBSD forum on Baidu Tieba (a Chinese online forum platform).

- April 6, 2021: Migration from Subversion to Git

FreeBSD's migration from Subversion to Git began at the DevSummit in May 2019, when a Git working group was formed. The src repository migrated in December 2020, and Ports completed its migration on April 6, 2021.

- April 13, 2021: Switching from OpenSolaris ZFS to OpenZFS

In 13.0-RELEASE, FreeBSD switched its ZFS implementation from the illumos-based code base to the unified OpenZFS 2.0 code base, enabling FreeBSD to obtain upstream ZFS improvements more quickly. The migration plan was first proposed in 2018.

- August 2024: Germany's Sovereign Tech Fund sponsors FreeBSD's infrastructure modernization

The project's main goals are to improve security tools for the base system, Ports, and packages, update the project's infrastructure to speed development and strengthen build security, and lower the barrier for new developers. The project began in August 2024 and was completed in December 2025.

- November–December 2024: The Laptop and Desktop Working Group (LDWG) is formed

The Laptop and Desktop Working Group (LDWG), as its name suggests, works through a series of feature improvements and additions to make FreeBSD “work out of the box” on personal devices. The work is planned to last one to two years.

- 2024–2025: The Alpha-Omega audit

The Alpha-Omega project successively audited FreeBSD's bhyve hypervisor and Capsicum sandbox framework to improve the FreeBSD project's security.

- December 2, 2025: PkgBase is introduced

After ten years of refinement, FreeBSD finally added the PkgBase installation method in 15.0-RELEASE, managing the base system through packages. This approach originated in the TrueOS project.

- July 14, 2026: A truly free operating system: GPL code fully removed from the base system

With the commit at <https://github.com/freebsd/freebsd-src/commit/134a4c78d070f8c4ea43a060a7ae28d22ac39558>, GPL code in the FreeBSD base system has been completely removed. FreeBSD is now a truly free operating system! This process began with the release of GPLv3 (a strong copyleft license) in 2007, when GCC also moved to that license. Since then, the FreeBSD project has embarked on a journey of nearly 20 years. This also marks the integration, modernization, and permissive licensing of the FreeBSD toolchain.

> **Tip**
>
> This is only a base-system change and does not affect the user-software Ports; users can still install any software freely.

## References

- OpenZFS. OpenZFS[EB/OL]. [2026-06-07]. <https://en.wikipedia.org/wiki/OpenZFS>.
- FreeBSD Foundation. Infrastructure Modernization[EB/OL]. (2025-12-19)[2026-06-07]. <https://freebsdfoundation.org/blog/infrastructure-modernization-commissioned-by-the-sovereign-tech-agency/>.
- FreeBSD Foundation. Contributing to FreeBSD Ports with Git[EB/OL]. [2026-06-07]. <https://freebsdfoundation.org/wp-content/uploads/2022/03/mingrone.pdf>.
- Watson R N M, et al. CHERI: A Research Platform Deconflating Hardware Virtualization and Protection[C]//RESoLVE'12 Workshop, London, UK, 2012-03.
- Gunkies. Power 6/32[EB/OL]. [2026-06-07]. <https://gunkies.org/wiki/Tahoe>.
- Laier M. Packet Filter (pf) An Extended Introduction[EB/OL]. (2004-10-21)[2026-06-07]. <https://people.freebsd.org/~mlaier/sucon.pdf>. The PF porting report.
- Evans J. A Scalable Concurrent malloc(3) Implementation for FreeBSD[C]//BSDCan, 2006. The implementation of the new memory allocator.
- Dawidek P J. Porting the Solaris ZFS file system to the FreeBSD operating system[C]//AsiaBSDCon, 2007. The ZFS porting report.
- National Day Calendar. NEW DAY PROCLAMATION | NATIONAL FREEBSD DAY - June 19[EB/OL]. (2017-06-15)[2026-06-07]. <https://www.nationaldaycalendar.com/proclamations/new-day-proclamation-national-freebsd-day-june-19>. National Day Calendar.
- FreeBSD Project. FreeBSD.org intrusion announced November 17th 2012[EB/OL]. (2012-11-17)[2026-06-06]. <https://www.freebsd.org/news/2012-compromise/>. The FreeBSD 2012 intrusion incident.
- FreshPorts. ports-mgmt/poudriere-devel[EB/OL]. [2026-06-06]. <https://www.freshports.org/ports-mgmt/poudriere-devel/>. The Port **poudriere** was added on 2012-08-16.
- FreeBSD Foundation. Development Project Update: Toolchain Modernization[EB/OL]. (202007)[2026-06-06]. <https://freebsdfoundation.org/wp-content/uploads/2020/07/Development-Project-Update-Toolchain-Modernization.pdf>.
- Ritchie D M. The Evolution of the Unix Time-sharing System[EB/OL]. (1984)[2026-06-07]. <https://www.read.seas.harvard.edu/~kohler/class/aosref/ritchie84evolution.pdf>. Records “In early 1970 we proposed acquisition of a PDP-11.”
- Multicians. GE-635s at Project MAC and BTL[EB/OL]. [2026-06-07]. <https://dps8m.gitlab.io/w3/multicians.org/ge635.html>.
- FreeBSD Foundation. Timeline[EB/OL]. [2026-03-25]. <https://freebsdfoundation.org/freebsd/timeline/>. A timeline of FreeBSD's development history.
- McKusick M K, Neville-Neil G V, Watson R N M. The Design and Implementation of the FreeBSD Operating System[M]. Chen Xiangqun, Guo Lifeng, Ye Shunping, trans. 2nd ed. Beijing: China Machine Press, 2021: VI. Records that “in 1995 the OpenBSD group split from the NetBSD group.”
- FreeBSD Foundation. Staff[EB/OL]. [2026-04-16]. <https://freebsdfoundation.org/about-us/our-team/>. Records that Deb Goodkin joined the foundation in August 2005 as its first employee.
- SeaGL. 25+ Years of FreeBSD and Why You Should Get Involved![EB/OL]. (2019-11-15)[2026-04-16]. <https://osem.seagl.org/conferences/seagl2019/program/proposals/611>. Records Deb Goodkin “joining as the first employee back in August 2005.”
- FreeBSD Wiki. Jails[EB/OL]. [2026-04-16]. <https://wiki.freebsd.org/Jails>. Records “Jails were introduced by Poul-Henning Kamp in March 2000 with FreeBSD 4.0-RELEASE.”
- Watson R N M, et al. CHERI: A Hybrid Capability-System Architecture for Scalable Software Compartmentalization[C]//ISCA. 2015. The original CHERI paper, describing the design and implementation of the hardware capability-architecture extension.
- ACM. Fernando J (“Corby”) Corbato[EB/OL]. [2026-04-17]. <https://amturing.acm.org/award_winners/corbato_1009471.cfm>. Records that CTSS was first demonstrated on an IBM 709 in November 1961.
- Tom Van Vleck. The Multicians web site[EB/OL]. (2026-04-08)[2026-04-17]. <https://multicians.org/history.html>. Records the history of the Multics project, including that General Electric signed the contract in August 1964 and Bell Laboratories joined in November 1964.
- FreeBSD Project. Core Bylaws[EB/OL]. [2026-04-17]. <https://www.freebsd.org/internal/bylaws/>. Records that the first core-team election was held in September 2000.
- FreeBSD Foundation. Resolutions Document[EB/OL]. [2026-04-17]. <https://freebsdfoundation.org/wp-content/uploads/2015/12/ResolutionsDocument-1.pdf>. Records that the FreeBSD Foundation's founding documents were signed on March 28, 2000.
- FreeBSD Project. FreeBSD News Flash October 1999[EB/OL]. [2026-04-17]. <https://ftpmirror.your.org/pub/FreeBSD-CVS/www/data/news/1999/index.html>. Records that FreeBSDCon'99 had more than 350 attendees.
- USENIX. Announcing the USENIX AsiaBSDCon and Request for Papers[EB/OL]. (2003-10)[2026-04-17]. <https://web.archive.org/web/20041217153402/https://www.bsdnewsletter.com/2003/10/News107.html>. Records that the first AsiaBSDCon was held from March 13 to 15, 2004, at Academia Sinica in Taiwan.
- IEEE Computer Society. Linus Torvalds[EB/OL]. [2026-04-17]. <https://www.computer.org/profiles/linus-torvalds/>. Records that Linus Torvalds enrolled at the University of Helsinki in 1988 and later obtained a master's degree in computer science.
- Evans J. A Scalable Concurrent malloc(3) Implementation for FreeBSD[C]//BSDCan, 2006. Records the design and implementation of jemalloc, integrated into FreeBSD libc in 2005.
- Evans J. jemalloc Background[EB/OL]. [2026-04-17]. <https://github.com/jemalloc/jemalloc/wiki/Background>. Records that jemalloc was first conceived in early 2004 and integrated into FreeBSD in September 2005.
- OpenZFS. History[EB/OL]. [2026-04-17]. <https://www.openzfs.org/wiki/History>. Records that ZFS development began in 2001 and was released with FreeBSD 7.0 in 2008.
- FreeBSD Project. FreeBSD 7.0-RELEASE Announcement[EB/OL]. (2008-02-27)[2026-04-17]. <https://www.freebsd.org/releases/7.0R/announce/>. FreeBSD 7.0-RELEASE was released on February 27, 2008.
- FreeBSD Project. FreeBSD 7.1-RELEASE Announcement[EB/OL]. (2009-01-04)[2026-04-17]. <https://www.freebsd.org/releases/7.1R/announce/>. FreeBSD 7.1-RELEASE was released on January 4, 2009; DTrace was introduced with this version.
- Watson R N M, Neumann P G, Woodruff J, et al. CHERI: A Research Platform Deconflating Hardware Virtualization and Protection[C]//RESoLVE'12 Workshop, London, UK, 2012-03. The first CHERI paper.
- SRI International. CTSRD Final Technical Report[EB/OL]. [2026-04-17]. <https://web.archive.org/web/20251122133531/https://www.csl.sri.com/~neumann/20191213-ctsrd-ftr-final.pdf>. Records that the CTSRD/CHERI project began on September 24, 2010.
- MCKUSICK M K. Twenty Years of Berkeley Unix: From AT&T-Owned to Freely Redistributable[M]//SALUS P H, ed. Open Sources: Voices from the Open Source Revolution. Sebastopol: O'Reilly, 1999. Records that the DARPA contract began in April 1980 and lasted 18 months.
- FreeBSD Core Team. Change to FreeBSD release scheduling and support period[EB/OL]. (2024-07-10)[2026-04-18]. <https://lists.freebsd.org/archives/freebsd-announce/2024-July/000143.html>. From FreeBSD 15 onward, the stable-branch support period is shortened from 5 years to 4 years.
- USL v. BSDi Settlement Agreement[EB/OL]. (1994-02-04)[2026-04-17]. <https://web.archive.org/web/20240613194116/https://www.bell-labs.com/usr/dmr/www/bsdi/USLsettlement.pdf>. Records that AT&T code remained in Net/2 and was only fully removed from 4.4BSD-Lite after the settlement.
- FreeBSD Foundation. Navigating FreeBSD's New Quarterly and Biennial Release Schedule[EB/OL]. (2024-07-16)[2026-04-17]. <https://freebsdfoundation.org/blog/navigating-freebsds-new-quarterly-and-biennial-release-schedule/>. Records that from 15.x onward the maintenance period is shortened from 5 years to 4 years, with a major version every two years.
- FreeBSD Project. FreeBSD 5.2-RELEASE Announcement[EB/OL]. (2004-01-12)[2026-04-17]. <https://www.freebsd.org/releases/5.2R/announce/>. FreeBSD 5.2-RELEASE was released on January 12, 2004; amd64 became a Tier 1 architecture.
- FreeBSD Project. FreeBSD 5.3-RELEASE Announcement[EB/OL]. (2004-11-06)[2026-04-17]. <https://www.freebsd.org/releases/5.3R/announce/>. FreeBSD 5.3-RELEASE was released on November 6, 2004; both PF and Libarchive shipped with this version.
- Libarchive Project. LibarchiveUsers[EB/OL]. [2026-04-17]. <https://github.com/libarchive/libarchive/wiki/LibarchiveUsers>. Records “libarchive was originally developed for FreeBSD; it was first released with FreeBSD 5.3 in November 2004.”
- Max Laier. Packet Filter (pf) An Extended Introduction[EB/OL]. (2004-10-21)[2026-04-17]. <https://web.archive.org/web/20250503030531/https://people.freebsd.org/~mlaier/sucon.pdf>. A talk by the PF porter Max Laier; PF was ported to FreeBSD in March 2003 and integrated into the FreeBSD base system on February 26, 2004.
- FreeBSD Foundation. Development Project Update: Toolchain Modernization[EB/OL]. (2020-03-19)[2026-07-15]. <https://freebsdfoundation.org/blog/project-update-toolchain-modernization/>. Records some of the history of de-GPL-ifying the FreeBSD toolchain.
- FreeBSD Project. GPLinBase[EB/OL]. [2026-07-15]. <https://wiki.freebsd.org/GPLinBase>. Some of the history of removing GPL from the FreeBSD base system.

## Exercises

1. Run FreeBSD 1.0 in QEMU, record the notable differences from contemporary FreeBSD during boot, and analyze the evolution of system design reflected in those differences.
