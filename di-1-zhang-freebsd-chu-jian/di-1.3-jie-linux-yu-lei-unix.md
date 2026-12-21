# 1.3 Linux and UNIX-like Systems

This section begins from the definition in the official Linux kernel documentation and explains the technical architecture and licensing system of Linux as a UNIX clone operating system, and the legal and functional basis for its “UNIX-like” attribute. MINIX and Linux are independently implemented, UNIX-compatible or UNIX-similar systems, not UNIX derivatives derived from UNIX source code.

## What Is Linux?

Linux is a widely used open source operating system in today's world. “Linux” means different things in different contexts: in the narrow sense it refers to the Linux kernel; in the broad sense it usually refers to the complete operating system, that is, GNU/Linux. The Linux kernel documentation answers the question as follows:

> What is Linux?
>
> Linux is a clone of the operating system Unix, written from scratch by Linus Torvalds with assistance from a loosely-knit team of hackers across the Net. It aims towards POSIX and Single UNIX Specification compliance.
>
> It has all the features you would expect in a modern fully-fledged Unix, including true multitasking, virtual memory, shared libraries, demand loading, shared copy-on-write executables, proper memory management, and multistack networking including IPv4 and IPv6.
>
> It is distributed under the GNU General Public License v2 - see the accompanying COPYING file for more details.
>
> See Linux Kernel Organization. What is Linux?[EB/OL]. [2026-04-04]. <https://www.kernel.org/doc/html/latest/admin-guide/README.html>.

The following diagram shows the layered structure of the Linux system more clearly:

![The narrow and broad sense of Linux](../.gitbook/assets/mermaid-gnulinux.png)

The **core system-tools layer** contains components such as the GNU base tools (for example bash, gcc, and glibc), the package manager, and the init system. The **GNU base tools** are command-line tools and system libraries developed by the GNU project, which provide the operating system's basic functions.

Linux development was inspired by Minix, a microkernel operating system designed specifically for teaching, created in the context of UNIX's restricted copyright. Linus Torvalds was 21 years old, studying in the Department of Computer Science at the University of Helsinki in Finland. In the Finnish university system at the time, students usually proceeded directly to a master's degree after enrollment, and the bachelor's degree was only an intermediate degree rather than an independent stage of enrollment, so the academic schedule was relatively flexible; in 1991 Torvalds was still in the early stages of his studies.

The success of GNU and Linux would be impossible without the community discussion sparked by Minix. In 1992, Andrew Stuart “Andy” Tanenbaum (author of Minix) engaged Linus in a heated debate over kernel architecture, arguing that Linux's monolithic design was already obsolete; Linus admitted that the microkernel was theoretically superior but defended the monolithic design on practical grounds. Linux adopted a monolithic architecture from the start, and this debate did not change that choice, but it made the pros and cons of monolithic versus microkernel design a classic topic in operating-system research. Around the same time, Linus's original license forbade any charged distribution (including the cost of media); at the community's request, and to become compatible with GNU copyleft, Linus changed the license to GPL in Linux 0.12 and absorbed GNU components, gradually perfecting the Linux ecosystem.

