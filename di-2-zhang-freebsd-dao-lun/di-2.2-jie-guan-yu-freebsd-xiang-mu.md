# 2.2 About the FreeBSD Project

## The FreeBSD Project's Purpose

The purpose of the FreeBSD project is to make FreeBSD's code used as widely as possible, so that everyone, whatever their purpose, can benefit from it. This purpose can be summarized as the open-sharing idea of “I seek what I can do for others, not what others do for me.”

The FreeBSD project's source code contains some software licensed under the GNU General Public License (GPL) and the GNU Lesser General Public License (LGPL); the project continues to work to reduce their proportion. Although these licenses require open source rather than closed source, they still bring certain legal challenges and additional complexity. To fully realize the FreeBSD project's purpose, that is, to provide software with as few conditions as possible and reduce complexity in commercial use, where possible the FreeBSD project prefers the less restrictive BSD license.

> **Discussion Questions**
>
>> Excerpt from the BSD 2-Clause license: “Redistribution and use in source and binary forms, with or without modification, are permitted provided that the following conditions are met.”
>>
>> You can continue to obtain the original BSD-licensed source code upstream, but if you use a version that is based on the original BSD-derived code but re-licensed under the GPL, you must still follow the GPL. This forms a one-way channel from BSD to GPL: once BSD source code is merged into a GPL project, it is like entering a “black hole,” and the GPL-ification of BSD code is irreversible. The BSD world is gradually being eaten away by the GPL. But in fact, BSD code has been reused to the greatest extent in both the open-source and closed-source worlds.
>
> 1. Besides being able to turn BSD-licensed software into proprietary software, how else should this “redistribution” be understood? Under the conditions (mainly some disclaimers and copyright notices), under what license can it be redistributed and relicensed?
>
> 2. Why does the Free Software Foundation say that the BSD 2-Clause license is compatible with GPLv2/GPLv3? If BSD-licensed software A enters GPLv2 project B and becomes part of it. When downstream users redistribute, under what conditions are they required to make software A also comply with GPLv2 rather than turn it into proprietary software through the BSD license? Why?
>
> 3. From the perspective of a license's infectivity, re-understand the GNU-ification of the Linux kernel and the de-GNU-ification of the FreeBSD base system.
>
> 4. How should the successful achievement of this code-reuse goal be understood?

## FreeBSD's Governance Structure

FreeBSD's governance structure includes the repositories, the foundation, the community, the committers, and the core team.

![FreeBSD's governance structure](../.gitbook/assets/unix-philosophy-model.png)

### The Source Repositories

The FreeBSD project has a long history, and its version-control tools have gone through CVS, SVN, and Git. Over the years, FreeBSD's central source tree was maintained with CVS (Concurrent Versions System). CVS is free software that provides source-control functionality. As the source tree expanded rapidly and the stored history grew enormously, CVS's technical limitations became increasingly apparent. The migration timeline of the repositories is as follows:

| Time | Repository | Event |
| ---- | ---------- | ----- |
| May 2008 | src | Migrated from CVS to SVN |
| May 2012 | doc | Migrated from CVS to SVN |
| July 2012 | Ports | Migrated from CVS to SVN (CVS and SVN ran in parallel) |
| February 2013 | Ports | CVS access formally closed |
| December 2020 | src | Migrated to Git |
| December 2020 | doc | Migrated to Git |
| April 2021 | Ports | Migrated to Git |

Git is now used for collaborative development.

The FreeBSD project's repositories are divided into three: freebsd-src (the source code), freebsd-ports (the Ports software ports), and freebsd-doc (the documentation). The three projects have equal standing.

### The FreeBSD Foundation

The FreeBSD Foundation is a nonprofit organization (**501(c)(3)**) in Boulder, Colorado, United States, dedicated to supporting and promoting the FreeBSD project and community worldwide. The foundation provides funding for software development through project grants, and staff it to respond to urgent problems promptly and implement new features. The foundation purchases hardware to improve and maintain FreeBSD infrastructure and funds people to raise test coverage and the level of continuous integration and automation. The foundation promotes FreeBSD through global technical conferences and events. It also provides workshops, educational materials, and demonstrations to recruit more users and contributors to FreeBSD. In addition, the foundation executes contracts, licensing agreements, and other legal arrangements on behalf of the FreeBSD project that require a recognized legal entity. All of the foundation's powers are concentrated in the board of directors, whose members are elected by the existing board of directors (new directors may be nominated only by current directors), and whose terms are set by the bylaws.

The FreeBSD Foundation is also responsible for compliance certification and standardization for the FreeBSD project, such as implementing a software bill of materials (SBOM) and meeting the EU's Cyber Resilience Act.

In most countries, the FreeBSD trademark is held by the FreeBSD Foundation.

### The FreeBSD Community

The FreeBSD project develops remotely over the network.

The FreeBSD community consists of developers and users from all over the world. The FreeBSD community is not a legal entity and has no fixed office. The FreeBSD community is not only an English-language community; there are also Chinese, Russian, Korean, Japanese, and other communities.

### The Committers

Committers are people who have the right to write directly to the FreeBSD repositories. To become a committer, one must go through a mentorship mechanism and must be recommended by an existing committer. To guard against potential security risks, committerships are not lifetime appointments; the inactivity thresholds for each repository are as follows:

| Repository | Inactivity threshold |
| ---------- | -------------------- |
| freebsd-src | At least one commit within 18 months |
| freebsd-doc | At least one commit within 18 months |
| freebsd-ports | At least one commit within 12 months |

The rights of inactive committers are suspended, but may be restored on application.

### The FreeBSD Core Team

The FreeBSD core team is the highest leadership body of the FreeBSD project. By the bylaws it consists of 9 members, adopts collective leadership, and each member oversees a different subproject. The FreeBSD core team is responsible for granting or revoking committer rights and accounts, enforcing the Code of Conduct (CoC), and managing the project's subteams.

Elections for the FreeBSD core team are held every two years, and members may be re-elected. Only committers who have made at least one commit in the past 12 months (regarded as active committers) have the right to vote and to be elected.

In history, the core team has never had a complete turnover; in practice, a core team member usually serves two or more consecutive terms. Core team members and FreeBSD Foundation board members often hold overlapping positions.

The FreeBSD core team members do not directly derive any benefit from their roles; all are volunteers. Some members may be employed or sponsored by the FreeBSD Foundation to work on specific projects.

## Exercises

1. Analyze the FreeBSD committer mechanism and the core-team election system, choose another open source project (such as the Linux kernel or OpenBSD), and compare them from the three dimensions of governance structure, code-review process, and decision-making mechanism.
