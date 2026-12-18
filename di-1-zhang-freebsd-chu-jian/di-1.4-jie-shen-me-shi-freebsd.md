# 1.4 What Is FreeBSD

> A group of PC hackers sat down to try to write a Unix system for the PC (the personal computer); the result was Linux.
>
> A group of Unix hackers sat down to try to port a Unix system to the PC (the personal computer); the result was BSD.
>
> — Anonymous

Here, a hacker refers to a person who is enthusiastic and skilled in computer programming and design, not to someone who attacks networks or steals data by exploiting security vulnerabilities.

## How to Pronounce FreeBSD

How to pronounce FreeBSD is a question of general interest to newcomers. The current community consensus and common pronunciation is /ˌfriːˌbiːɛsˈdiː/, that is, “Free (/friː/) + B (/biː/) + S (/ɛs/) + D (/diː/),” close to “Free / Bee / Ess / Dee.”

That is, read “Free” first, then spell out B, S, D letter by letter.

BSD or FreeBSD is usually not read as one continuous word. It is not read “baisi de” or “Freebaisi de.” ~~The Chinese name of the body that holds the FreeBSD Foundation's registered trademark in mainland China is the “Freebaisi de Foundation.”~~

## What Is FreeBSD?

FreeBSD is not Linux, nor a clone of UNIX. FreeBSD is free software; its source code is public and may be freely used, modified, and distributed.

![What is FreeBSD?](../.gitbook/assets/freebsd-not-linux.png)

The name FreeBSD consists of two parts, “Free” and “BSD.”

```text
How the name FreeBSD is formed

FreeBSD = Free + BSD
           │      │
           │      └── Berkeley Software Distribution
           │           (Berkeley Software Distribution)
           │           from the CSRG of the University of California, Berkeley
           │
           └── a double meaning:
                · Liberty — the BSD license, free use/modification/distribution
                · Gratis — obtainable without payment
```

BSD was first developed by the Computer Systems Research Group (CSRG) of the University of California, Berkeley, and that work was named `Berkeley Software Distribution` (Berkeley Software Distribution). Systems such as FreeBSD are continuations of the CSRG's work.

Free carries both meanings of liberty and gratis.

FreeBSD Day is June 19. On this day, the FreeBSD Foundation and the community celebrate FreeBSD's birthday.

## The Mascot

The mascot of FreeBSD, or of the BSD family in general, is the BSD Daemon (the daemon), named “beastie,” pronounced close to “BSD,” as shown below:

![beastie](../.gitbook/assets/beastie2.png)

This figure comes from the source file **share/examples/BSD_daemon/beastie.svg**.

Beastie wears a running shoe and holds a pitchfork, with a cheerful expression. Its trident symbolizes the forking of processes (`fork()`).

Daemon comes from the Greek “δαίμων” (daimon), originally meaning an entity that is neither good nor evil, between a god and a human.

> **Discussion Questions**
>
> One of the charges for which Socrates was accused was introducing the new god daimon:
>
>> ἔχει δέ πως ὧδε· Σωκράτη φησὶν ἀδικεῖν τούς τε νέους διαφθείροντα καὶ θεοὺς οὓς ἡ πόλις νομίζει οὐ νομίζοντα, ἕτερα δὲ **δαιμόνια καινά**.(Plato, Apology 24b–c). Here δαιμόνια is the neuter plural of the noun δαίμων. The indictment read roughly as follows: it claimed that Socrates was guilty of injustice—he corrupted the young and failed to acknowledge the gods the city acknowledged, while acknowledging new gods. (Apology)
>>
>> Similar ideas about fate can also be found in Chinese philosophy, for example Confucius's “the mandate of Heaven”: The Master said, “No one understands me!” Zigong said, “Why does no one understand you?” The Master said, “I do not blame Heaven, I do not blame others. I study the lowly and reach the sublime. It is Heaven that understands me!” (The Analects, Xianwen) The Master said, “Heaven has given me virtue; what can Huan Tui do to me?” (The Analects, Shu Er) Although Socrates's daimonion and Confucius's mandate of Heaven belong to different cultural traditions, both embody a thought: they are not personal gods in a simple sense, but a sacred order or summons that transcends personal experience.
>>
> Please consider: is it “Yu Gong Moves the Mountain,” or “the Mountain Moves Yu Gong”?

In accordance with the author's request ([Statement on the Use of the BSD Daemon Figure:](https://www.mckusick.com/beastie/mainpage/copyright.html)), the copyright information is marked as follows:

```text
    BSD Daemon Copyright 1988 by Marshall Kirk McKusick.
    All Rights Reserved.

    Permission to use the daemon may be obtained from:
	Marshall Kirk McKusick
	1614 Oxford St
	Berkeley, CA 94709-1608
	USA
    or via email at mckusick@mckusick.com
```

## The Ship of UNIX: Is FreeBSD UNIX?

