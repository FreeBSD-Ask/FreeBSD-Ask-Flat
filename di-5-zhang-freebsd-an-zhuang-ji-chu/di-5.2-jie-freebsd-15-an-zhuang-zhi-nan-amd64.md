# 5.2 FreeBSD 15 Installation Guide (AMD64)

FreeBSD 15.0-RELEASE is installed with the bsdinstall tool, and the flow covers disk partitioning, network configuration, system-component selection, and user-account creation. This section uses the AMD64 architecture `disc1.iso` image as an example and records the complete operation from system boot to first login.

> **Note**
>
> The content of this section is based on the author's actual operation records on specific hardware and virtualization environments; some conclusions (such as memory thresholds, timeout values, and failure behaviors) come from personal testing experience and may differ on different hardware configurations or in later versions. Analyses involving source-code behavior are based on the source code of the FreeBSD 15.0-RELEASE release version.

The following installation instructions are based on `FreeBSD-15.0-RELEASE-amd64-disc1.iso`. The installation flow for `-dvd1.iso` and `-memstick.img` is similar. The bsdinstall installation flow is as follows:

![bsdinstall Installation Flow Overview](../.gitbook/assets/bsdinstall-sum.png)

> **Note**
>
> This section is demonstrated on VMware Workstation Pro 17 (using UEFI) and tested on VMware Workstation Pro 26H1.
>
> If installing on a physical machine, consider using the Rufus tool <https://rufus.ie/zh/> together with the image <https://download.freebsd.org/releases/amd64/amd64/ISO-IMAGES/15.0/FreeBSD-15.0-RELEASE-amd64-memstick.img>. This file is the USB installation image for FreeBSD 15.0-RELEASE on the amd64 architecture. Rufus is a third-party tool, and its version updates may change the interface; the image-file path is subject to the FreeBSD official release page. This recommendation is based on the tool version and image release status as of March 2026.

## Booting the Installation Disk

After completing the preliminary preparation, boot the system from the installation disk and enter the system installer.

![Boot Screen](../.gitbook/assets/boot-screen-15.png)

No operation is needed on this screen; wait ten seconds to automatically enter `1. Boot Installer [Enter]`, or press **Enter** directly.

Pressing any other key will pause the boot flow; you can then press a number key to continue, or press **ESC** to enter the **OK prompt**.

![OK Prompt](../.gitbook/assets/boot-ok-prompt.png)

On this screen, enter `menu` and press **Enter** to return to the main menu. Enter `?` to view all available commands.

Operation: press the number key at the start of an option to select it. In the status column of the boot-menu options, `on` means enabled and `off` means disabled.

| Option | Description |
| ------ | ----------- |
| `1. Boot Installer [Enter]` | Used to install the system |
| `2. Boot Single user` | Single-user mode, used to recover the root password or repair the disk. If the `secure_console` option in security hardening is enabled, entering single-user mode still requires the root password. This function is available only with physical access or a remote console (such as IPMI/IP-KVM) |
| `3. Escape to loader prompt` | Leaves the menu and enters the loader command line; enter `reboot` and press Enter to restart the system |
| `4. Reboot` | Reboot |
| `5. Cons: Video` | Selects the console output mode: video (`Video`), serial (`Serial`), dual mode with serial first (`Dual (Serial primary)`), or dual mode with video first (`Dual (Video primary)`) |
| `6. kernel (1 of 1)` | Selects the kernel to boot |
| `7. Boot Options` | Boot options |

![Boot Options](../.gitbook/assets/boot-options.png)

| `7. Boot Options` | Default | Description |
| ----------------- | ------- | ----------- |
| `1. Back to main menu [Backspace]` | On | Press **Backspace** to return to the parent menu |
| `2. Load System Defaults` | off | Restores the default configuration |
| `3. ACPI` | off | Advanced Configuration and Power Interface. The default off means this option is initially unselected. It is not recommended to turn it on manually unless necessary; if it really must be turned on, it is usually for ACPI-related fault diagnosis |
| `4. Safe Mode` | off | Safe mode |
| `5. Single user` | off | Single-user mode |
| `6. Verbose` | off | Verbose mode, adding more debugging output |

## The bsdinstall Installation Flow

After booting the installation disk, you enter the installation interface provided by the `bsdinstall` tool.

Press Enter or wait ten seconds, and the following screen appears automatically.

![FreeBSD Installer Welcome Screen](../.gitbook/assets/install-welcome.png)

> **Tip**
>
> This interface is provided by the `bsdinstall` tool.
>
> This section guides the user on how to use this tool to install FreeBSD. The tool exists not only in the installation image: after installation it still exists in the new system and can also be used to perform an ordinary installation flow (this point is an important reference for the advanced installation methods).
>
> The `bsdinstall` tool is essentially composed of a series of sh scripts, whose source code is at FreeBSD Project. freebsd-src/usr.sbin/bsdinstall[EB/OL]. [2026-03-25]. <https://github.com/freebsd/freebsd-src/tree/main/usr.sbin/bsdinstall>. This repository provides the source code of the FreeBSD system installation tool; the scripts are in the “scripts” folder.

The installer displays the welcome menu:

`Welcome to FreeBSD! Would you like to begin an installation or use the live system?`

Select `Install` on the left and press **Enter** to start the installation; the middle `Shell` enters the command line; the right `Live System` is the LiveCD mode.

Unless otherwise stated, in the following operations you can use **Tab** or the **arrow keys** to switch between options and press **Enter** to confirm the currently highlighted option. Note the red, bold initial letters of the options on the screen (such as **I**, **S**, and **L** in `Install`, `Shell`, and `Live System`). Pressing the corresponding letter key on the keyboard directly (case-insensitive) quickly selects and enters the corresponding interface.

Selecting the Live CD option lets you test some functions before installation. Before using the Live CD, note the following:

- Logging in to the system requires authentication; the username is `root` and the password is empty (just press **Enter**).

