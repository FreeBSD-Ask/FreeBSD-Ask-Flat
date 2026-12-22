# 8.2 FreeBSD Software Repositories

FreeBSD's software sources fall into four categories: pkg binary-package sources, kernel-module sources, PkgBase system sources, and Ports sources. They are configured separately, point to the official servers by default, and users in China usually need to switch to a mirror site to improve download speed.

## 15.0-RELEASE: Quickly Switching the pkg Software Source to the USTC Open Source Mirror

This configuration requires the reader to use the PkgBase method during installation; you can set the pkg binary-package source (built from Ports), the PkgBase source, and the kernel-module source.

Open the **/usr/local/etc/pkg/repos/FreeBSD.conf** file with the ee editor.

> **Tip**
>
> If it says the file does not exist, or after opening it the content is not `FreeBSD-base: { enabled: yes }`, this subsection does not apply. Configure manually as described below instead.

Clear the original content `FreeBSD-base: { enabled: yes }` in the **FreeBSD.conf** file.

Write the following content:

```sh
USTC-ports: {
  url: "https://mirrors.ustc.edu.cn/freebsd-pkg/${ABI}/quarterly",
  mirror_type: "none",
  signature_type: "fingerprints",
  fingerprints: "/usr/share/keys/pkg",
  enabled: yes
}

FreeBSD-ports: { enabled: no }

USTC-ports-kmods: {
  url: "https://mirrors.ustc.edu.cn/freebsd-pkg/${ABI}/kmods_quarterly_${VERSION_MINOR}",
  mirror_type: "none",
  signature_type: "fingerprints",
  fingerprints: "/usr/share/keys/pkg",
  enabled: yes
}

FreeBSD-ports-kmods: { enabled: no }

USTC-base: {
  url: "https://mirrors.ustc.edu.cn/freebsd-pkg/${ABI}/base_release_${VERSION_MINOR}",
  mirror_type: "none",
  signature_type: "fingerprints",
  fingerprints: "/usr/share/keys/pkgbase-${VERSION_MAJOR}",
  enabled: yes
}
```

Then run the command `pkg update -f` to refresh the software sources.

> **Tip**
>
> Change both `quarterly` occurrences in the configuration above to `latest` to use the rolling-update software source.

## Switching the Software Source for pkg Binary Packages (Binary Packages Built from Ports)

In FreeBSD, the pkg source has two configuration files, one at the system level and one at the user level. **Because this file changes with base-system updates, it is not recommended** to modify the **/etc/pkg/FreeBSD.conf** file directly.

