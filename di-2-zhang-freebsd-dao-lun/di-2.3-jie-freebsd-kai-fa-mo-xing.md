# 2.3 The FreeBSD Development Model

FreeBSD's version releases proceed as follows: after the STABLE branch is forked from CURRENT (the `main` branch), the STABLE branch goes through an iterative cycle of ALPHA → BETA → RC → RELEASE, while the STABLE branch's ABI remains fixed, each stage with its clearly defined use case.

## Overview of FreeBSD Versions

FreeBSD's version-management system comprises two development branches (CURRENT and STABLE) and four release stages (ALPHA → BETA → RC → RELEASE), where ALPHA is a pre-release snapshot taken after the STABLE branch is created.

The concrete flow: CURRENT → fork STABLE branch → ALPHA → BETA → RC → RELEASE.

A RELEASE version goes through the complete BETA→RC testing cycle; after release it accepts only security and stability fixes and is suitable for production environments.

![FreeBSD's version changes](../.gitbook/assets/bsd-release-versions.png)

> **Note**
>
> The version-change relationship shown in this diagram is rather simplified. In the actual flow, the X.0-RELEASE comes from the X-STABLE branch, and X-STABLE is forked from the `main` branch (that is, X.CURRENT).

> **Note**
>
> The `freebsd-update` command applies only to ALPHA, BETA, RC, and RELEASE versions; other versions (such as CURRENT, or non-release snapshots of STABLE) must be updated by compiling from source or with the binary PkgBase.

## The CURRENT Branch

FreeBSD-CURRENT is the most cutting-edge source code of FreeBSD, containing work in progress, experimental changes, and transitional mechanisms that may appear in the next official release. Although many FreeBSD developers compile FreeBSD-CURRENT's source every day, sometimes the source will not compile. Such problems are resolved as soon as possible, but whether FreeBSD-CURRENT brings disaster or new features depends on which source snapshot is synchronized.

FreeBSD-CURRENT mainly serves three groups of interested parties:

- Members of the FreeBSD community actively involved in a particular part of the source tree.

- Enthusiastic testers who are willing to spend time solving problems, offering suggestions about changes and FreeBSD's overall direction, and submitting patches.

- Users who want to follow FreeBSD's state, use the current source as a reference, or occasionally comment or contribute code.

Pre-release features have not been sufficiently tested and are likely to be defective, so FreeBSD-CURRENT should not be treated as a shortcut to obtaining new features early. Other commits may likewise introduce new defects rather than fix existing ones, so it is not a shortcut to obtaining defect fixes either. FreeBSD-CURRENT does not receive “official support.”

Users of -CURRENT should follow FreeBSD-CURRENT:

1. Join the [FreeBSD-CURRENT mailing list](https://lists.freebsd.org/subscription/freebsd-current) and the [source repository main-branch commit list](https://lists.freebsd.org/subscription/dev-commits-src-main). This is **required** in order to know what people are saying about the system's current state and to receive important announcements about FreeBSD-CURRENT. The [source repository main-branch commit list](https://lists.freebsd.org/subscription/dev-commits-src-main) records the commit-log entry for each change, along with information about possible side effects.

    To join these lists, visit the [FreeBSD lists server](https://lists.freebsd.org/), click the list you want to join, and follow the instructions. If you want to track changes across the whole source tree, not just FreeBSD-CURRENT, subscribe to the [source repository commit list for all branches](https://lists.freebsd.org/subscription/dev-commits-src-all).

2. Synchronize with the FreeBSD-CURRENT source code. Usually git is used to check out the -CURRENT code from the `main` branch of the FreeBSD Git repository.
3. Because the repository is large, some users choose to synchronize only the part of the source they are interested in or the part they are contributing patches to. But users who plan to compile the operating system from source must download **all** of FreeBSD-CURRENT, not just selected parts. Read the [FreeBSD-CURRENT mailing list](https://lists.freebsd.org/subscription/freebsd-current) and **/usr/src/UPDATING** to stay current and learn about the boot processes that may sometimes become necessary.
4. Get involved! It is recommended that FreeBSD-CURRENT users submit enhancements or defect fixes; patches with accompanying code are always welcome.

## The STABLE Branch

FreeBSD-STABLE is the development branch used to release major versions.

Unlike the notion of a “stable release” in a typical Linux distribution, the “stable” in its name refers to the branch's ABI (Application Binary Interface) staying stable, not to the overall stability of the system; it can also be understood as “fixed.” Do not update any production server to FreeBSD-STABLE, an insufficiently tested development or testing environment. Use the latest official FreeBSD release, that is, RELEASE.

Code in the CURRENT branch, after being sufficiently tested (usually requiring the minimum three-day MFC requirement, where MFC means `Merge From CURRENT`, similar to `backporting`), is pushed to the STABLE branch, but this does not guarantee that neither branch has major defects. Although the FreeBSD-STABLE branch should always compile and run, this is not guaranteed.

STABLE is still a development branch; at any time, FreeBSD-STABLE source may not be suitable for general use. It is just another engineering development track, not aimed at end users.

More users run FreeBSD-STABLE than FreeBSD-CURRENT, so defects and edge cases not found in FreeBSD-CURRENT surface in FreeBSD-STABLE; therefore FreeBSD-STABLE should not be tracked blindly.

Developers who want to follow or participate in FreeBSD's development process, especially in relation to the next FreeBSD release, should consider following FreeBSD-STABLE.

To follow FreeBSD-STABLE:

1. Join the [FreeBSD-STABLE mailing list](https://lists.freebsd.org/subscription/freebsd-stable), so that you learn in time of build dependencies or other issues that need special attention in FreeBSD-STABLE. Developers also announce on this list the controversial fixes or updates they are considering, and users can respond and give their opinions during that period.

   Join the relevant git lists to track the selected branch. For example, a user tracking the 15-STABLE branch should join the [stable-branch commit list](https://lists.freebsd.org/subscription/dev-commits-src-branches). This list records the commit-log entry for each change and any information about possible side effects.

   To join these lists, visit the [FreeBSD lists server](https://lists.freebsd.org/), click the list you want to join, and follow the instructions. If you want to track changes across the whole source tree, subscribe to the [source repository commit list for all branches](https://lists.freebsd.org/subscription/dev-commits-src-all).
2. Install a new FreeBSD-STABLE system; you can obtain weekly snapshots based on FreeBSD-STABLE from FreeBSD mirror sites for installation.

   To compile or upgrade an existing FreeBSD system to FreeBSD-STABLE, use git to check out the source of the desired branch. Branch names (such as **stable/15**) are listed at <https://www.freebsd.org/releng>.
3. Before compiling or upgrading to FreeBSD-STABLE, carefully read **/usr/src/Makefile**, the [FreeBSD-STABLE mailing list](https://lists.freebsd.org/subscription/freebsd-stable), and **/usr/src/UPDATING** to stay current and learn about other boot processes that may be needed during the transition to the next release.

## Exercises

1. Analyze FreeBSD's version-change history.