- Because the system runs directly from the installation medium, performance is usually weaker than a system installed on a hard disk. In extreme cases (such as when the built-in disk is a mechanical hard disk and the external device is a solid-state USB drive), the LiveCD's I/O performance may exceed that of a disk-installed system, but limited by USB bus bandwidth and the no-cache policy, this case is relatively rare in practice and hard to predict.

- This function provides only a command prompt, with no graphical interface.

> **Warning**
>
> Pressing **ESC** at any step **cannot** return to the previous menu; instead, it jumps directly to subsequent steps until you exit or complete the installation flow.

## Setting the Keyboard Layout

After entering the installer, first set the keyboard layout.

![Keyboard Layout Selection](../.gitbook/assets/keyboard-layout-15.png)

`The FreeBSD system console driver defaults to the standard US keyboard layout. You may choose another keyboard layout below.`

This is the keyboard-layout menu; press **Enter** directly to use the default US keyboard layout (the US keyboard layout is currently in general use in China).

## Setting the Hostname

After setting the keyboard layout, set the system hostname.

![Setting the Hostname](../.gitbook/assets/set-hostname.png)

`Please choose a hostname for this machine. If you are running on a managed network, ask the network administrator for a suitable name.`

This step sets the system hostname.

> **Warning**
>
> **Do not** press **Enter** directly at this step! This will cause the hostname to be empty, which may prevent display managers (such as SDDM) from starting properly.

> **Warning**
>
> The FreeBSD source code by default assumes that the hostname will be obtained via DHCP; if no hostname is set, the system does not automatically assign any value (including “Amnesiac”). According to the current source-code logic, there is no empty-hostname prompt when using DHCP; only when there is no network connection does the login information show “Amnesiac” with an error message.

### References

- FreeBSD Project. Bug 286847: If the hostname is not set for the host, the value “Amnesiac” should be written to rc.conf.[EB/OL]. [2026-03-25]. <https://bugs.freebsd.org/bugzilla/show_bug.cgi?id=286847>. This bug report proposes writing a default value when the hostname is empty; this bug report was found by the author.
- FreeBSD Project. freebsd-src/libexec/getty/main.c[EB/OL]. [2026-03-25]. <https://github.com/freebsd/freebsd-src/blob/80c12959679ab203459dc20eb9ece3a7328b7de5/libexec/getty/main.c#L178>. This code segment contains the login-prompt display logic, the source code of `Amnesiac`.
- FreeBSD Project. bsdinstall: Warn if hostname is empty[EB/OL]. [2026-03-25]. <https://github.com/freebsd/freebsd-src/pull/1700>. This PR adds a warning for an empty hostname.

## Selecting the Installation Type

After setting the hostname, select the system installation type. FreeBSD 15 provides two installation methods: the traditional distribution-set installation and the newer package installation.

> **Note**
>
> In FreeBSD 14, the installer does not offer the package (PkgBase) installation method and supports only the traditional distribution-set installation. The installation screen title then is “Select Components,” and you go directly to the component-selection step.

![Selecting the Installation Type](../.gitbook/assets/select-components-15.png)

`Would you like to use the traditional Distribution Sets or Packages (technical preview) to install the base system?`

### Packages (PkgBase, Technical Preview)

PkgBase is a new installation method; note the following points.

> **Warning**
>
> Network and partition configuration are detailed below. Please read the relevant sections before choosing.

![Network or Offline Installation](../.gitbook/assets/network-install-15.png)

`Would you like to fetch packages from the Internet, or use some packages included on this installation medium?`

The PkgBase scheme originated with the TrueOS project (formerly PC-BSD, sponsored by iXsystems, which independently maintained a FreeBSD-based PkgBase binary repository around 2019–2020, providing an important reference for the subsequent official adoption of the scheme by FreeBSD). The TrueOS core project later stopped development, but the PkgBase-related work was taken over by FreeBSD project maintainers and continues to evolve. PkgBase aims to manage the base system (kernel and user space) in package form, split into independent binary packages manageable by the `pkg` tool.

This design approach is fairly close to common Linux distributions. Note that PkgBase has a certain tension between system stability and ease of use:

- It may affect stability: the risk of damaging the base system increases (this problem has drawn increasing attention as feedback increased after widespread community use);
- It improves ease of use: it lowers the cost of switching between different FreeBSD version branches; developers can more conveniently update between branches such as stable and current, and ordinary users no longer have to endure the long wait of the freebsd-update tool.

#### Online Installation (Network)

If you choose online installation, the system downloads the required packages from the Internet. At this step, you can select components that need to be installed additionally.

![Selecting Installation Components](../.gitbook/assets/select-distribution-15.png)

`The minimal package set for a multi-user system will be installed by default. Please select the packages you wish to install additionally.`

| Component | Description |
| --------- | ----------- |
| `[X] base` | The complete base system (including devel and optional) |
| `[ ] debug` | Debug symbols for the selected components |
| `[ ] devel` | C/C++ compiler and related tools |
| `[X] kernel-dbg` | Kernel debug symbols |
| `[X] lib32` | 32-bit compatibility libraries |
| `[ ] optional` | Optional software (excluding the compiler) |
| `[ ] src` | System source tree |
| `[ ] tests` | Test suite |

#### Offline Installation (Offline, Limited Packages)

If you cannot connect to the network, you can choose offline installation. Offline installation uses the limited packages included in the installation medium and can complete the installation without a network connection.

![Selecting Installation Components](../.gitbook/assets/select-distribution-15.png)

`The minimal package set for a multi-user system will always be installed. Please select other packages to install.`

| Component | Description |
| --------- | ----------- |
| `[X] base` | The complete base system (including devel and optional) |
| `[ ] debug` | Debug symbols for the selected components |
| `[ ] devel` | C/C++ compiler and related tools |
| `[X] kernel-dbg` | Kernel debug symbols |
| `[X] lib32` | 32-bit compatibility libraries |
| `[ ] optional` | Optional software (excluding the compiler) |
| `[ ] src` | System source tree |
| `[ ] tests` | Test suite |

Testing shows that even with everything selected, a fully offline installation can be completed.