This question is far from clear on the surface. Many discussants, even those who lived through that era, find it hard to give a clear answer or clarification. One view holds that BSD has never undergone any UNIX certification, so the matter is settled simply by the absence of a legal trademark; others say only that FreeBSD is a successor and legitimate heir of UNIX, merely “real without the name”; yet another view holds that BSD is to UNIX as Linux is to UNIX.

The answers diverge because the question is not a purely technical puzzle to which legal trademark ownership or code inheritance can be simply applied. It involves deep ontological-philosophical questions: is it that one cannot step into the same river twice, or not even once? How one answers this question reflects one's view of philosophy and of science and technology.

>> **The Ship of Theseus**
>>
>> Theseus and the young Athenians returned safely in a thirty-oared great ship, and the Athenians preserved this ship down to the era of Demetrius of Phalerum. They took away the old planks as they rotted one after another and replaced them with sound new planks. From then on, this ship became a frequent example in philosophers' disputes about the development of things: one school holds that it is still the original ship, while another argues that it is no longer the original ship.
>>
> - Plutarch. 希腊罗马名人传[M]. Huang Hongxu, Lu Yongting, Wu Pengpeng, trans. Beijing: The Commercial Press, 1990: 23.
>
> **Discussion Questions**
>
> 1. If this ship has had some components replaced, is it still the Ship of Theseus?
>
> 2. If one day all of the ship's original components have been completely replaced, is it still the Ship of Theseus?
>
> 3. If all the replaced components are assembled into a new ship, is that ship the Ship of Theseus?

The BSD operating system is not a replica but an open-source derivative of AT&T Research Unix, one of the two major branches of UNIX alongside modern UNIX® System V. Before 4.4BSD, BSD was called BSD UNIX in full.

![The Ship of UNIX: Is FreeBSD UNIX?](../.gitbook/assets/bsd-unix-history.png)

At first, UNIX was an operating system developed by AT&T. In the early 1980s, the Computer Systems Research Group (CSRG) of the University of California, Berkeley was formally established, began to study UNIX in depth, and developed a great many userland programs for it, forming the new system BSD (Berkeley Software Distribution). Over time, the BSD systems gradually developed, adding many innovations, such as implementing the TCP/IP protocol stack. By the early 1990s, the CSRG began to reimplement AT&T's proprietary code and released Networking Release 2 (Net/2) in 1991. However, a small amount of AT&T code remained in Net/2, becoming the fuse for the later USL lawsuit. In 1992, William Jolitz and Lynne Jolitz ported Net/2 to the Intel i386 platform, forming 386BSD. In 1993, FreeBSD and NetBSD were successively forked from 386BSD. After the settlement of the USL lawsuit in 1994, the 4.4BSD-Lite released removed all AT&T code entirely, and FreeBSD 2.0 (November 1994) and later NetBSD releases successively integrated 4.4BSD-Lite code. Thereafter, the BSD systems further split: in 1995, OpenBSD was forked from NetBSD, and in 2003, DragonFly BSD was forked from FreeBSD.

If you look at FreeBSD's source code, you can also see comments and copyright notices left by early developers as early as 1982:

```C
/*-
 * SPDX-License-Identifier: BSD-3-Clause
 *
 * Copyright (c) 1982, 1986, 1993
 *	The Regents of the University of California.  All rights reserved.

 * ……以下省略许可证原文……
 *
 */
```

The above copyright notice comes from the source file **sys/sys/_timespec.h**.

> **Discussion Questions**
>
> How should we understand the relationship between FreeBSD and UNIX?

## References

- Marshall Kirk McKusick. History of the BSD Daemon[EB/OL]. [2026-06-01]. <https://www.mckusick.com/beastie/index.html>. This page explains the history of the BSD Daemon.
- M.D.Fuller, BSD For Linux Users[EB/OL]. [2026-06-01]. <https://www.over-yonder.net/~fullermd/rants/bsd4linux/01>. This article repeats the saying “Linux is what you get when a bunch of PC hackers sit down and try to write a Unix system for the PC. BSD is what you get when a bunch of Unix hackers sit down to try to port a Unix system to the PC.”
- FreeBSD Project. The UNIX system family tree: Research and BSD[EB/OL]. [2026-10-05]. <https://github.com/freebsd/freebsd-src/blob/main/share/misc/bsd-family-tree>. The FreeBSD Project's official tree of research UNIX and BSD.
- FreeBSD Foundation. Join us to celebrate FreeBSD Day![EB/OL]. [2026-03-26]. <https://freebsdfoundation.org/freebsd-day/>
- Identity Over Time[EB/OL]. [2026-03-26]. <https://plato.stanford.edu/entries/identity-time>. SEP entry: identity over time.
- Sorites Paradox[EB/OL]. [2026-03-26]. <https://plato.stanford.edu/entries/sorites-paradox/>. SEP entry: the heap paradox and the bald-man paradox.

## Exercises

1. Watch the documentary *Revolution OS* (Moore J T S, director. Revolution OS[V]. United States: Seventh Art Releasing, 2002), and combine the film's content with the UNIX/BSD history described in this chapter to analyze the open-source movement's impact on the traditional commercial software model.
