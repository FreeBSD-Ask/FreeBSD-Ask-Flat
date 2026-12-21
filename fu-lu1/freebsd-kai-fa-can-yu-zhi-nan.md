# A Guide to Participating in FreeBSD Development

## Overview of the Method

There are many ways to participate in FreeBSD development, including translating documentation, submitting Ports, and submitting bug reports.

Read the FreeBSD project's code review and collaborative development platform documentation: <https://wiki.freebsd.org/Phabricator>.

The relevant documentation already explains the details in full. An account must be registered first and can be linked to GitHub, though after linking the displayed format of the user name may differ from expectations.

Besides Phabricator, FreeBSD now also accepts changes submitted through GitHub Pull Requests. For relatively simple and straightforward changes, a GitHub PR is currently the recommended submission method. The specific requirements include: the change should be essentially committable (a committer needs less than 10 minutes of extra work to merge it), it should pass the GitHub CI checks, feedback can be answered promptly, it should touch no more than about 10 files, and the change should be no more than about 200 lines. The same change should be submitted through only one method; avoid creating both a Phabricator review and a GitHub PR.

For code problems, a simpler solution is to fork the original repository's main branch (main) through GitHub, leave the main branch unchanged, and create a new branch B for development and modification.

After completing the modifications or development, synchronize the main branch and branch B to the latest state (this can be done through the web interface), then run the following commands on branch B:

```sh
git pull   # pull remote updates on the current branch
git checkout B   # switch to branch B
git diff -U999999 origin/main > 2023-1-24.diff   # generate the diff between the current branch and the remote main branch, and write it to 2023-1-24.diff
```

## A Complete Example of Git Submission Operations

```sh
root@generic:~ # git clone https://github.com/freebsd/freebsd-ports # clone the freebsd-ports repository locally
Cloning into 'freebsd-ports'...
remote: Enumerating objects: 6264931, done.
remote: Counting objects: 100% (15563/15563), done.
remote: Compressing objects: 100% (9249/9249), done.
remote: Total 6264931 (delta 6507), reused 14986 (delta 6260), pack-reused 6249368 (from 1)
Receiving objects: 100% (6264931/6264931), 2.12 GiB | 10.73 MiB/s, done.
Resolving deltas: 100% (3615966/3615966), done.
Checking objects: 100% (16777216/16777216), done.
Updating files: 100% (161546/161546), done.
root@generic:~ # cd freebsd-ports/
root@generic:~/freebsd-ports # git branch -a # view branches
* main
  remotes/origin/HEAD -> origin/main
  remotes/origin/main
  remotes/origin/rpi-firmware
root@generic:~/freebsd-ports # git checkout rpi-firmware # switch to the rpi-firmware branch (created through the GitHub web interface)
branch 'rpi-firmware' set up to track 'origin/rpi-firmware'.
Switched to a new branch 'rpi-firmware'
root@generic:~/freebsd-ports # git diff -U999999 origin/main > 2024.diff # generate the diff against the remote main branch and write it to 2024.diff
root@generic:~/freebsd-ports # ls -l 2024.diff
-rw-r--r--  1 root wheel 18021 Oct  6 03:59 2024.diff
```