### Distribution Sets

Besides the package installation method, you can also choose the traditional distribution-set installation method, which is mature and stable.

![Selecting Installation Components](../.gitbook/assets/select-distribution-15-2.png)

`Select optional system components to install`

> **Tip**
>
> Unless otherwise stated, in the following operations press **Space** to select or deselect an entry (`[ ]` becomes `[ * ]`).
>
> Because some graphics-card drivers (such as `drm`) and other programs need the source code, and because testing shows that the `lib32` component may not work properly if installed separately after the system installation, it is recommended to select `lib32` and `src` during installation. On top of the default options, select `src` and `lib32` additionally.

> **Warning**
>
> **Do not** select components other than `kernel-dbg`, `lib32`, and `src`; these components need to be downloaded and installed from the network, which may be slow. Install them separately after the system installation if needed.
>
> If a prompt to select a mirror site appears during installation, it is usually because you selected extra components that need to be downloaded from the network; please avoid this operation.

| Option | Description |
| ------ | ----------- |
| `base-dbg` | Debug-symbol files for the base system |
| `kernel-dbg` | Kernel debug-symbol files |
| `lib32-dbg` | Debug-symbol files for the 32-bit compatibility libraries |
| `lib32` | Compatibility libraries for running 32-bit applications on a 64-bit system |
| `ports` | The FreeBSD Ports collection |
| `src` | The system source tree |
| `tests` | The operating-system test suite |

## Allocating Disk Space

After selecting the installation method and components, allocate disk space for the system.

FreeBSD 15.0-RELEASE supports choosing UFS or ZFS as the root file system. In older versions, the `bsdinstall` tool supported only UFS; FreeBSD Project. Revision 256361: bsdinstall: add ZFS support[EB/OL]. [2026-03-25]. <https://svn.freebsd.org/viewvc/base?view=revision&revision=256361>. This revision records that bsdinstall gained ZFS support, and `bsdinstall` began to support ZFS. With the manual installation method, booting from ZFS was already supported as early as the FreeBSD 8.0-CURRENT development stage (see delphij. Is ZFS as / a good idea?[EB/OL]. [2026-03-25]. <https://blog.delphij.net/posts/2008/11/zfs-1/>). This blog discusses the technical feasibility of early FreeBSD ZFS root-partition booting.

![Disk Partitioning Menu](../.gitbook/assets/disk-partition-menu-15.png)

Partitioning menu. `How would you like to partition the disk?`

| Configuration option | Description |
| -------------------- | ----------- |
| `Auto (ZFS) – Guided Root-on-ZFS` | Automatic (ZFS) – guided root-on-ZFS partitioning |
| `Auto (UFS) – Guided UFS Disk Setup` | Automatic (UFS) – guided UFS disk setup |
| `Manual – Manual Disk Setup (experts)` | Manual – manual disk setup (for experts) |
| `Shell – Open a shell and partition by hand` | Shell – open a shell and partition by hand |

For file-system details, see the other chapters (you can partition manually and extract the `txz` files to customize). Here the default `Auto (ZFS)` option is recommended. When available memory is less than 8 GB, the ZFS ARC cache may compete with applications for memory resources; in that case UFS may provide more predictable performance under everyday desktop or light server loads. 8 GB is not a hard limit; ZFS can still run with less memory (see the low-memory test below), but performance may drop significantly.

For the detailed methods of manual partitioning and partitioning through a shell, see the chapter of this book on manually installing FreeBSD.

### Auto (ZFS) (Using ZFS as the **/** File System)

> **Tip**
>
> Under extreme experimental conditions (performing only basic operations such as login and ls, with no actual workload), a ZFS system with 128 MB (traditional BIOS)/256 MB (UEFI) of memory can complete the boot, but it is completely unviable for production. For ZFS production environments, at least 2 GB of memory is recommended (OpenZFS officially recommends 8 GB or more for the best performance; below 2 GB it can run but is not recommended).

> **Note**
>
> If manual partitioning repeatedly reports errors such as the partition table being “corrupted” (`corrupted`), first exit the installer, reboot into shell mode, and try refreshing the partition table:
>
> ```sh
> # gpart recover ada0
> ```
>
> Expected output (example):
>
> ```sh
> # gpart recover ada0
> ada0 recovered
> ```
>
> Determine the `ada0` parameter according to the actual hard-disk device (it may be `da0`, `nda0`, etc.).
>
> If you are unsure of the current hard-disk device name, refer to the commands shown in the figure.
>
> ![Viewing Disk Devices](../.gitbook/assets/view-disk-devices.png)
>
> After refreshing, run the `bsdinstall` command to re-enter the installer interface.
>
> This problem may be related to partition-table adjustments.

![Detecting Devices](../.gitbook/assets/zfs-detect-device.png)

`Detecting devices, please wait (this may take some time)…`

![ZFS Configuration](../.gitbook/assets/zfs-config-15.png)

Most PCs and compatible machines manufactured after 2016 use UEFI firmware by default; choose `GPT (UEFI)`, and do not use the default option, otherwise a 512 KB `freebsd-boot` partition will be created (pure UEFI boot does not need this partition).

Only older computers (such as those before 2013) should consider the `GPT (BIOS)` option, which supports only BIOS boot; devices from the 2013–2015 transition period may support both Legacy BIOS and UEFI (via CSM); if both need to be compatible, choose `GPT (BIOS+UEFI)`.

| Configuration option | Description | Notes |
| -------------------- | ----------- | ----- |
| `>> Install Proceed with Installation` | >> Install | Proceed with installation |
| `T Pool Type/Disks: stripe: 0 disks` | Pool type/disks: stripe: 0 disks | See below for details |
| `- Rescan Devices *` | - Rescan devices * | |
| `- Disk Info *` | - Disk info * | |
| `N Pool Name zroot` | Pool name `zroot` | Default pool name `zroot` |
| `4 Force 4K Sectors? YES` | Force 4K sectors? Yes | 4K alignment |
| `E Encrypt Disks? NO` | Encrypt disks? No | For the login-system scheme after encryption, see the other chapters of this book |
| `P Partition Scheme` | Partition scheme GPT (UEFI) | Only older computers (before 2013) need to choose `GPT (BIOS+UEFI)` and similar options |
| `S Swap Size 2g` | Swap size 2 GB | If you really do not need swap, enter `0` or `0G` at `Swap Size` to skip creating it |
| `M Mirror Swap? NO` | Mirror swap? No | Whether to mirror the swap partition across multiple disks; if No, each disk's swap partition is independent |
| `W Encrypt Swap? NO` | Encrypt swap? No | |

