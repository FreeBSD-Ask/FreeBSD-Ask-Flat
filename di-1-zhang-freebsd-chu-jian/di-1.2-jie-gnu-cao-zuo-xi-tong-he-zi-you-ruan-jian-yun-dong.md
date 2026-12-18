# 1.2 The GNU Operating System and the Free Software Movement

In 1983, Richard Stallman launched the GNU project, aiming to create a completely free, UNIX-compatible operating system.

## The Origins of the GNU Operating System and the Free Software Movement

The central position of the GNU General Public License (GPL) in the free software ecosystem can be seen from the Linux kernel documentation. According to the relevant Linux Kernel Documentation:

> Code is contributed to the Linux kernel under a number of licenses, but all code must be compatible with version 2 of the GNU General Public License (GPLv2), which is the license covering the kernel distribution as a whole. In practice, that means that all code contributions are covered either by GPLv2 (with, optionally, language allowing distribution under later versions of the GPL) or the three-clause BSD license. Any contributions which are not covered by a compatible license will not be accepted into the kernel.

In its later development, UNIX gradually became closed. It began as an open research project (as required by US law at the time) and later became a commercial product. Ordinary users could not freely obtain or modify its source code, the license was expensive, and use was tightly restricted by commercial companies. Richard Matthew Stallman (Richard Matthew Stallman, RMS) wanted to create a free, UNIX-compatible operating system; this vision directly drove the rise of the free software movement.