The operation above generates a .diff file in the root directory of branch B. Upload it to [this link](https://reviews.freebsd.org/differential/) (the Create entry is in the upper-right corner of the page), click Create and fill in the relevant information to submit it for review.

This is a relatively convenient submission method. The amount of change in each submission should not be too large.

After submission, create a new bug at [https://bugs.freebsd.org/bugzilla](https://bugs.freebsd.org/bugzilla), explaining the changes and attaching the [https://reviews.freebsd.org](https://reviews.freebsd.org) link. Then attach the bug page link in [https://reviews.freebsd.org](https://reviews.freebsd.org); otherwise it may go unhandled for a long time.

> **Tip**
>
> A diff file is not treated as a file created by the change; the previous diff file does not need to be deleted before generating a new diff.

The operations above apply to the FreeBSD documentation sources (doc, src) and Ports. A few other operations need to be done on GitHub, such as status reports.

> **Tip**
>
> Participation in FreeBSD source code changes is fairly flexible: anyone can submit changes through the code review system. Linux kernel development, by contrast, mainly uses the kernel maintainer mailing lists, and submitted patches must be reviewed and accepted by the maintainers.

### Appendix: Some Possibly Useful Commands

- Configure a global Git HTTP proxy:

```sh
$ git config --global http.proxy http://192.168.1.169:7890
```

> **Tip**
>
> **192.168.1.169** and `7890` in the example above are placeholders and must be replaced with actual values.

- List all local and remote branches:

```sh
$ git branch -a
```

- Switch to local branch A:

```sh
$ git checkout A
```

## How to Develop a Port

Reading the FreeBSD Port Developer Handbook is recommended.

FreeBSD software is provided in the form of Ports, so developers do not need to consider how to package it into binary packages and similar matters. A Port itself does not contain the software's source code either; it is similar to Gentoo (Gentoo Portage's design philosophy originated from FreeBSD Ports), so in theory porting is relatively easy.

After porting, a report requesting a merge can be submitted to the bug reporting system (or sent directly to [https://reviews.freebsd.org/](https://reviews.freebsd.org/)); for the specific format, refer to examples of other software in the list. If there is no response for a long time, send an inquiry to the mailing list to see whether anyone can help commit it. If there is still no response, send it again after a week.

### References

- FreeBSD Project. FreeBSD Jenkins[EB/OL]. [2026-03-26]. <https://ci.freebsd.org/>. Provides real-time monitoring of the FreeBSD continuous integration build and test status.
- FreeBSD Project. FreeBSD pkg binary package build status page[EB/OL]. [2026-03-26]. <https://pkg-status.freebsd.org/>. Provides a visual interface for Ports package build status and failure analysis.
- FreeBSD Project. Contribution Guidelines for GitHub[EB/OL]. [2026-04-17]. <https://github.com/freebsd/freebsd-src/blob/main/CONTRIBUTING.md>. The FreeBSD source code contribution guide, explaining when to use GitHub PRs and when to use Phabricator.
- The FreeBSD Foundation. Submitting GitHub Pull Requests to FreeBSD[EB/OL]. [2026-04-17]. <https://freebsdfoundation.org/submitting-github-pull-requests-to-freebsd/>. Explains the complete process of submitting Pull Requests to FreeBSD through GitHub.

## Automatically Generating BSD libc Documentation with a Script

First, install the required software packages.

- Install using pkg:

```sh
# pkg install groff ghostscript10
```

- Or install using Ports:

```sh
# cd /usr/ports/textproc/groff/ && make install clean
# cd /usr/ports/print/ghostscript10/ && make install clean
```

Run the script and the PDF document will be found in a folder on the same path. For the script and the ready-made document, see: FreeBSD-Ask. BSDlibc[EB/OL]. [2026-03-26]. <https://github.com/FreeBSD-Ask/BSDlibc>.

### References

- mrclksr. where's bsd libc documentation?[EB/OL]. [2026-03-26]. <https://web.archive.org/web/20180216154558/https://forums.freebsd.org/threads/wheres-bsd-libc-documentation.63107/>. Discusses how to generate BSD libc documentation. The original solution no longer works.

Improvements to the original solution:

- The problem with `if zgrep -q '.Lb libc' $i && zgrep -q '.Sh LIBRARY' $i; then` is that `.Lb libc` matches not only libc but also libraries starting with libc, such as libcalendar. It can be rewritten as `.Lb libc$` to solve this problem.
- The organization and ordering of the body are not reasonable; it is not arranged by functional module or other logic, so it is unsuitable for systematic study but can be used for quick reference.

## Discussion Questions

1. Fork the FreeBSD source code repository, fix a small documentation issue, generate a diff file, and submit it through the code review process.
2. Analyze the differences between the FreeBSD and Linux kernel contribution mechanisms, and discuss their impact on the threshold for community participation.
3. Improve the BSD libc documentation generation script, reorganize the document structure by functional module, and generate a new PDF document.