> **Tip**
>
> If you set this option to `GPT (UEFI)` rather than another, the subsequent partitioning and system-update processes will be simpler.

> **Note**
>
> Set the swap-partition size (`Swap Size`) carefully. If the system is used as a desktop environment and needs hibernation, the swap space should be at least 1× the physical memory; if it is a pure server environment with more than 16 GB of memory, 4-8 GB of swap is usually enough; if memory is more than 64 GB and kernel crash dumps are not needed, swap can be smaller or even zero. Older systems with small physical memory that need to run large applications may appropriately increase it as the case requires. This is because ZFS and UFS file systems are hard to shrink once created, while using the `dd` command to create a swap file or adjusting later may bring performance overhead or complexity.

> **Tip**
>
> If you cannot determine which disk to choose later, you can select `- Disk Info *` at this step to view the details of each disk:
>
> ![Disk Information](../.gitbook/assets/disk-info.png)
>
> On this screen, select a disk and press **Enter** to view the details; select `<Back>` to return to the previous menu.
>
> ![Disk Details](../.gitbook/assets/disk-detail.png)
>
> On this screen, use the **up/down arrow keys** to browse. Press **Enter** to return to the previous menu.

![Selecting the Virtual Device Type](../.gitbook/assets/zfs-vdev-type-15.png)

`Select the virtual device type:`

| Configuration option | Description | Feature |
| -------------------- | ----------- | ------- |
| `Stripe` | Striped, that is, `RAID 0` | No redundancy; one hard disk suffices |
| `mirror` | Mirror, that is, `RAID 1` | n-way mirror; at least 2 hard disks |
| `raid10` | RAID 1+0 | n groups of 2-way mirrors; at least 4 hard disks (an even number of hard disks is required) |
| `raidz1` | RAID-Z1 | Single-redundancy RAID; at least 3 hard disks |
| `raidz2` | RAID-Z2 | Double-redundancy RAID; at least 4 hard disks |
| `raidz3` | RAID-Z3 | Triple-redundancy RAID; at least 5 hard disks |

The disk arrangement and redundancy relationships of the various vdev types are illustrated in the figure below (`D` means data disk, `P` means parity disk, and `M` means mirror disk):

![Disk Arrangement and Redundancy Relationships](../.gitbook/assets/zfs-vdev-type-15-2.png)

Press **Enter** directly to use the default `Stripe` type.

![Selecting the Target Disk](../.gitbook/assets/zfs-target-disk-15.png)

Select the target disk and press **Enter** to confirm the selection.

> **Tip**
>
> If you want to install the system to a USB drive or portable hard disk that is not recognized, try unplugging and reinserting the device, then select `- Rescan Devices *` above to rescan the device list.

> **Note**
>
> If the hard disk is an eMMC type, options such as `mmcsd0`, `mmcsd0boot0`, and `mmcsd0boot1` may appear; choose `mmcsd0`. In addition, if multiple hard disks coexist with the eMMC and another hard disk has more than 5 partitions, FreeBSD installed on the eMMC may stall at boot at the message `Mounting from zfs:zroot/ROOT/default failed with error 22: retrying for 3 more seconds`. If parameters are specified manually, it may cause a kernel panic. There is currently no more detailed report on this problem. If readers encounter this problem under a similar configuration, they are advised to submit a detailed report to FreeBSD Bugzilla, including: motherboard model, eMMC capacity and version, the partition-table structure and partition count of the other hard disk, and the kernel log and related dmesg output.

![Confirming Formatting](../.gitbook/assets/zfs-confirm-format-15.png)

`Last Chance! Are you sure you want to destroy all existing data on the following disks:`

This is the final warning and confirmation. Make sure important data has been backed up; the selected disks will be completely formatted. Use the **arrow keys** or **Tab** to move the focus to `<YES>` and press **Enter** to confirm.

> **Warning**
>
> This operation performs a whole-disk installation, and all data on the target disks will be lost! For a non-whole-disk installation (such as dual boot), see the other relevant chapters of this book.

#### Appendix: Mounting and Decrypting a geli-Encrypted ZFS Root Partition

If you enabled encryption for the ZFS root partition through bsdinstall's “Encrypt Disks” option during installation (this option uses geli(8) for disk-level encryption), the method to mount that disk later is as follows. Note that the geli disk-level encryption here is a different feature from ZFS native encryption (dataset-level AES-256-GCM encryption): ZFS native encryption is used to encrypt user home-directory datasets, and the related decryption operation is described in the user-creation step below.

Taking an NVMe hard disk as an example, the disk structure after enabling geli disk encryption (which also encrypts the swap space) is as follows:

| Partition type | Mount point | Device |
| -------------- | ----------- | ------ |
| efi | | **/dev/nda0p1** |
| freebsd-zfs | / | **/dev/nda0p2**, **/dev/nda0p2.eli** |
| freebsd-swap | | **/dev/nda0p3**, **/dev/nda0p3.eli** |

The EFI system partition is the same as in a normal installation, with no special changes. At boot, the system prompts for the password to decrypt and mount the root partition. If you need to mount this encrypted partition in the LiveCD environment, the operation is fairly convenient (no key file is needed, only the password). Assuming the root partition is **/dev/nda0p2**, run the following command:

```sh
# geli attach /dev/nda0p2
```

Expected output:

```sh
# geli attach /dev/nda0p2
Enter passphrase:
```