- In 1983, Richard Matthew Stallman announced the initial announcement of the GNU project; GNU, a recursive acronym for “GNU's Not Unix,” is an operating system intended to replace UNIX completely.
- In 1984, Richard Matthew Stallman formally created the [GNU project](https://www.gnu.org/).
- In 1985, Richard Matthew Stallman wrote the GNU Manifesto; that same year he created the nonprofit organization (a **501(c)(3)**), the Free Software Foundation (FSF).
- In 1989, the Free Software Foundation released the GNU General Public License version 1.0 (GPLv1, version 1 of the GNU General Public License).
- In 1991, the Free Software Foundation released the GNU General Public License version 2.0 (GPLv2, version 2 of the GNU General Public License).
- In 2007, the Free Software Foundation released the GNU General Public License version 3.0 (GPLv3, version 3 of the GNU General Public License).

The key milestones in the GNU project and the GPL license can be summarized as follows:

```text
1983 │  The initial announcement of the GNU project is published
     │
1984 │  The GNU project is formally created
     │
1985 │  The GNU Manifesto is written; the Free Software Foundation (FSF) is founded
     │
1989 │  GPLv1 is released
     │
1991 │  GPLv2 is released
     │
2007 │  GPLv3 is released
```

In the early days of the GNU project, Richard Matthew Stallman wrote a great many useful programs for UNIX (the userland components); **within the GNU project, many commonly used BSD tools were reimplemented under the GPL license.** Yet GNU never produced a stable kernel. [**GNU Hurd**](https://hurd.gnu.org/), the GNU project's kernel, uses a microkernel architecture and its development began in 1990. Although the Debian GNU/Hurd porting team released **Debian GNU/Hurd 2025** on **August 10, 2025** (a snapshot of Debian sid taken when Debian 13 Trixie was released, with most source code the same as Trixie; this is the official Debian GNU/Hurd port release, but not an unofficial Debian distribution), its hardware support and software ecosystem remain immature. The birth of the Linux kernel broke this technical deadlock.

> **Discussion Questions**
>
>> The greatest historical influence of BSD lies precisely in how successful it was, to the point that a great many of its ideas became the “common sense” of the whole computing world; no one remembers the sources anymore, and everything is taken for granted—the achievement of GNU/Linux.
>>
>> For readers or anime viewers familiar with the works of Mizukami Hoshino, the three-day KANYA campus festival will not be unfamiliar. Only the name and the form survived; the real blood, sweat, and tears were concealed.
>>
>> How should we understand that “a tradition that achieves dominance usually also makes what it ‘transmits’ hard to approach, even covering it up. Many of the categories and concepts it passed down had originally been drawn from genuine, primary sources; tradition gives them an unquestioned character and blocks access to their origins. Tradition even makes us forget such origins.”

Linux is a combination of the Linux kernel and GNU software. It absorbed GNU ideas throughout its development and ultimately became the GNU/Linux operating system. Although GNU's contributions were enormous, its role is often underestimated. Part of the reason is that Linux kernel development was led by Linus Torvalds, who did not fully agree with the Free Software Foundation or with Stallman's ideas. There are also tensions between the Linux kernel project, the free software movement, and strict open-source thinking (for example, the Linux kernel contains binary firmware modules that do not meet the definitions of free software or strict open source; see **Linux-libre**). Moreover, the Linux kernel is licensed under GPLv2 rather than GPLv3, which GNU recommends.

Before Linux was born, the representative movement in the field of software freedom was the Free Software Movement (whose leading figure is Richard Matthew Stallman). The popularity of Linux gave rise to another idea, the Open Source Movement. Its leading figures include Eric S. Raymond, co-founder of the Open Source Initiative (OSI) and author of *The Art of UNIX Programming* and *The Cathedral and the Bazaar*, and Bruce Perens, another OSI co-founder and former leader of the Debian project. The open-source standards defined by the OSI derive from the Debian Free Software Guidelines (DFSG).

There are still differences of philosophy between the Free Software Movement and the Open Source Movement; this remains one of the central fault lines in software licensing.

### References

- Linux Kernel Documentation. 1. Introduction — The Linux Kernel documentation[EB/OL]. [2026-03-26]. <https://www.kernel.org/doc/html/latest/process/1.Intro.html>.
- Linux Kernel Documentation. Linux kernel licensing rules — The Linux Kernel documentation[EB/OL]. [2026-03-26]. <https://www.kernel.org/doc/html/latest/process/license-rules.html>.
- Stallman R. The GNU Manifesto[EB/OL]. [2026-03-26]. <https://www.gnu.org/gnu/manifesto.html>. The GNU Manifesto.
- Linux-libre Project. Linux-libre[EB/OL]. [2026-03-26]. <https://www.fsfla.org//wikiwiki/selibre/linux-libre/>. A variant of the Linux kernel maintained by the Free Software Foundation of Latin America (FSFLA) that removes all binary firmware.
- Heidegger M. Being and Time[M]. Chen Jiaying, Wang Qingjie, trans. Revised 2nd edition. Beijing: The Commercial Press, 2015: 28. ISBN: 978-7-100-11067-9.

## The Tension Between the Free Software Movement and the Open Source Movement

There are still differences of philosophy between the Free Software Movement and the Open Source Movement. In a private message, Richard Matthew Stallman emphasized that GNU and the free software movement do not emphasize “open source” (they even oppose using the term), but rather the freedom represented by “Free.” Some views equate “open source” with the OSI's definition, which is a one-sided position.

The following quotation is from a private message by Richard Matthew Stallman and does not involve private information.

> To every NSA and FBI agent reading my mail: consider whether defending the US Constitution against all enemies, foreign and domestic, would require you to follow Edward Snowden's example.
>
>> I am a little confused, though: does the GNU project require development to be open source? Because the GNU General Public License (GPL) mandates open source.
>
> The GNU project does not advocate “open source.” We never use the word, except to express our disagreement with it. We represent Free Software—free as in free speech. We work for users' freedom in computing.
>
> See: free-software-even-more-important[EB/OL]. [2026-03-26]. <https://gnu.org/philosophy/free-software-even-more-important.html>.
>
> The term “open source” was invented by people opposed to the free software movement, who disagreed with us. They wanted to talk about the same software while conceiving the idea of freedom.
>
> On the difference between free software and open source, see: open-source-misses-the-point[EB/OL]. [2026-03-26]. <https://gnu.org/philosophy/open-source-misses-the-point.html>.
>
> Also read Evgeny Morozov's article: <https://thebaffler.com/salvos/the-meme-hustler>, in which he discusses this as well.
>
> So please do not ask us about “open sourcing” something or “opening” something. We do not think that way. What you should really ask us is how we do things in the manner of free software.
>>
>> Since it belongs to the GNU project, does the GNU project also obligate others…
>
> I am not quite sure what you mean by “obligate”; there may be a misunderstanding. We usually tell people what we think is right and what is wrong, but we cannot command them to do anything.
>
> The only exception is when they use code licensed under the GPL. In that case, the GNU GPL itself is a legal constraint on how they may use that code. It requires that, when they redistribute the code, they respect other users' freedom.
>
> This is the meaning of copyleft.
>
> If you have more questions, write to <licensing@gnu.org>.

> **Tip**
>
> Unlike the copyleft mechanism of the GPL license, the FreeBSD project adopts the more permissive BSD license. The FreeBSD project's source code contains some software licensed under the GNU General Public License (GPL) and the GNU Lesser General Public License (LGPL); the copyleft clauses of these licenses impose stricter conditions on redistributing the source code. However, because GPL software can add complexity in commercial use, where reasonable and practicable the FreeBSD project prefers to accept contributions under the BSD license. This difference in licensing philosophy is a core distinction between FreeBSD and Linux in the governance of their software ecosystems.

### References

- Debian Project. Debian GNU/Hurd[EB/OL]. [2026-04-17]. <https://www.debian.org/ports/hurd/>. The official Debian GNU/Hurd page; Debian GNU/Hurd 2025 was released on August 10, 2025 (a snapshot of Debian sid taken when Trixie was released, with most source code the same as Trixie; this is the official Debian GNU/Hurd port release, but not an unofficial Debian distribution).
- GNU Project. What is the Hurd?[EB/OL]. [2026-04-17]. <https://www.gnu.org/software/hurd/hurd/what_is_the_gnu_hurd.html>. An introduction to the GNU Hurd project and its microkernel-architecture design philosophy.
- Open Source Initiative. The Open Source Definition[EB/OL]. (2024-02-16)[2026-03-26]. <https://opensource.org/osd>.

## Appendix: Common Misconceptions About Free Software and Open Source Software

The concepts of free software and open source software are often confused. This appendix begins with a word analysis of “profit” (yínglì) and “making a profit” (yínglì), then sorts out the four essential freedoms of free software and the ten criteria of OSI open-source licenses, distinguishes the relationship between free and open-source software, and clarifies the boundaries of non-open-source licenses such as CC-BY-NC/ND.

### Clarifying “Profit” and “Making a Profit”

The two words differ in both meaning and usage.

- “Making a profit” (yínglì, verb): to seek profit. Quoted from the Institute of Linguistics, Chinese Academy of Social Sciences, ed. *Modern Chinese Dictionary*[M]. 7th ed. Beijing: The Commercial Press, 2016: 1572. ISBN: 978-7-100-12450-8.
- “Profit” (yínglì, noun): the profit obtained after deducting costs, also written yínglì. Quoted from the Institute of Linguistics, Chinese Academy of Social Sciences, ed. *Modern Chinese Dictionary*[M]. 7th ed. Beijing: The Commercial Press, 2016: 1572. ISBN: 978-7-100-12450-8.

### The Definition of Free Software: Four Essential Freedoms

> A software is free software if it provides users with the following four essential freedoms:
>
> Freedom 0: Whatever the purpose, the user must be able to run the software freely, as the user wishes.
>
> Freedom 1: The user can freely study and modify the software to help the user's own computing. As a prerequisite, the user must be able to access the software's source code.
>
> Freedom 2: The user can freely redistribute copies of the software, so as to help others.
>
> Freedom 3: The user can freely redistribute modified copies of the software. In this way, the user can share improved software with the whole community, so that others benefit. As a prerequisite, the user must be able to access the software's source code.

In other words: “The user can freely run, copy, distribute, study, modify, and improve the software.”

Corollary 1: If a commercial user modifies (Freedom 1) and redistributes (Freedom 2) software in order to make a profit (Freedom 0), as long as the modified work remains open source (Freedom 3), the commercial user's conduct is entirely compliant. This shows that commercial users are fully entitled to use, modify, and distribute the software freely and to make a profit from it. No freedom constrains the act of **making a profit**. See [Free Software Can Be Commercial Software](https://www.gnu.org/philosophy/free-sw.zh-cn.html#four-freedoms).

### The Definition of an Open-Source License and the Definition of Open Source Software

The Open Source Initiative (OSI) aims to uphold the Open Source Definition (OSD) and prevent abuse of the principles of the open-source movement. Its definition of an open-source license is as follows—the distribution terms of open-source software must meet the following core standards:

| No. | Standard | Description |
| --- | -------- | ----------- |
| 1 | **Free redistribution** | The license must not restrict any party from selling or giving away the software, and must not require a royalty or other fee for such sales. |
| 2 | **Source code** | The program must include source code and must allow distribution in source code as well as compiled form. |
| 3 | **Derived works** | The license must allow modifications and derived works, and must allow them to be distributed under the same terms as the original software license. |
| 4 | **Integrity of the author's source code** | The license may restrict distribution of modified source code, but only if it allows distribution of “patch files” alongside the source code. |
| 5 | **No discrimination against persons or groups** | The license must not discriminate against any person or group. |
| 6 | **No discrimination against fields of endeavor** | The license must not restrict anyone from using the program in a particular field. |
| 7 | **Distribution of the license** | The rights attached to the program must apply to everyone to whom the program is redistributed. |
| 8 | **The license must not be specific to a product** | The rights attached to the program must not depend on whether the program is part of a particular software distribution. |
| 9 | **The license must not restrict other software** | The license must not impose restrictions on other software distributed together with the licensed software. |
| 10 | **The license must remain technology-neutral** | No provision of the license may be predicated on any single technology or interface style. |

Open-source licenses certified by the OSI against the Open Source Definition (OSD) have become the globally recognized standard for judging open software and have established authority through adoption by international organizations, industry, and government policy.

See the [OSI official list of licenses](https://opensource.org/licenses) for OSI-certified open-source licenses. In a strict sense, only the licenses in that list count as open-source licenses.

### Definitions of Various Kinds of Software

According to the Free Software Foundation. Classification of Free and Non-free Software[EB/OL]. (2025-12-28)[2026-03-26]. <https://www.gnu.org/philosophy/categories.zh-cn.html>. The definitions are:

- Free software: software that meets the four essential freedoms above is called free software. Corollary: commercial software can be free software; commercial does not mean non-free. See 1: Free Software Foundation. What Is Free Software?[EB/OL]. [2026-03-26]. <https://www.gnu.org/philosophy/free-sw.zh-cn.html>. See 2: Free Software Foundation. Words to Avoid (or Use with Care) Because They Are Loaded or Confusing[EB/OL]. [2026-03-26]. <https://www.gnu.org/philosophy/words-to-avoid.html>. The “Commercial” section.
- Open source software: software licensed under the open-source licenses above. All free software is open source software, but not all open source software is free software. The two differ in both definition and philosophy. Free software is a sufficient but not necessary condition for open source software.

![The inclusion relationship between free software and open source software](../.gitbook/assets/mermaid-freesoft.png)

- Proprietary / private software: in the true sense, “non-free software.” The GNU Manifesto's original goal was to eliminate such non-free software, and most commercial software falls into this category.
- Freeware: the criteria vary. All of the software categories above may be distributed for free, but “free” alone is not what determines their nature.
- Commercial software: software developed by enterprises as part of their business.

#### Corollaries

- Corollary 1: Commercial software can be open source software or free software. Conversely, open source software or free software can be commercial software.
- Corollary 2: Open source software or free software in the form of commercial software can make a profit (whether or not the project's authors take part in that commercial software), and doing so is compliant. A typical case is e-commerce merchants profiting from open-source licensed software. Such profit is ethical provided the license is respected. In reality, accusations against such merchants mostly stem from the public's lack of understanding of the open-source license they use.
- Corollary 3: Commercial software is not necessarily private or proprietary software. Conversely, private or proprietary software is not necessarily commercial software (for example, distributing a personal project as closed source to friends for noncommercial purposes).

### Free / Open Source Software and Gratis

On the basis of “Freedom 2: the user can freely redistribute copies of the software” and the terms of the relevant open-source licenses such as GPLv2/v3, those licenses do not restrict the making of profit by open-source software. Red Hat is a typical example.

Open source software / free software is not the same as gratis.

### Open Source Is Not the Same as Public Domain

Some people conflate open source with public domain, but the view that “open source means public domain” has a logical problem: if one does not hold copyright, one cannot require others to comply with an open-source license. Some people transfer their copyright to the Free Software Foundation, but in fact the copyright still exists.

In judicial practice, many open-source software project authors are still held legally accountable. If it were public domain, there would be no way to determine who is liable.

In copyright law in various countries, the full bundle of rights in copyright generally cannot be completely transferred; only some rights may be conveyed. Take the Copyright Law of the People's Republic of China as an example: the right of publication, the right of authorship, the right of revision, and the right to protect the integrity of the work cannot be conveyed.

In practice, authors are usually not restricted by the open-source license itself (unless they cite someone else's project); the license is meant to bind third parties.

### CC-BY-NC and CC-BY-ND Are Neither Free Nor Open Source

Licenses such as the Creative Commons Attribution-NonCommercial (CC-BY-NC) and the Creative Commons Attribution-NoDerivs (CC-BY-ND) are neither open-source licenses nor free-software licenses. Based on an analysis of the various licenses and commentary, the agreements above restrict commercial users' use and deprive commercial users of their “freedom”; these CC agreements also do not conform to the spirit of free software, and the lengthy attribution and notice requirements they impose raise the compliance cost of reusing a project.

### Being Able to Obtain Source Code Does Not Mean Open Source or Free

According to the Enterprise Source Licensing Program (ESLP) of Microsoft or the Microsoft Reference Source License (Ms-RSL), commercial users can obtain the corresponding source code once certain conditions are met.

Although the source code can be obtained, and in some cases modification is allowed (for example, the government edition of Windows 10 from China), such agreements are not open-source licenses. In essence, CC-BY-NC and CC-BY-ND have no fundamental difference from such licensing agreements.

### References

- Free Software Foundation. Classification of Free and Non-free Software[EB/OL]. [2026-03-26]. <https://www.gnu.org/philosophy/categories.zh-cn.html>.
- Open Source Initiative. Licenses - Open Source Initiative[EB/OL]. [2026-03-26]. <https://opensource.org/licenses>.
- Open Source Initiative. International Authority & Recognition - Open Source Initiative[EB/OL]. (2025-06-03)[2026-03-26]. <https://opensource.org/about/authority>.
- Debian Project. Debian Social Contract[EB/OL]. (2022-10-01)[2026-03-26]. <https://www.debian.org/social_contract#guidelines>. The DFSG.
- Free Software Foundation. What Is Free Software?[EB/OL]. [2026-03-26]. <https://www.gnu.org/philosophy/free-sw.zh-cn.html>. Quotes Free Software Foundation content to define the freedoms of free software.

## Exercises

1. Consult theoretical literature and analyze the technical, legal, and community relationships among Linux distributions (Debian, Ubuntu, Fedora, Arch Linux, etc.), the GNU project, and the GNU GPL license; draw a diagram of the interactions among the three.
2. Choose a Linux distribution and study its dependency relationship with the GNU project. Which key components of that distribution come from the GNU project? How do the kernel (the Linux kernel) and the GNU toolchain work together? Consult the relevant technical documentation and architecture materials, and write a technical analysis report.
3. Read the original text of the GNU GPLv2 license, summarize the core clauses of the copyleft mechanism, and compare them item by item with the redistribution restrictions of the BSD 2-Clause license.