Linus Torvalds's master's thesis was [*Linux: A Portable Operating System*](https://www.cs.helsinki.fi/u/kutvonen/index_files/linus.pdf) (Linux: A Portable Operating System); in 1997 (age 27) he received a master of science degree. Because the University of Helsinki then imposed no maximum period of study, he was able to keep his student status for a long time. According to the university's official website, course results are valid for ten years, but a course expiring does not affect the right to continue studying at the university. The official website states: “An expiring course does not affect the right to continue studying at the university.” (Note: the Finnish *Universities Act* specifies the target and maximum times for completing degrees, effective from August 1, 2005.)

> We discussed the hardware-portability problems exposed when porting the Linux operating system to a variety of CPU and bus architectures. We also discussed software-interface portability, particularly binary compatibility with other operating systems that could share the same hardware platform. The paper describes the approach Linux takes and gives a more detailed introduction to several of the architectures.
>
> Translation of the Chinese abstract.

> **Tip**
>
> A microkernel based on Minix runs the Intel Management Engine on almost every Intel processor. From ME 11 (introduced with the Skylake processors), the Intel Management Engine is based on the Intel Quark x86 microcontroller and runs the MINIX 3 operating system.
>
> ~~Perhaps a microkernel based on Minix is the most widely deployed operating-system kernel in the world.~~

The UNIX standard SUS includes the POSIX standard; the former is a superset of the latter. The base volume of the Single UNIX Specification is a superset of the existing POSIX.1 and POSIX.2 specifications. Linux implements the POSIX standard but has not obtained POSIX certification: IEEE, The Open Group.

### References

- Yang Tianping, Jin Ruyi. An Essay on the Bologna Process[J]. Journal of East China Normal University (Educational Sciences), 2009, 27(01): 9-22. DOI: 10.16382/j.cnki.1000-5560.2009.01.007. On the development of the Finnish academic schedule.
- Finland. Universities Act (No. 558/2009, amendments up to No. 644/2016 included) [Z]. 2009-07-24.
- The Open Group. The Base Specifications Issue 6, Preface[EB/OL]. [2026-04-23]. <https://pubs.opengroup.org/onlinepubs/009604299/frontmatter/preface.html>. States that “These were selected since they were a superset of the existing POSIX.1 and POSIX.2 specifications and had some organizational aspects that would benefit the audience for the new revision.”
- Portnoy E, Eckersley P. Intel's Management Engine is a security hazard[EB/OL]. (2017-05-08)[2026-04-23]. <https://www.eff.org/deeplinks/2017/05/intels-management-engine-security-hazard-and-users-need-way-disable-it>.
- HandWiki. Intel Management Engine[EB/OL]. [2026-04-23]. <https://handwiki.org/wiki/Intel_Management_Engine>.
- jmcph4. Intel Management Engine[EB/OL]. [2026-04-23]. <https://jmcph4.dev/wiki/ime.html>.
- University of Helsinki. Expiry of Studies[EB/OL]. (2026-02-16)[2026-04-04]. <https://studies.helsinki.fi/instructions/article/expiry-studies>. The University of Helsinki's official website.
- POSIX Certification Policy[EB/OL]. (2012-12-05)[2026-04-04]. <http://get.posixcertified.ieee.org/docs/POSIX_Certification_Policy_v1.1.pdf>.
- Torvalds L. Linux: a Portable Operating System[D/OL]. Helsinki: University of Helsinki, 1997 [2026-04-04]. <https://www.cs.helsinki.fi/u/kutvonen/index_files/linus.pdf>. Linus's thesis.

## The Narrow Sense of Linux: The Operating-System Kernel

Linux means different things in different contexts. In the narrow sense, Linux refers to the Linux kernel. The [Linux kernel](https://www.kernel.org/) project began in 1991.

## The Broad Sense of Linux: The GNU/Linux Operating System

In the broad sense, Linux usually refers to the complete operating system. GNU/Linux = Linux kernel + GNU and other software + package manager.

**[Chimera Linux](https://chimera-linux.org/) is the exception.**

The full name of Linux is GNU/Linux.

As can be seen from GNU being a recursive acronym (GNU's Not Unix, meaning “GNU is not UNIX”), Linux has no direct source relationship with UNIX.

Specifically:

- A GNU/Linux distribution = Ubuntu, RHEL, Deepin, openSUSE……
  - Ubuntu = Linux kernel + apt/dpkg + GNOME (the default desktop environment)
  - openSUSE = Linux kernel + libzypp/rpm (the package-manager backend, which supports the RPM format) + KDE (one of the default desktop environments)

> **Discussion Questions**
>
> 1. If you remove the file system, the Linux kernel, the shell, systemd (init), the desktop environment, the package manager, and all third-party software, what remains of a Linux distribution?
> 2. After removing all of the above components and reassembling them, if the system is still called a “distribution,” what essential differences does it have compared with a traditional Linux distribution?
> 3. In that case, can the system still be considered the original distribution? Explain your reasoning.
> 4. If it cannot be considered the original distribution, after removing which class of key components does it lose the attribute of “distribution”?
> 5. If it can still be considered the original distribution, which parts can be said to be truly inherited from the original distribution, and on what basis?

> **Tip**
>
> If in doubt, it is recommended to install [Gentoo](https://www.gentoo.org/downloads/) (stage3) or [Slackware](https://www.slackware.com/) yourself; if doubts remain, try [Gentoo (stage1)](https://wiki.gentoo.org/wiki/Stage_file) or [LFS](https://www.linuxfromscratch.org/lfs/) yourself.
>
> The above operations are complex and require some experience and basic knowledge. ~~Trapped in a circle of preconceptions once again.~~

## Linus and the Linux Foundation

The ownership of the “Linux” trademark belongs to Linus Torvalds himself, the creator of Linux, but it is managed on his behalf by the Linux Foundation. The Linux Foundation is a nonprofit organization (a **501(c)(6)**) in San Francisco, United States, organized in a way similar to an industry alliance or chamber of commerce in China.

The Linux Foundation's official website is <https://www.linuxfoundation.org>.

501(c)(6) refers to section 501(c)(6) of the US *Internal Revenue Code* (IRC); the table below compares it with section 501(c)(3):

| Dimension | IRC §501(c)(3) | IRC §501(c)(6) |
| --------- | -------------- | -------------- |
| Legal basis | *Internal Revenue Code* §501(c)(3) of the United States | *Internal Revenue Code* §501(c)(6) of the United States |
| Statutory organization type | Corporation, trust, foundation, fund, etc. | Business league, chamber of commerce, real-estate board, board of trade, professional sports league |
| Statutory purpose | Must be used “exclusively” for religious, charitable, scientific, testing for public safety, literary, or educational purposes; or to foster amateur sports; or to prevent cruelty to children or animals | Must not be organized for profit; used to promote the common business interests of one or more industries and to improve business conditions |
| Purpose standard | Although it says “exclusively,” judicial interpretation applies the “primary purpose test,” and a non-charitable purpose may not exist in a “substantial” way | “Primarily used to promote the common business interests of an industry”; industry self-interest is itself part of a lawful purpose |
| Limits on distributing profits | Strictly prohibits any net earnings from being distributed to private shareholders or individuals (an absolute prohibition on private inurement) | Also prohibits net earnings from being distributed to private individuals (but members sharing in industry gains is a permitted structure) |
| Private-benefit rules | Strict private benefit doctrine; only incidental private benefit is permitted | Members may obtain common industry benefits (mutual benefit is itself the purpose of the institution) |
| Lobbying limits | Only non-substantial lobbying is permitted; the §501(h) expenditure-based limit may be selected; exceeding it may lead to loss of tax exemption | Lobbying is permitted, but the portion of dues used for lobbying is not deductible before tax (§162(e)) |
| Political activity | Absolutely prohibited from participating in or intervening in any political election (the Johnson Amendment) | Permits industry-related political lobbying and advocacy, but must comply with tax-disclosure and cost-apportionment rules |
| Tax treatment of donations | Qualifying donations are deductible (the §170 charitable deduction) | Not a charitable donation; usually deducted as a business expense (§162), but the lobbying portion is not deductible |
| UBIT (tax on unrelated business income) | Applies (§511) | Applies (§511) |
| Consequences of disqualification | Loss of tax-exempt status plus possible retroactive taxation | Loss of tax-exempt status plus conversion to the general corporate tax regime |
| Legal nature | A public-benefit entity | A mutual-benefit association |
| Institutional function | The state subsidizes the provision of public services (education, charity, religion, etc.) through the tax system | Provides an industry coordination platform, lowers transaction costs, and centralizes lobbying and policy expression |

## The Concept of a UNIX-like System

Apart from systems that have obtained formal UNIX certification, many operating systems adopt a UNIX-like design philosophy.

UNIX-like means UNIX-like: an operating system that basically conforms to the UNIX standards, or that basically complies with the POSIX specifications but has not obtained the corresponding certification or trademark use, provided that there is no code-genealogy relationship with UNIX.

The term describes systems that are highly similar to UNIX in design philosophy and technical implementation but lack formal certification.

Among today's mainstream operating systems, many that follow the POSIX specifications or adopt a UNIX-like design philosophy can be called UNIX-like, and typical examples include the various Linux distributions.

> **Note**
>
> BSD is the Berkeley branch of UNIX (a system directly derived from UNIX), not UNIX-like; Linux is the typical UNIX-like system. So using the word “like” to describe the BSD lineage is also a form of obscuring and cultural appropriation.

## Exercises

1. Configure a cross-compilation toolchain in a modern FreeBSD environment, build and run 4.4BSD-Lite2 in QEMU, and record the toolchain-compatibility problems encountered during cross-compilation.
2. Consult the official documents of the SUS and POSIX standards, and list their similarities and differences from the three dimensions of system-call interfaces, C standard library functions, and compiler conventions.
3. Sort out the differences between OpenRC and FreeBSD's native rc.d framework in the mechanism for resolving service dependencies.