After entering the correct encryption password, no error message means decryption succeeded. Import the ZFS pool with the command `# zpool import zroot`, then mount the root file system with the command `# zfs mount zroot/ROOT/default`.

### Auto (UFS) (Using UFS as the **/** File System)

![UFS Partitioning Menu](../.gitbook/assets/ufs-partition-menu.png)

`How would you like to partition the disk?`

> **Tip**
>
> If you choose `Partition`, the options are the same as below.

![Selecting the Disk Usage](../.gitbook/assets/ufs-disk-usage.png)

`Would you like to use the entire disk, or partition the disk to coexist with other operating systems? Using the entire disk will erase all existing data on it.`

![Selecting the Partition Scheme](../.gitbook/assets/ufs-partition-scheme.png)

`Select a partition scheme for this volume`

| English | Description | Notes |
| ------- | ----------- | ----- |
| `APM Apple Partition Map` | Apple Partition Map | Used by Apple `PowerPC` (before 2006) |
| `BSD BSD Labels` | BSD disk labels | Recognized only by BSD |
| `GPT GUID Partition Table` | GPT GUID Partition Table | Used by modern computers (2013+) |
| `MBR DOS Partitions` | MBR Master Boot Record partition table | Used by older computers (the XP, Win7 era) |

![Reviewing the Partition Settings](../.gitbook/assets/ufs-review-partition.png)

`Please review the current disk-partition settings. If everything is correct, you may select Finish`

| English | Description |
| ------- | ----------- |
| `Create` | Create |
| `Delete` | Delete |
| `Modify` | Modify |
| `Revert` | Revert |
| `Auto` | Auto |
| `Finish` | Finish |

![Confirming the Commit](../.gitbook/assets/ufs-confirm-commit.png)

`Your changes have not been written to disk yet. If you chose to overwrite existing data, that data will be permanently deleted. Are you sure you want to commit the changes?`

| English | Description |
| ------- | ----------- |
| `Commit` | Commit |
| `Revert & Exit` | Revert and exit |
| `Back` | Back |

![Initializing the Disk](../.gitbook/assets/ufs-initialize-disk.png)

The disk is being initialized; this screen usually completes in a very short time.

---

If the PkgBase installation method was chosen earlier:

![Installation Process](../.gitbook/assets/installing-progress-15.png)

Verifying the relevant distribution files:

![Verifying Distribution Files](../.gitbook/assets/verify-distribution.png)

Extracting and installing the relevant distribution files:

![Extracting and Installing](../.gitbook/assets/extract-install.png)

## Setting the root Password

After disk partitioning is complete, set a password for the system administrator account.

![Setting the root Password](../.gitbook/assets/set-root-password-15.png)

`Please set a password for the system administrator account (root): the entered characters will not be visible. Changing the root password of the system being installed.`

> **Tip**
>
> On this screen, use the **up/down arrow keys** or **Tab** to move the focus between the different password input boxes. After entering, press **Enter** to confirm.

Enter the root password here. Note: the above screen says “the entered characters will not be visible,” but the actual behavior varies by version or terminal environment—in some cases a `*` mask is echoed, and in others there is no echo at all. In either case, press **Enter** to confirm after entering.

You are required to enter it twice to confirm consistency; if the two entries differ, `The passwords do not match` is displayed.

There is no mandatory strength requirement for the root password, but it cannot be empty. If the password is empty, `The password cannot be empty` is displayed, and a valid password must be entered to continue.

## Network Settings

After setting the root password, configure the network so that the system can connect to the Internet or a local network.

### Ethernet Card

First, the configuration method for an Ethernet card.

![Selecting the Network Interface](../.gitbook/assets/select-network-if-15.png)

`Please select the network interface to configure and its configuration mode`

- `Auto`: Automatic
- `Manual`: Manual
- `Cancel`: Cancel

Here select the network card to configure. Use the **arrow keys** to switch and press **Enter** to confirm the selection.

> **Note**
>
> In FreeBSD 14, the network-interface selection screen only prompts “Please select a network interface to configure,” without the Auto/Manual/Cancel options; after selecting the network card you go directly to the IPv4 configuration step.

#### Automatic (`Auto`)

![Automatic Network Configuration](../.gitbook/assets/auto-config-network-15.png)

`Sending router solicitation`; the installer will automatically detect and configure the network environment.

#### Manual (`Manual`)

![Configuring IPv4](../.gitbook/assets/config-ipv4.png)

`Would you like to configure IPv4 for this interface?`

Whether to configure IPv4. Press **Enter** to confirm the selection.

![Using DHCP](../.gitbook/assets/use-dhcp.png)

`Would you like to use DHCP to configure this interface?`

Whether to use automatic DHCP configuration. Press **Enter** to confirm the selection. If there is no DHCP server in the network environment or DHCP acquisition fails, the installer will prompt for manual entry of the IPv4 address, subnet mask, and default gateway; confirm this information in advance.

![Configuring IPv6](../.gitbook/assets/config-ipv6.png)

`Would you like to configure IPv6 for this interface?`

Whether to configure IPv6. This book does not cover IPv6, so choose `No` and press **Enter**. Configure it yourself if needed.

![Configuring DNS](../.gitbook/assets/config-dns.png)

`Configure the resolver`

Usually you can keep the DNS settings assigned by DHCP, or specify them manually. The example in the figure uses Alibaba Cloud Public DNS **223.5.5.5**. The following are common public DNS options:

| Provider | Primary address | Secondary address | Features |
| -------- | --------------- | ----------------- | -------- |
| Alibaba Cloud Public DNS | 223.5.5.5 | 223.6.6.6 | Many domestic nodes; fast resolution of domestic domains |
| Tencent DNSPod | 119.29.29.29 | 182.254.116.116 | Many domestic nodes; supports DoH/DoT |
| Cloudflare | 1.1.1.1 | 1.0.0.1 | The fastest globally, promises not to log user data, supports DoH/DoT |
| Google | 8.8.8.8 | 8.8.4.4 | Globally stable and reliable, supports DoH/DoT, logs retained for 24–48 hours |
| Quad9 | 9.9.9.9 | 149.112.112.112 | Swiss non-profit operation, automatically blocks malicious domains, does not log user IPs |