> **Warning**
>
> Do not enable multiple pkg mirror sites at the same time, whether official mirrors (such as mixing `pkg.freebsd.org` with USTC) or unofficial domestic mirrors; mixing is not recommended. The consequence is similar to mixing quarterly-branch Ports with latest-branch pkg, which may break software dependencies. Case: [mixing caused the KDE desktop to be removed](https://blog.mxdyeah.com/post/freebsd-exp-kde6).

> **Warning**
>
> Do not mix `quarterly` and `latest` at the same time; keep them consistent across all configuration files.

To obtain rolling-update packages, change `quarterly` to `latest`. For the difference between the two, see above.

> **Note**
>
> For `CURRENT`, only `latest` is provided.

Example: using a command to change the system-level `pkg` source to latest:

```sh
# sed -i '' 's/quarterly/latest/g' /etc/pkg/FreeBSD.conf
```

### 14.X-RELEASE

#### Creating the User-Level Source Directory and File

Create the pkg repository configuration directory:

```sh
# mkdir -p /usr/local/etc/pkg/repos
```

Open the configuration file **/usr/local/etc/pkg/repos/USTC.conf** with the `ee` editor (the text file **USTC.conf** will be created automatically):

```sh
# ee /usr/local/etc/pkg/repos/USTC.conf
```

> **Note**
>
> In this section, **/usr/local/etc/pkg/repos/USTC.conf** is the configuration file shared by the pkg binary source, the kernel-module source, and the PkgBase source. Subsequent configurations do not repeat this step.

#### USTC Open Source Mirror

Edit the **/usr/local/etc/pkg/repos/USTC.conf** file and write **one** of the following configurations:

- quarterly:

```sh
USTC: {
  url: "https://mirrors.ustc.edu.cn/freebsd-pkg/${ABI}/quarterly",
  mirror_type: "none",
  signature_type: "fingerprints",
  fingerprints: "/usr/share/keys/pkg",
  enabled: yes
}
FreeBSD: { enabled: no }
```

- latest:

```sh
USTC: {
  url: "https://mirrors.ustc.edu.cn/freebsd-pkg/${ABI}/latest",
  mirror_type: "none",
  signature_type: "fingerprints",
  fingerprints: "/usr/share/keys/pkg",
  enabled: yes
}
FreeBSD: { enabled: no }
```

### 15.0-RELEASE

Since `FreeBSD 15.0-RELEASE`, the name of the `FreeBSD` source has changed from `FreeBSD` to `FreeBSD-ports`.

#### Official Source

For more information, see the source code **usr.sbin/pkg/FreeBSD.conf.quarterly-release**[EB/OL]. [2026-03-26]. <https://github.com/freebsd/freebsd-src/blob/releng/15.0/usr.sbin/pkg/FreeBSD.conf.quarterly-release>. The same below.

This is the default software source after the 15.0-RELEASE system installation is complete.

#### USTC Open Source Mirror

Edit the **/usr/local/etc/pkg/repos/USTC.conf** file and write the following configuration (the quarterly branch means 2024Q3, 2025Q1, etc.):

```sh
USTC-ports: {
  url: "https://mirrors.ustc.edu.cn/freebsd-pkg/${ABI}/quarterly",
  mirror_type: "none",
  signature_type: "fingerprints",
  fingerprints: "/usr/share/keys/pkg",
  enabled: yes
}
FreeBSD-ports: { enabled: no }
```

If you use the latest branch (rolling updates, that is, built from the main branch of Ports), change it to the following configuration:

```sh
USTC-ports: {
  url: "https://mirrors.ustc.edu.cn/freebsd-pkg/${ABI}/latest",
  mirror_type: "none",
  signature_type: "fingerprints",
  fingerprints: "/usr/share/keys/pkg",
  enabled: yes
}
FreeBSD-ports: { enabled: no }
```

## Kernel-Module Source (Kernel modules, kmods)

### 14.X-RELEASE

#### USTC Open Source Mirror

Edit the **/usr/local/etc/pkg/repos/USTC.conf** file and write the following configuration (the quarterly branch means 2024Q3, 2025Q1, etc.):

If you use the quarterly branch, the configuration is as follows:

```sh
USTC-kmods: {
  url: "https://mirrors.ustc.edu.cn/freebsd-pkg/${ABI}/kmods_quarterly_${VERSION_MINOR}",
  mirror_type: "none",
  signature_type: "fingerprints",
  fingerprints: "/usr/share/keys/pkg",
  enabled: yes
}
FreeBSD-kmods: { enabled: no }
```

If you use the latest branch, the configuration is as follows:

```sh
USTC-kmods: {
  url: "https://mirrors.ustc.edu.cn/freebsd-pkg/${ABI}/kmods_latest_${VERSION_MINOR}",
  mirror_type: "none",
  signature_type: "fingerprints",
  fingerprints: "/usr/share/keys/pkg",
  enabled: yes
}
FreeBSD-kmods: { enabled: no }
```

### 15.0-RELEASE

Since `FreeBSD 15.0-RELEASE`, the name of the `kmods` source has changed from `FreeBSD-kmods` to `FreeBSD-ports-kmods`.

#### USTC Open Source Mirror

Edit the **/usr/local/etc/pkg/repos/USTC.conf** file and write the following configuration (the quarterly branch means 2024Q3, 2025Q1, etc.):

If you use the quarterly branch, the configuration is as follows:

```sh
USTC-ports-kmods: {
  url: "https://mirrors.ustc.edu.cn/freebsd-pkg/${ABI}/kmods_quarterly_${VERSION_MINOR}",
  mirror_type: "none",
  signature_type: "fingerprints",
  fingerprints: "/usr/share/keys/pkg",
  enabled: yes
}
FreeBSD-ports-kmods: { enabled: no }
```

If you use the latest branch, the configuration is as follows:

```sh
USTC-ports-kmods: {
  url: "https://mirrors.ustc.edu.cn/freebsd-pkg/${ABI}/kmods_latest_${VERSION_MINOR}",
  mirror_type: "none",
  signature_type: "fingerprints",
  fingerprints: "/usr/share/keys/pkg",
  enabled: yes
}
FreeBSD-ports-kmods: { enabled: no }
```

> **Note**
>
> It is recommended to keep the Ports source and the kmods source (and, if PkgBase is enabled, the PkgBase source as well) on the same mirror site, to avoid potential dependency and other problems.

## PkgBase Sources for the Base System (FreeBSD 15.0 Technical Preview; Manually Enableable in 14.x)

`PkgBase` is introduced as a technical preview in `FreeBSD 15.0-RELEASE`; virtual machines and cloud images use PkgBase by default, while physical machines still use the traditional method by default. The FreeBSD project still supports the traditional method until the end of 15.X (it is planned to be removed in FreeBSD 16). When using `PkgBase` to upgrade the system in a production environment, take care to make backups.

> **Tip**
>
> 14.x users can choose to convert directly from the traditional installation method to PkgBase; see the other relevant chapters of this book.

### Official Source

Default path: **/etc/pkg/FreeBSD.conf** (do not modify; shown for illustration only)

```sh
FreeBSD-base: {
  url: "pkg+https://pkg.FreeBSD.org/${ABI}/base_release_${VERSION_MINOR}",
  mirror_type: "srv",
  signature_type: "fingerprints",
  fingerprints: "/usr/share/keys/pkgbase-${VERSION_MAJOR}",
  enabled: no
}
```

> **Note**
>
> According to the last few paragraphs of the FreeBSD source code [usr.sbin/bsdinstall/scripts/pkgbase.in](https://github.com/freebsd/freebsd-src/blob/releng/15.0/usr.sbin/bsdinstall/scripts/pkgbase.in), although the FreeBSD-base source in **/etc/pkg/FreeBSD.conf** is `enabled: no`, users who chose PkgBase during installation write the line `FreeBSD-base: { enabled: yes }` into the **/usr/local/etc/pkg/repos/FreeBSD.conf** file to explicitly override the default configuration. Therefore, PkgBase users actually have the FreeBSD-base source enabled by default.

#### USTC Open Source Mirror

Disable the officially enabled FreeBSD-base source:

```sh
# mv /usr/local/etc/pkg/repos/FreeBSD.conf /usr/local/etc/pkg/repos/FreeBSD.conf.back
```

> **Tip**
>
> In some environments, the file **/usr/local/etc/pkg/repos/FreeBSD.conf** may also contain definitions of repositories other than FreeBSD-base; users are advised to check the file contents before renaming it.

Edit the **/usr/local/etc/pkg/repos/USTC.conf** file and write the following configuration:

```sh
USTC-base: {
  url: "https://mirrors.ustc.edu.cn/freebsd-pkg/${ABI}/base_release_${VERSION_MINOR}",
  mirror_type: "none",
  signature_type: "fingerprints",
  fingerprints: "/usr/share/keys/pkgbase-${VERSION_MAJOR}",
  enabled: yes
}
```

> **Warning**
>
> For **RELEASE** versions of the system, PkgBase is almost fixed throughout the entire lifecycle!
>
> The repositories `base_latest` and `base_weekly` are intended only for STABLE or CURRENT!
>
> Do not change the string `base_release_${VERSION_MINOR}`!

> **Tip**
>
> When upgrading from a 14.X PkgBase system to 15.0, signature-key problems are common. Make sure **/usr/share/keys/pkgbase-15** exists (if missing, fetch it manually from the official source or refer to the upgrade instructions in the Release Notes). Otherwise a “no trusted public keys found” error occurs. See [15.0 Release Notes - Upgrading](https://www.freebsd.org/releases/15.0R/relnotes/#upgrade) and the related forum discussions for details.

## STABLE/CURRENT: Quickly Switching the pkg Software Source to the USTC Open Source Mirror

> **Warning**
>
> STABLE/CURRENT are not production versions and are not suitable for production environments. Users of the above versions are presumed to have a certain knowledge base, so this subsection does not list specific steps or much explanation.

### Kernel-Module Source

- For `FreeBSD 14.x-STABLE`

```sh
USTC-kmods: {
  url: "https://mirrors.ustc.edu.cn/freebsd-pkg/${ABI}/kmods_latest",
  mirror_type: "none",
  signature_type: "fingerprints",
  fingerprints: "/usr/share/keys/pkg",
  enabled: yes
}
FreeBSD-kmods: { enabled: no }
```

- For `FreeBSD 15.0-STABLE / FreeBSD 16.0-CURRENT`:

```sh
USTC-ports-kmods: {
  url: "https://mirrors.ustc.edu.cn/freebsd-pkg/${ABI}/kmods_latest",
  mirror_type: "none",
  signature_type: "fingerprints",
  fingerprints: "/usr/share/keys/pkg",
  enabled: yes
}
FreeBSD-ports-kmods: { enabled: no }
```

### PkgBase Source

```sh
USTC-base: {
  url: "https://mirrors.ustc.edu.cn/freebsd-pkg/${ABI}/base_latest",
  mirror_type: "none",
  signature_type: "fingerprints",
  fingerprints: "/usr/share/keys/pkgbase-${VERSION_MAJOR}",
  enabled: yes
}
```

## Ports Source (Distfiles)

For how to obtain Ports itself (via Git or an archive file), see the other chapters. This source is used to download the source code of the software in the Ports framework (each such software package is called a Port).

> **Warning**
>
> The Ports source may not be complete; this is constrained by the structure of the Ports framework. For details, see <https://github.com/ustclug/discussions/issues/408>.

Create or modify the file **/etc/make.conf**. Write **one** of the following configurations:

- Nanjing University Open Source Mirror

```ini
MASTER_SITE_OVERRIDE?=https://mirrors.nju.edu.cn/freebsd-ports/distfiles/${DIST_SUBDIR}/
```

- USTC Open Source Mirror

```ini
MASTER_SITE_OVERRIDE?=https://mirrors.ustc.edu.cn/freebsd-ports/distfiles/${DIST_SUBDIR}/
```

## Troubleshooting and Loose Ends

### Balancing Security and Convenience

Using an unofficial mirror improves download speed but introduces the risk of man-in-the-middle attacks—the mirror administrator could theoretically inject malicious code into the packages. The official FreeBSD cluster internally uses `zfs send/receive` rather than rsync to synchronize data, and the official rsync service is not open to the public, partly to reduce this kind of risk. For production environments with high security requirements, it is recommended to use the official source or to set up your own Poudriere build server to fully control the packages.

### Why the pkg Configuration File Should Write the Complete Options (mirror_type / signature_type / fingerprints)

Although pkg also works with only `url` and `enabled: yes` (pkg defaults to `mirror_type: "none"` and `signature_type: "none"`), doing so **disables signature verification**. The system will not check whether the packages downloaded by pkg have been tampered with, which may pose security risks (especially for Ports, kmods, and PkgBase system packages).

Its advantages are:

- Enabling `signature_type: "fingerprints"` and `fingerprints`: uses the official built-in FreeBSD keys to verify package signatures
- `mirror_type: "none"`: suitable for domestic HTTPS direct-link mirrors (because `pkg+https://` supports DNS SRV, the official source uses `"srv"`, but mirror sites do not need it)

It is recommended to always enable signature verification in production environments. Removing this configuration disables signature verification; unless you completely trust the network environment, this is not recommended.

> **Warning**
>
> Currently there is no official FreeBSD mirror site in mainland China.
>
> Users with high security requirements should use the default official mirror `pkg.freebsd.org`! It is officially built, distributed, and maintained by the FreeBSD project.
