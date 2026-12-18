# FreeBSD Ask

![🎉 Welcome to the world of BSD!](.gitbook/assets/web-logo.png)

🎉 Welcome to the world of BSD (Berkeley Software Distribution, the Berkeley software distribution)!!!

The FreeBSD project carries on the unfinished work of the **Computer Systems Research Group (CSRG)**.

FreeBSD is a truly **free** (liberty) **operating system** that, in this ever-changing and unpredictable world, still holds to the BSD UNIX philosophy — **heeding the ancient laws and pursuing true freedom**.

## Contents Summary

This book is an open-source research work about the FreeBSD operating system.

[~~The FreeBSD project is about to be archived~~ ...to protect our beloved operating system... what we can do is, write a book!](https://www.bilibili.com/bangumi/media/md3068) (paraphrasing the classic slogan from Love Live! School Idol Project[Z]. Japan: SUNRISE, 2013-01-06)

"Getting Started" is a kind of joy, and "Running Away" is a kind of magnanimity. "I set out on a whim and returned when the whim was spent — why must it be FreeBSD?" (paraphrasing the *Book of Jin*, the biography of Wang Xizhi with the appended biography of Wang Huizhi[M] // Fang Xuanying. *Book of Jin*. Beijing: Zhonghua Book Company, 1996)

> **Note**
>
> What is presented here is the fourth edition (development version). Although the chapters already included have been reviewed and revised, they are still not final. The structure of the development version is unstable, and **it is not recommended** to bookmark any chapter or section, as it may soon become invalid.

## About the FreeBSD Chinese Community

![WeChat official account](.gitbook/assets/wechatnew.png)

WeChat official account: bsdcn2018

- The primary contact for the FreeBSD Chinese Community (CFC) is the QQ group (a Chinese messaging platform): [787969044](https://qm.qq.com/q/cX5mpJ36gg)

![FreeBSD Chinese Community QQ group](.gitbook/assets/2025-qq.png)

- WeChat group (a Chinese messaging app): Due to WeChat platform restrictions, you must first join the QQ group, then contact the group owner to obtain a fresh QR code for joining.
- Discord: <https://discord.gg/j7VhWrhp3e> (a proxy is required; accessible via the web interface)
- Telegram group: [https://t.me/oh_my_BSD](https://t.me/oh_my_BSD) (a proxy is required)

## Electronic Documents

This book provides electronic documents in two formats:

- PDF (for printing and offline reading on desktop) download: <https://docs.bsdcn.org/bsdbook.pdf> ![PDF file status](https://img.shields.io/website?url=https%3A%2F%2Fdocs.bsdcn.org%2Fbsdbook.pdf&up_message=%E6%96%87%E4%BB%B6%E5%8F%AF%E7%94%A8&down_message=%E6%96%87%E4%BB%B6%E4%B8%8D%E5%8F%AF%E7%94%A8&style=for-the-badge&label=%E6%96%87%E6%A1%A3%E7%8A%B6%E6%80%81)

- EPUB (for offline reading on mobile) download: <https://docs.bsdcn.org/bsdbook.epub> ![EPUB file status](https://img.shields.io/website?url=https%3A%2F%2Fdocs.bsdcn.org%2Fbsdbook.epub&up_message=%E6%96%87%E4%BB%B6%E5%8F%AF%E7%94%A8&down_message=%E6%96%87%E4%BB%B6%E4%B8%8D%E5%8F%AF%E7%94%A8&style=for-the-badge&label=%E6%96%87%E6%A1%A3%E7%8A%B6%E6%80%81)

The content of the electronic documents is synchronized in real time with the web version and updated with each Git commit; the file names remain unchanged.

On mobile, it is recommended to read the EPUB document using [WeChat Read (a Chinese e-book reading app)](https://play.google.com/store/apps/details?id=com.tencent.weread&hl=zh); on desktop, [CAJViewer 9](https://cajviewer.cnki.net/download.html) is recommended.

The e-books are made possible by the [GitBook PDF/EPUB export tool](https://github.com/FreeBSD-Ask/gitbook-pdf-export) developed by [safreya](https://github.com/safreya), which converts GitBook projects into PDF and EPUB documents.

## Deployment Addresses

This book is served through three subdomains, each using a different website architecture:

- <https://book.bsdcn.org>
- <https://docs.bsdcn.org>
- <https://doc.bsdcn.org> (faster access from within the country)

The FreeBSD Chinese community has not deployed this book on any other domain; the only official domain is `bsdcn.org`.

## Feedback

Due to the limits of the editors' ability, there are inevitably omissions and errors in the book.

If you encounter content problems or website technical issues, please send an email to ykla [yklaxds@gmail.com](mailto:yklaxds@gmail.com). Content issues can also be reported through a GitHub pull request; the entry point is at the bottom right of the page on the desktop web version, or at the lower left of the footer.

For questions related to the FreeBSD Chinese community, please join the QQ group and contact the group owner.

Please make sure you follow the [FreeBSD Chinese Community Code of Conduct (CoC)](https://docs.bsdcn.org/CODE_OF_CONDUCT).

## Goals and Direction

Building on the existing foundation, gradually realize the Chinese community's *Design and Implementation of the FreeBSD Operating System*.

## Donations

Please consider donating to the FreeBSD Foundation first.

![Donating to the FreeBSD Foundation](.gitbook/assets/proud-donor.png)

[Donate to the FreeBSD Foundation](https://freebsdfoundation.org/donate-to-freebsd-foundation/)

Supported payment methods: Mastercard debit cards and VISA credit cards (payable via Amazon Pay or Google Pay).

Microsoft Rewards is a points program offered by Microsoft Bing search. You can [donate to the FreeBSD Foundation](https://rewards.bing.com/redeem/000999036000?causeId=840-841545163&&PC=EMMX01) with Microsoft Rewards points. The same method can also be used to [donate to the NetBSD Foundation](https://rewards.bing.com/redeem/000999036000?causeId=840-134134071&PC=EMMX01).

## Contributors

![Contributors](https://contrib.rocks/image?repo=FreeBSD-Ask/FreeBSD-Ask)

## License and Legal Statement

Parts of this book reference, translate, or adapt content from the FreeBSD Documentation Project, and the rights to the original works belong to The FreeBSD Project. The license is as follows:

```text
Copyright 1994-2026 The FreeBSD Project.

Redistribution and use in source (AsciiDoc) and 'compiled' forms (HTML, PDF,
EPUB and so forth) with or without modification, are permitted provided that
the following conditions are met:

1. Redistributions of source code (AsciiDoc) must retain the above copyright
   notice, this list of conditions and the following disclaimer as the first
   lines of this file unmodified.

2. Redistributions in compiled form (converted to PDF, EPUB and other formats)
   must reproduce the above copyright notice, this list of conditions and the
   following disclaimer in the documentation and/or other materials provided
   with the distribution.

THIS DOCUMENTATION IS PROVIDED BY THE FREEBSD DOCUMENTATION PROJECT "AS IS" AND
ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED
WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE FREEBSD DOCUMENTATION PROJECT BE LIABLE FOR
ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES
(INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES;
LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON
ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
DOCUMENTATION, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

As part of the project's goals, we will, as soon as possible, fully rewrite this portion of content that is directly quoted from the manual.

Unless otherwise noted, the text, illustrations, and other content of this book are published under the [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) license. You do not need to cite chapter sources precisely; citing the project home page is sufficient.

[![License: CC BY 4.0](https://img.shields.io/badge/License-CC_BY_4.0-orange.svg)](https://creativecommons.org/licenses/by/4.0/)

All code examples in this book are published under the [BSD 2-Clause License](https://opensource.org/license/bsd-2-clause).

[![License: BSD 2 Clause](https://img.shields.io/badge/License-BSD--2--Clause-EB0028.svg)](https://opensource.org/license/bsd-2-clause)

Any third-party trademarks, service marks, trade dress, and copyrighted material referenced in this work have their associated rights held by their respective rights holders. The foregoing references are for the purposes of illustration, commentary, or teaching only.

If you believe this work infringes your rights, please contact by email ykla [yklaxds@gmail.com](mailto:yklaxds@gmail.com).

## Project History

*FreeBSD Ask* (Chinese title: 《FreeBSD 从入门到跑路》, literally "FreeBSD from Getting Started to Running Away") began on March 14, 2021; its prototype can be traced back to ykla's article *An Introduction to the Art, Science, and Philosophy of FreeBSD*, published on December 31, 2020.

---

![GitHub repository status chart](https://repobeats.axiom.co/api/embed/0268f0741b1257dd58a7489442bd7829d2670313.svg "Repobeats analytics image")

The chart above is provided by [Repobeats analytics image](https://repobeats.axiom.co/).

---

## ⭐ Star History

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=FreeBSD-Ask/FreeBSD-Ask&type=date&theme=dark&legend=top-left&sealed_token=m4veCu3-50Wb7qK0-YeYJKjFj34xrgYZkPf5Ulj9xhD2JSvGokY40UGIvabwLZLyZcLpfUDO9Fofznig3228xRTTln79uKGwBIB-9imIqabfi3cmwINO0A" />
  <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=FreeBSD-Ask/FreeBSD-Ask&type=date&legend=top-left&sealed_token=m4veCu3-50Wb7qK0-YeYJKjFj34xrgYZkPf5Ulj9xhD2JSvGokY40UGIvabwLZLyZcLpfUDO9Fofznig3228xRTTln79uKGwBIB-9imIqabfi3cmwINO0A" />
  <img alt="⭐ Star History" src="https://api.star-history.com/chart?repos=FreeBSD-Ask/FreeBSD-Ask&type=date&legend=top-left&sealed_token=m4veCu3-50Wb7qK0-YeYJKjFj34xrgYZkPf5Ulj9xhD2JSvGokY40UGIvabwLZLyZcLpfUDO9Fofznig3228xRTTln79uKGwBIB-9imIqabfi3cmwINO0A" />
</picture>

If this book has been helpful to you, you are welcome to star the [GitHub project repository](https://github.com/FreeBSD-Ask/FreeBSD-Ask) ⭐.