> **Note**
>
> Traditional DNS queries are transmitted in plaintext and may be intercepted or tampered with by third parties (such as DNS hijacking or DNS pollution). It is recommended to prefer providers that support encrypted DNS protocols (DoH or DoT) to protect the privacy and security of DNS queries. For domestic users accessing domestic websites, Alibaba Cloud or Tencent DNS usually has lower latency; when accessing international websites, Cloudflare or Google DNS may perform better.

Use the **arrow keys** to switch options and press **Enter** to confirm.

### Wireless Network Card/Wi-Fi Settings

> **Warning**
>
> Because of the known Bug 289202 (missing China regulatory domain), using the installer's wireless-network configuration function is currently not recommended. If a network connection is needed, prioritize completing the installation through an Ethernet card; it is recommended to configure the wireless network separately after the system installation is complete and rebooted, referring to the wireless-network chapter of this book (especially for cards such as Broadcom). Otherwise the installer may be unresponsive for a long time or trigger a kernel error (panic).

![Selecting the Wireless Network Interface](../.gitbook/assets/wifi-select-interface.png)

`Please select the wireless network interface to configure`

![Changing the Wireless Regulatory Domain](../.gitbook/assets/wifi-regulatory-domain.png)

`Change the wireless regulatory domain (currently FCC/US)?`

Modify the wireless regulatory domain and press Enter to confirm.

![Selecting the Region Code](../.gitbook/assets/wifi-country-code.png)

`Please select your region code`

Here you should choose `NONE` or `ROW` (Rest of World). `ROW` is a generic wireless regulatory-domain option; given that the China regulatory domain is not yet defined in regdomain.xml (Bug 289202), choosing this allows the wireless card to operate on the most conservative channel set, avoiding errors caused by selecting a specific country.

![Selecting the Region](../.gitbook/assets/wifi-region-select.png)

`Please select your region`

Select the corresponding region:

![Scanning Wireless Networks](../.gitbook/assets/wifi-scan-networks.png)

`Please wait 5 seconds while available wireless networks are scanned…`

Scanning.

> **Tip**
>
> As long as the system can recognize the network card, its driver is available. But the installer may fail to correctly scan all Wi-Fi networks. It is recommended to leave this blank and skip it, then reboot after the system installation and configure it referring to the wireless-network chapter of this book.

Find your Wi-Fi network in the list. If it is not found, try changing the wireless router's channel and retry.

![Selecting the Wi-Fi Network](../.gitbook/assets/wifi-select-network.png)

`Please select the wireless network to connect to`

Enter the Wi-Fi password to connect:

![Entering the Wi-Fi Password](../.gitbook/assets/wifi-enter-password.png)

![Configuring IPv4](../.gitbook/assets/config-ipv4.png)

`Would you like to configure IPv4 for this interface?`

Configure IPv4; press **Enter** to select.

![Using DHCP](../.gitbook/assets/use-dhcp.png)

`Would you like to use DHCP to configure this interface?`

Configure using DHCP; press **Enter** to select.

![Configuring IPv6](../.gitbook/assets/config-ipv6.png)

`Would you like to configure IPv6 for this interface?`

Configure IPv6; because this book does not use IPv6, choose `No` and press **Enter** to select. Configure IPv6 yourself if needed.

![Configuring DNS](../.gitbook/assets/config-dns.png)

`Configure the resolver`

Usually you can keep the DNS settings assigned by DHCP, or specify them manually. The example in the figure uses Alibaba Cloud Public DNS **223.5.5.5**. For other common public DNS options, see the table above. Use the **arrow keys** to switch options and press **Enter** to confirm.

### References

- FreeBSD Project. Regulatory Domain Support[EB/OL]. [2026-03-25]. <https://wiki.freebsd.org/WiFi/RegulatoryDomainSupport>. This page introduces the status of FreeBSD wireless regulatory-domain support.
- FreeBSD Project. freebsd-src/lib/lib80211/regdomain.xml[EB/OL]. [2026-03-25]. <https://github.com/freebsd/freebsd-src/blob/main/lib/lib80211/regdomain.xml>. This file defines the 802.11 wireless regulatory-domain configuration; the location of regdomain.xml in the source code.
- FreeBSD Project. regdomain.xml -- 802.11 wireless regulatory definitions[EB/OL]. [2026-03-25]. <https://man.freebsd.org/cgi/man.cgi?query=regdomain&sektion=5>. This manual page explains the wireless regulatory-domain configuration-file format; for the corresponding codes, see the **/etc/regdomain.xml** file in the system.
- Alibaba Cloud. Alibaba Cloud Public DNS[EB/OL]. [2026-03-25]. <https://www.alidns.com/>. This service provides public DNS resolution.
- Tencent Cloud. DNSPod Public DNS[EB/OL]. [2026-06-10]. <https://www.dnspod.cn/Products/Public.DNS>. The free public DNS recursive resolution service provided by Tencent.
- Cloudflare. Cloudflare DNS[EB/OL]. [2026-06-10]. <https://1.1.1.1/>. The public DNS service provided by Cloudflare with a focus on privacy and speed.
- Google. Google Public DNS[EB/OL]. [2026-06-10]. <https://dns.google/>. The global public DNS resolution service provided by Google.
- Quad9 Foundation. Quad9 DNS[EB/OL]. [2026-06-10]. <https://quad9.net/>. A security-focused public DNS service operated by a Swiss non-profit organization.

## Time Zone Settings

After network configuration is complete, set the system time zone to ensure the system time is displayed correctly.

![Selecting the Region](../.gitbook/assets/select-region.png)

`Please select your region`

Set the system time zone. China belongs to `5 Asia`. Use the **arrow keys** to select and press **Enter** to confirm.

![Selecting the Country or Region](../.gitbook/assets/select-country.png)

`Set the country or region`

Select `9 China`. Use the **arrow keys** to select and press **Enter** to confirm.

![Selecting the Time Zone](../.gitbook/assets/select-timezone.png)

China uniformly uses UTC+8 time (Beijing time); choose `1 Beijing Time`. Use the **arrow keys** to select and press **Enter** to confirm.

![Confirming the Time Zone](../.gitbook/assets/confirm-timezone.png)

`Does the time-zone abbreviation 'CST' look reasonable?`

CST is the abbreviation of China Standard Time; after confirming it is correct, press **Enter** to choose `Yes`.

![Setting the Time and Date](../.gitbook/assets/set-datetime.png)

`Set the time and date`

Press **Enter** directly to use the default settings.

![Confirming the Time and Date](../.gitbook/assets/confirm-datetime.png)

`Time and date`

Press **Enter** to confirm.

## Boot Service Settings

After the time-zone setting is complete, select the services to run automatically at system boot.

![Selecting Boot Services](../.gitbook/assets/select-services-15.png)

`Please select the services you want to run automatically at system boot`

> **Warning**
>
> **Do not select all!**
>
> **Never** select `local_unbound`, otherwise it may affect system DNS resolution (see FreeBSD Project. Bug 262290: After a normal FreeBSD installation and reboot, **/etc/resolv.conf** will be changed[EB/OL]. [2026-03-25]. <https://bugs.freebsd.org/bugzilla/show_bug.cgi?id=262290>. This bug report records the problem of the local_unbound service causing changes to resolv.conf). Unless you clearly understand its purpose.

| Option | Description |
| ------ | ----------- |
| `sshd` | Enables the SSH remote-access service |
| `ntpd` | Enables the NTP Network Time Protocol daemon for automatic clock synchronization |
| `ntpd_sync_on_start` | Synchronizes the time immediately at system boot |
| `local_unbound` | Enables the local Unbound DNS caching forwarder resolver. Note: after enabling it, DNS must be configured manually, otherwise the network may not work properly. Not recommended for users who do not fully understand its function |
| `powerd` | Enables the power-management daemon, dynamically adjusting CPU frequency to save energy |
| `moused` | Enables mouse support in the text console (tty) |
| `dumpdev` | Enables the kernel crash-dump function for system debugging |

> **Note**
>
> In FreeBSD 14, the service list is displayed in a different order: `local_unbound` is first, followed by `sshd`, `moused`, `ntpd`, `ntpd_sync_on_start`, `powerd`, and `dumpdev`.

## Security Hardening

After the boot-service settings are complete, configure the system security-hardening options to enhance system security.

![Security Hardening Options](../.gitbook/assets/security-hardening.png)

`Please select the system security-hardening scheme`

Here are the system security-hardening options; enable them according to actual needs.

> **Tip**
>
> In installations of FreeBSD 14 and earlier, this step shows a `disable_sendmail` option, which is recommended to select. If this service is not disabled, each boot may be delayed by several minutes, and the service is mainly used for sending mail, which ordinary users do not need.

| Option | Description |
| ------ | ----------- |
| `0 hide_uids` | Hides processes owned by other users |
| `1 hide_gids` | Hides processes owned by other groups |
| `2 hide_jail` | Hides processes inside jails |
| `3 read_msgbuf` | Prevents unprivileged users from reading the kernel message buffer (usually accessed through the `dmesg` command) |
| `4 proc_debug` | Disables process-debugging functions for unprivileged users |
| `5 random_pid` | Enables process PID randomization |
| `6 clear_tmp` | Automatically cleans the **/tmp** directory at system boot |
| `7 disable_syslogd` | Disables syslogd's network socket (that is, disables remote log reception) |
| `8 secure_console` | Enables console security protection (single-user mode also requires the root password) |
| `9 disable_ddtrace` | Disables DTrace's destructive operation mode |

## Installing Firmware

After the security-hardening settings are complete, install hardware firmware.

![No Firmware to Install in a Virtual Machine](../.gitbook/assets/vm-no-firmware.png)

Automatically detects and installs the required hardware firmware.

(This figure is a screenshot of the virtual-machine installation interface.)

![A Physical Machine May Have Some Firmware to Install](../.gitbook/assets/physical-machine-firmware.png)

**(This figure is a screenshot of the physical-machine installation interface obtained with a capture card.)**

> **Warning**
>
> It is recommended to uncheck all items at this step, that is, not to install any firmware. Online installation may fail or take too long because of network problems, and this step does not affect the system's basic boot and core functions. After canceling firmware installation, hardware such as wireless network cards and GPUs will not work properly on the system's first boot; after the installation is complete and the network is connected, install the firmware through the `fwget` command;
>
> In FreeBSD 14 physical-machine installations, this step may display a list of firmware to install (such as graphics-card firmware); likewise uncheck them, and use the `fwget` command after the installation is complete.

### Appendix: Video Tutorials

The following videos demonstrate the installation of FreeBSD 14.2; the FreeBSD 15.0 installation flow is highly similar and can be used for reference. The validity of the video links is subject to the access date:

- Bilibili. FreeBSD 14.2 Basic Installation and Configuration Tutorial[EB/OL]. [2026-03-25]. <https://www.bilibili.com/video/BV1STExzEEhh> (physical machine)
- Bilibili. 002-VMware17 Installing FreeBSD 14.2[EB/OL]. [2026-03-25]. <https://www.bilibili.com/video/BV1gji2YLEoC> (virtual machine)

## Creating a Regular User

After firmware installation is complete, create a regular user account.

![Adding a User](../.gitbook/assets/add-user.png)

`Would you like to add users to the installed system now?`

If you need to create one, press **Enter** to choose `Yes`; if you do not need to create a regular user (using only root), use the **arrow keys** to choose `No`.

> **Note**
>
> The vast majority of graphical display managers forbid the root user from logging in directly by default. Therefore, without additional configuration (see other chapters), the root account may not be able to log in to the desktop environment by default.

![Filling In the User Information](../.gitbook/assets/user-info-15.png)

> **Warning**
>
> If you create a regular user, be sure to add them to both the `wheel` group (for `su` privilege escalation) and the `video` group (for graphics acceleration). Adding only the `wheel` group may prevent the GPU from being called properly.

```sh
FreeBSD Installer # FreeBSD installer
========================
Add Users # add users

Username: ykla # enter the username. Only lowercase letters (non-Latin characters are not supported) or digits may be used, and it cannot start with a hyphen. Maximum length 16 characters (for historical reasons).
Full name: # enter the user's full name ①. May be left blank. Cannot contain an English colon :.
Uid (Leave empty for default):  # the user UID; leave blank to use the default value. Manual setting must be less than 32000 (historical reason: for compatibility with early protocols such as NFS that still use 16-bit UIDs; a UID beyond this range may cause identity-mapping anomalies. Modern NFSv4 no longer uses numeric UIDs, but for backward compatibility it is recommended to follow this limit).
Login group [ykla]: # the user's primary group
Login group is ykla. Invite ykla into other groups? []: wheel video operator # invite the user to join other groups, separated by spaces. In 16.0, the audio group is also needed for audio support
Login class [default]: # the user class
Shell (sh csh tcsh nologin) [sh]: # the user's default shell; the default is sh
Home directory [/home/ykla]: # the user's home-directory path; regular users are under /home by default
Home directory permissions (Leave empty for default): # the user home-directory permissions; leave blank to use the default value
Enable ZFS encryption? (yes/no) [no]: # whether to enable ZFS encryption (new in 14.1)
Use password-based authentication? [yes]:  # whether to enable password authentication
Use an empty password? (yes/no) [no]:  # whether to use an empty password, that is, a blank password
Use a random password? (yes/no) [no]:  # whether to use a random password. Setting yes will generate a random string and echo it to standard output. ②
Enter password:  # enter the password; nothing is echoed while entering the password (no **** mask is shown)
Enter password again:  # enter the password again to confirm, likewise with no echo
Lock out the account after creation? [no]: #  whether to lock the account (disable it) immediately after creation
Username    : ykla # the username set
Password    : ***** # the user password set
Full Name   : # the full name set
Uid         : 1001 # the user UID set
ZFS dataset : zroot/home/ykla # the ZFS dataset corresponding to the home directory (introduced in 14.1)
Class       :  # the user class set
Groups      : ykla wheel video # the user groups
Home        : /home/ykla # the user home-directory path set
Home Mode   :  # the user home-directory permissions set
Shell       : /bin/sh # the user's default shell set
Locked      : no # whether the user is locked (disabled)
OK? (yes/no) [yes]: #  confirm whether the above settings are correct
adduser: INFO: Successfully added (ykla) to the user database. # user ykla has been successfully added to the database
Add another user? (yes/no) [no]: # whether to continue adding other users
```

- ① If the user's full name is empty (that is, not set), as legacy behavior of the GECOS field of early UNIX systems, the system assigns a default value `User &`. The related code is in the `static struct passwd fakeuser` structure of FreeBSD Project. freebsd-src/usr.sbin/pw/pw_user.c[EB/OL]. [2026-03-25]. <https://github.com/freebsd/freebsd-src/blob/main/usr.sbin/pw/pw_user.c>.

- ② If you choose to use a random password, a line is displayed before the final confirmation information: `adduser: INFO: Password for (ykla) is: D1MnujkWMv/m`, in which `D1MnujkWMv/m` is the generated random password.

The remaining parameters can usually be kept at their defaults. Since FreeBSD 14, the default shell for the root user has been changed to **/bin/sh** (previously **/bin/csh**).

Finally, you are asked `Add another user? (yes/no) [no]`; press **Enter** to end the user-addition flow; enter `yes` and press **Enter** to continue adding a second user.

### References

- FreeBSD Project. man adduser(8)[EB/OL]. [2026-03-25]. <https://man.freebsd.org/cgi/man.cgi?query=adduser&sektion=8>. This manual page explains how to use the FreeBSD user-addition command.

## Completing the Installation

After the regular user is created, complete the installation flow.

![Completing the Installation](../.gitbook/assets/install-complete-15.png)

`Your FreeBSD system setup is almost complete. You may now go back and modify the earlier configuration options. After this menu, you can also enter a Shell to make more complex adjustments.`

Press **Enter** to choose `Finish` to complete the installation.

| Configuration option | Function description |
| -------------------- | -------------------- |
| `Finish` | Applies all configurations and exits the installer |
| `Add User` | Adds a system user |
| `Root Password` | Resets the root password |
| `Hostname` | Changes the system hostname |
| `Network` | Reconfigures the network |
| `Services` | Adjusts the services that run at system boot |
| `System Hardening` | Modifies the security-hardening scheme |
| `Time Zone` | Resets the time zone |
| `Firmware` | Installs firmware (requires network) |
| `Handbook` | Installs the FreeBSD Handbook (requires network) |

![Whether to Enter the Shell](../.gitbook/assets/enter-shell-15.png)

`The installation is now complete. Before exiting the installer, would you like to open a Shell in the new system to make final manual adjustments?`

Press **Enter** to choose `No` to complete the installation directly (or choose `Yes` to enter the shell).

![Confirming the Reboot](../.gitbook/assets/confirm-reboot.png)

`FreeBSD installation is complete! Would you like to reboot into the newly installed system now?`

Press **Enter** to confirm the reboot.

## Welcome to the FreeBSD World

After the installation is complete and the system reboots, enter the new FreeBSD system:

![System Boot](../.gitbook/assets/system-boot-15.png)

After the system has fully booted:

> **Tip**
>
> The FreeBSD base system does not include a graphical interface by default (Xorg is not installed), so after booting you enter the text-console interface (TTY).

![Login Screen](../.gitbook/assets/login-screen-15.png)

Enter the username `root` and the root password set during installation to log in to the system.

> **Tip**
>
> When entering the password, it is not displayed on the screen, with no `****` mask or similar prompt; after entering, simply press Enter to log in.

![Login Successful](../.gitbook/assets/login-success-15.png)
