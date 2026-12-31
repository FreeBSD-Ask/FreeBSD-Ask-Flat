# 5.1 Preparing for Installation

Before deploying a FreeBSD system, you need to complete the preliminary work of assessing hardware compatibility and preparing and creating installation media.

## Hardware Compatibility

The following lists the minimum hardware configuration for the amd64 architecture and how to check hardware compatibility.

### Minimum Hardware Requirements

amd64 (also called x86-64) is the 64-bit extension of the x86 architecture, widely used in modern personal computers and servers. The minimum hardware requirements for the 15.0-RELEASE version, measured in a virtual-machine environment, are as follows:

| Category | Scenario/Mode | Minimum requirement |
| -------- | ------------- | ------------------- |
| Disk | Base system only | About 550 MB |
| Disk | KDE desktop environment installed (after installation via pkg) | About 15 GB |
| Memory | UEFI mode | 256 MB |
| Memory | BIOS mode | 96 MB |
| Memory | ZFS file system (minimum) | 2 GB |

However, the above are the theoretical minimums for starting the installer; to ensure basic system usability, the actual memory capacity should be no less than 256 MB.

If you want to use ZFS as the file system, the OpenZFS project officially recommends that the device have at least 2 GB of memory (8 GB or more is recommended for the best performance); below this value, you may need to manually tune ZFS parameters.

### Measured Hardware Compatibility

The following table lists the measured support status of some hardware:

| Hardware category | Series | Tested model | Notes |
| ----------------- | ------ | ------------ | ----- |
| CPU | Intel Alder Lake (including hybrid and pure E-core architectures) | i7-1260P, N100 | Boots and runs normally, but the scheduling mechanism is not yet complete and Turbo Boost is limited. The i7-1260P is a hybrid architecture (P-core + E-core), while the N100 is a pure E-core architecture (4 Gracemont cores) |
| NVMe SSD | M.2 interface | Crucial P310, Intel 600P, Fanxiang S530Q, S500Pro, S542PRO | Works normally |
| Wireless network card | Intel AX series | AX200 | Wi-Fi 5 throughput is comparable to Windows 11 IoT Enterprise 24H2 (measured with iperf2) |
| Wired network card | Realtek 2.5 G | RTL8125B | Requires an additional driver, see the appendix to this book |
| Wired network card | Intel 2.5 G | i226-V | Works normally |
| Graphics card | Intel and AMD integrated/discrete graphics of the past decade | Intel Iris® Xe Graphics, Intel HD Graphics 4000 | The degree of support depends on the progress of porting the DRM driver; the drm-kmod metaport automatically selects the appropriate driver according to the system version: on FreeBSD 14.x it installs drm-61-kmod (based on Linux 6.1), on FreeBSD 15.0-RELEASE and newer it installs drm-66-kmod (based on Linux 6.6), and on newer FreeBSD 15-STABLE it installs drm-612-kmod (based on Linux 6.12). Users can also manually install drm-latest-kmod (tracking the latest Linux DRM development version, based on Linux 6.12, for newer FreeBSD 15 and FreeBSD 16). |
| NVIDIA graphics card | Graphics cards of the past decade and more | GTX 850M | Supported by NVIDIA's official graphics driver |

> **Note**
>
> FreeBSD supports Secure Boot, but the user must manually configure keys and sign the boot components; it is not yet usable out of the box. Before installing FreeBSD, it is recommended to disable Secure Boot. FreeBSD also does not support Fake RAID (pseudo-RAID); the controller mode must be changed to AHCI.
>
> Fake RAID is a software RAID function provided by the motherboard BIOS/firmware; it depends on operating-system driver support and is not true hardware RAID. AHCI (Advanced Host Controller Interface) is the standard operating mode of SATA controllers, providing native advanced features for SATA devices.
>
> How to do it: enter the BIOS/UEFI setup screen, find the storage-controller related option, change the mode from RAID to AHCI, then save and reboot. The exact menu location varies by motherboard model; see the motherboard manual.

#### References

- FreeBSD Project. drm-kmod: drm driver for FreeBSD[EB/OL]. [2026-06-05]. <https://github.com/freebsd/drm-kmod>. This repository provides updates to the FreeBSD graphics-driver kernel modules, tracking the progress of porting the Linux DRM driver.
- FreeBSD Project. SecureBoot[EB/OL]. [2026-03-25]. <https://wiki.freebsd.org/SecureBoot>. This page provides status information about FreeBSD Secure Boot.

### Checking Compatibility for Specific Hardware

In addition to the measured hardware above, the support status of more hardware can be found in the following external resources.

[bsd-hardware.info. Hardware for BSD](https://bsd-hardware.info/?view=search) This platform provides a BSD-system hardware-compatibility database that can be used to check device support.

![Hardware Support Query](../.gitbook/assets/hardware-support-query-1.png)

![Hardware Support Query](../.gitbook/assets/hardware-support-query-2.png)

> **Note**
>
> Because this website can also make mistakes (for example, misidentifying LPDDR5 as LPDDR4), actual testing is recommended.

## Downloading the FreeBSD Image

Once you understand the hardware support, start downloading the FreeBSD image. First visit the FreeBSD project's official website: <https://www.freebsd.org/>.

![FreeBSD Project Official Website](../.gitbook/assets/freebsd-official-site.png)

Click the `amd64` link (red text on a yellow background), and the page jumps to the download page:

> **Tip**
>
> As time passes, the 15.0-RELEASE version may no longer be available when the reader downloads. In that case, just choose `FreeBSD-X.Y-RELEASE` at the top of the list (that version is recommended for production environments). Here `X.Y` should be a version number greater than `15.0`, such as `15.1`, `16.0`, and so on.

![FreeBSD Mirror](../.gitbook/assets/freebsd-mirror-list.png)

```sh
File Name                                          File Size      Date
Parent directory/                                  -              -
CHECKSUM.SHA256-FreeBSD-15.0-RELEASE-amd64	1171	2025-Nov-28 09:05
CHECKSUM.SHA512-FreeBSD-15.0-RELEASE-amd64	1811	2025-Nov-28 09:04
FreeBSD-15.0-RELEASE-amd64-bootonly.iso	556255232	2025-Nov-28 05:15
FreeBSD-15.0-RELEASE-amd64-bootonly.iso.xz	121307196	2025-Nov-28 05:15
FreeBSD-15.0-RELEASE-amd64-disc1.iso	1359900672	2025-Nov-28 05:18
FreeBSD-15.0-RELEASE-amd64-disc1.iso.xz	905854552	2025-Nov-28 05:18
FreeBSD-15.0-RELEASE-amd64-dvd1.iso	4405243904	2025-Nov-28 06:23
FreeBSD-15.0-RELEASE-amd64-dvd1.iso.xz	3532521960	2025-Nov-28 06:23
FreeBSD-15.0-RELEASE-amd64-memstick.img	1560400384	2025-Nov-28 05:20
FreeBSD-15.0-RELEASE-amd64-memstick.img.xz	905654292	2025-Nov-28 05:20
FreeBSD-15.0-RELEASE-amd64-mini-memstick.img	689295872	2025-Nov-28 05:17
FreeBSD-15.0-RELEASE-amd64-mini-memstick.img.xz	119782720	2025-Nov-28 05:17
```

In the above list: the first line is the file name, file size, and file build date (not the release date) respectively, and the second line returns to the parent directory.

| First column | Description |
| ------------ | ----------- |
| CHECKSUM.SHA256-FreeBSD-15.0-RELEASE-amd64 | The SHA-256 checksums of all images on this page |
| CHECKSUM.SHA512-FreeBSD-15.0-RELEASE-amd64 | The SHA-512 checksums of all images on this page |
| FreeBSD-15.0-RELEASE-amd64-bootonly.iso | Network-install image; requires a network connection during installation |
| FreeBSD-15.0-RELEASE-amd64-bootonly.iso.xz | Compressed network-install image; requires a network connection during installation |
| FreeBSD-15.0-RELEASE-amd64-disc1.iso | Standard install image |
| FreeBSD-15.0-RELEASE-amd64-disc1.iso.xz | Compressed standard install image |
| FreeBSD-15.0-RELEASE-amd64-dvd1.iso | DVD image, containing more packages (pkg) than the standard install image |
| FreeBSD-15.0-RELEASE-amd64-dvd1.iso.xz | Compressed DVD image, containing more packages (pkg) than the standard install image |
| FreeBSD-15.0-RELEASE-amd64-memstick.img | Image for USB drives (can be used to create a bootable USB drive with Rufus) |
| FreeBSD-15.0-RELEASE-amd64-memstick.img.xz | Compressed image for USB drives (no decompression needed; can be used to create a bootable USB drive with Rufus) |
| FreeBSD-15.0-RELEASE-amd64-mini-memstick.img | Network-install image for USB drives; requires a network connection during installation |
| FreeBSD-15.0-RELEASE-amd64-mini-memstick.img.xz | Compressed network-install image for USB drives; requires a network connection during installation |

- **.xz** is a high-compression-ratio file compression format, often used to reduce the size of software release packages.
- **SHA-256** and **SHA-512** are cryptographic hash functions, used to generate a unique fingerprint of a file, and a checksum is the fixed-length string computed by these functions, used to verify file integrity.

> **Tip**
>
> Network transmission may produce errors, causing the downloaded file to differ from the original image. Therefore, the **checksum** is needed to verify that the obtained file is exactly identical to the officially released image. Windows 10 and 11 come with the command-line tool CertUtil, which can be used to compute checksums without installing additional software.

It should be noted that the DVD image contains only some of the offline packages, not all of them; the specific list can be found in the source-code file **release/scripts/pkg-stage.sh**, which defines the list of preinstalled packages included in the DVD image.

None of FreeBSD's installation media provide a graphical interface by default; it must be installed and configured separately after the system is installed. Although the DVD image contains more packages, because graphical interfaces have complex dependencies and the package versions on the DVD may be older, you may still encounter dependency conflicts or version mismatches when installing one, so the DVD image is not recommended.

## Development Versions and Non-amd64 Architectures

Both STABLE and CURRENT are development branches and are not suitable for production environments; production environments should use RELEASE.

To use a development branch, or to download the image for a non-amd64 architecture, select “other” on the homepage.

![Download FreeBSD](../.gitbook/assets/download-freebsd.png)

> **Warning**
>
> Users of development versions should have the time and willingness to browse development activity and the mailing lists and the issue-tracking system. Users are also required to have some ability to explore and practice. Otherwise, use a RELEASE version.

| Installer | VM | SD Card | Documentation |
| --------- | -- | ------- | ------------- |
| Installation image | Virtual-machine preinstalled image | Memory-card image | Documentation |
| For conventional installation | For cloud platforms and virtual machines | For single-board computers/embedded devices | Release notes and other documentation |

> **Tip**
>
> If you are unsure which image to choose, choose `Installer` (standard personal computer, except Apple).

> **Tip**
>
> If you are unclear about the differences among `amd64`, `aarch64`, `riscv64`, and other architectures, choose `amd64` (for most standard personal computers, except Apple computers).

Once the main type of installation image is selected, the specific download list will be displayed.

| Version type | Deployment environment | Download address |
| ------------ | ---------------------- | ---------------- |
| RELEASE official version | Virtual machine | <https://download.freebsd.org/releases/amd64/amd64/ISO-IMAGES/15.0/FreeBSD-15.0-RELEASE-amd64-disc1.iso> |
| RELEASE official version | Physical machine | <https://download.freebsd.org/releases/amd64/amd64/ISO-IMAGES/15.0/FreeBSD-15.0-RELEASE-amd64-memstick.img> |
| CURRENT development version (professional users only) | Virtual machine | <https://download.freebsd.org/snapshots/amd64/amd64/ISO-IMAGES/16.0/> |
| CURRENT development version (professional users only) | Physical machine | File names ending in `-amd64-memstick.img` or `-amd64-memstick.img.xz` |

Because versions change over time, the actual situation may have changed; please check for yourself and choose an appropriate RELEASE version for the production environment.

### References

- FreeBSD Project. freebsd-src/UPDATING[EB/OL]. [2026-03-25]. <https://github.com/freebsd/freebsd-src/blob/main/UPDATING>. This file records major system-update changes.
- FreeBSD Project. freebsd-src/RELNOTES[EB/OL]. [2026-03-25]. <https://github.com/freebsd/freebsd-src/blob/main/RELNOTES>. This file provides the release notes and new-feature documentation.
- Dell Technologies. How to Determine the SHA-256 Hash of a File for Security Applications[EB/OL]. [2026-03-25]. <https://www.dell.com/support/kbdoc/zh-cn/000130826/%E5%A6%82%E4%BD%95%E7%A1%AE%E5%AE%9A%E7%94%A8%E4%BA%8E%E5%AE%89%E5%85%A8%E5%BA%94%E7%94%A8%E7%A8%8B%E5%BA%8F%E7%9A%84%E6%96%87%E4%BB%B6-sha-256-%E5%93%88%E5%B8%8C>. This document introduces how to compute a file's SHA-256 hash under Windows. Readers may refer to it.

## Burning the FreeBSD Image

After downloading the FreeBSD image, you need to burn it to a USB drive before installation.

### Recommended Image Format

When creating a USB installation medium, it is recommended to use images in the `-img` or `-img.xz` format. The `.iso` image uses hybrid boot mode, which supports booting from both an optical drive and a USB drive, but it may not fully conform to the UEFI specification, and writing it directly to a USB drive may cause boot errors. See FreeBSD Project. FreeBSD -.iso files not support written to USB drive[EB/OL]. [2026-03-25]. <https://bugs.freebsd.org/bugzilla/show_bug.cgi?id=236786>. This bug report records the compatibility problem of writing ISO images directly to USB devices. Readers are advised to prefer images ending in `iso` when installing from optical media, virtual machines, or cloud platforms; for physical-machine USB installation, prefer `img` images.

However, there are exceptions. Some hosts' UEFI firmware supports booting from a USB drive burned with a `.iso` image (for example, some older Hasee computers), but not all hosts support this method (for example, some Xiaomi computers may fail to boot).

Because device types vary, even if a test passes on one host, FreeBSD's two ISO images may still have compatibility problems. If you encounter boot problems, first try burning the `img` image with Rufus.

### Rufus Burning Method on the Windows Platform

Different operating-system platforms have different recommended image-burning tools.

On the Windows platform, **Rufus** is recommended first; on Linux/FreeBSD, you can burn the image directly with the `dd` command: `dd if=FreeBSD-*.img of=/dev/daX bs=1M status=progress` (where **/dev/daX** is the target USB device; adjust according to the actual device name; `status=progress` shows transfer progress).

The Rufus download address is <https://rufus.ie/zh>; this tool is an open-source USB boot-drive creation tool for the Windows platform.

When burning an image with Rufus, there is no need to decompress the file; just select the `-img.xz` to create the boot drive.

![Rufus](../.gitbook/assets/rufus-tool.png)

Although the image file's checksum is actually correct, win32diskimager has defects when handling some image formats and sometimes incorrectly reports a checksum failure. In addition, win32diskimager has not been updated for more than 9 years since the 1.0.0 release in March 2017; its executable is not code-signed, does not support compressed image formats (such as `.img.xz`), and is less compatible with modern UEFI environments than Rufus and balenaEtcher. Ventoy's boot-loading mechanism is not fully compatible with FreeBSD images and may cause boot failure. **Neither is recommended.**

**Readers should use Rufus first; if Rufus is unavailable, balenaEtcher can be used as an alternative.** balenaEtcher is a cross-platform (Windows/macOS/Linux) open-source image-burning tool that supports burning compressed images directly (such as `.img.xz`, without decompression), automatically verifies data integrity after writing, and is still actively maintained. The balenaEtcher download address is <https://etcher.balena.io/>.

> **Thinking Question**
>
> > Sometimes taking a detour is necessary; life is a forest, and people will eventually get lost again and meet briefly. As the saying goes, “What the heart keeps thinking of will surely echo back.” Yet people are soberly aware that there is no “surely echo back,” only “a beginning with no ending” or “a fleeting pursuit.” No one promises an echo; this is merely a philosophical consolation that lets people “reconcile” with this reality.
>>
>> The full explanation of “what the heart keeps thinking of will surely echo back” is not by Li Shutong but comes from a contemporary work, *A Life Reading of Li Shutong's “Wanqing Ji”* (WANG Shaonong. A Life Reading of Li Shutong's “Wanqing Ji”[M]. Beijing: Xianzhuang Book Company, 2008.). The first half, “what the heart keeps thinking of,” is also not Li Shutong's original work but appears to quote the Southern Song Wang Longshu's *Longshu Pure Land Writings, Volume Four*: “盖欲念念不忘也。如此久久念心成熟。” In the Qing Yu Xingmin's recompiled *Complete Book of the Pure Land*, the “Pure Land Faith” section has a similar description: “The Pure Land Guide says: if one wishes to end birth and death and cultivate pure karma, one should generate ten kinds of faith, keep them in mind without forgetting, and surely be born in the Pure Land,” which in turn indexes to the *Compendium of the Pure Land Guide* and actually loops back to the *Sutra of the Four Noble Truths*, which says: “亦观持宿命，亦从得道行，念世间行不可悔，摄、止、度世、无为、寂然、止见、一德、无所著、如解脱意观念想念，从念念、念不忘、少言、念不离，是名为直正念，是名为道德谛。” (The archaic Chinese passages above are retained verbatim, because the argument turns on their exact wording.)
>>
>> Because this is Chinese Buddhism and is historically recorded as An Shigao's translation contribution, its original form needs to be examined. Checking the *Sutra of the Four Noble Truths*, it actually corresponds to the *Sutra of the Analysis of the Noble Truths* in the Middle Āgama, that is, to the *Sutta 141: The Analysis of the Truths* of the Majjhima Nikāya of the Pali Canon (DUAN Qing, FAN Jingjing, et al., trans. Chinese Translation of the Pali Canon · Sutta Piṭaka · Majjhima Nikāya[M]. Shanghai: Zhongxi Book Company, 2022: 963-965.). It reads: “Friends, what is right mindfulness? Here a bhikkhu dwells contemplating the body in the body, ardent, clearly comprehending, mindful, having removed covetousness and displeasure in regard to the world; he dwells contemplating feelings in feelings (…), mind in mind (…), phenomena in phenomena, ardent, clearly comprehending, mindful, having removed covetousness and displeasure in regard to the world. This is called right mindfulness.” It can be clearly seen that “what the heart keeps thinking of” actually corresponds to “mindful” (Pali sati), which in the literature is often translated as “念” or “right mindfulness.”
>>
>> In fact, in any early human religious activity, the ideas conveyed were the most appropriate moral thought and ethical behavior of the time, and also the simplest and clearest; any overly complex theory could never have been transmitted for thousands of years. Therefore, it is necessary to doubt the reasonableness of this “what the heart keeps thinking of” formulation. Academic views differ considerably on this, but it is irrefutable that in the earliest development of Buddhism, no theory beyond the knowledge structure, moral ethics, and cognitive ability of the believers of the time could have been universally accepted. Therefore, without examining any text, the more experience-based understanding is often the closest to reasonableness. “What the heart keeps thinking of” is essentially close to the statement “a chef must be able to cook, and water must flow downhill,” that is, X is X. It can be seen that “what the heart keeps thinking of” resonates deeply with contemporary Continental philosophy: not to return things to themselves, but to recognize that sometimes things are just themselves. “The great sound is rarely heard.” “All genuine history is contemporary history” (Croce B. Theory and History of Historiography[M]. Translated by TIAN Shigang. Beijing: China Social Sciences Press, 2018), but whether it is Xuanzang's short-lived “Consciousness-Only School of Dharmalakṣaṇa” or the original meaning of “what the heart keeps thinking of,” both reveal a profound fact: “all genuine history is ancient history.” “Whoever tries to interpret history is tampering with history. Discussing true and false is nothing but fighting for one's own discursive power.” Historiography is a hermeneutics. The literary presentation of Buddhist sutras and Daoist scriptures remains the absolute mainstream, and there is no definitive edition; meanwhile, the Christian Three-Self Patriotic Movement even published an official *Pinyin Bible*. But in the past, and even today in Catholicism, conservatism is the norm. The balance between formal refinement and modernization and inner theoretical transformation is the pain point of most theoretical development. Do later generations' classic expositions of predecessors form layer upon layer of obscuration, or do they refine them to keep pace with the times? Of the opinions that people today see and hold, how much is the appearance of the original author? Later generations often expound their own views through annotating classics, and even write books under false names.
>>
>> “What the heart keeps thinking of” happens to point out a truth: “no echo is the norm.” This is not stubborn persistence and repetition, but the understanding that, as countless people have mentioned, a person is originally with nothing, and the only important thing is life or death. “What the heart keeps thinking of” is not clinging to remembrance, but discovering that whatever one perceives, that is what it is. Rather than saying that a person is choosing all their life, it is better to say that a person is waiting all their life, waiting for the echo.
>
>
> How do you understand the relationship between “what the heart keeps thinking of” and “surely echo back”?
>
> If everything is temporary and fleeting, then will there one day be a moment when the universe itself happens not to exist either?

## Appendix: Ethernet Cards Compatible with FreeBSD

FreeBSD supports a wide range of Ethernet cards well.

### Realtek (Crab Cards)

The Realtek RTL8125 is a common 2.5 G Ethernet card. In the consumer market, most common 2.5 G network cards use this chip model. Before installing FreeBSD, you can check the hardware identifier in Windows Device Manager to confirm whether the network card model is RTL8125.

![Realtek RTL8125 2.5 G](../.gitbook/assets/realtek-rtl8125.png)

> **Tip**
>
> The RTL8125 has no driver by default under FreeBSD and must be installed manually. The simplest method is to temporarily get online through USB network sharing on a phone; see other parts of this book for the specific method. After installing the network-card driver, the system must be rebooted.

#### How to Install the Realtek Ethernet Card Driver

After confirming that the network-card model is in the supported list, install the driver according to the following steps.

- Install with pkg:

```sh
# pkg install realtek-re-kmod
```

- Install with Ports:

```sh
# cd /usr/ports/net/realtek-re-kmod/
# make install clean
```

When compiling and installing, make sure the source code is present in the **/usr/src** directory.

```sh
/usr/
├── ports/
│   └── net/
│       └── realtek-re-kmod/  # Realtek network-card driver Ports directory
└── src/                      # System source-code directory (needed when compiling the driver)
```

> **Tip**
>
> If the Realtek network card still has problems such as connection drops or intermittent connectivity, try using the Port **net/realtek-re-kmod198** instead of **realtek-re-kmod**.

Related file structure:

```sh
/boot/
├── loader.conf        # System boot-loader configuration file
└── modules/
    └── if_re.ko       # re network-card driver kernel module
```

Edit the **/boot/loader.conf** file and write the following two lines:

```ini
if_re_load="YES"                        # set the re network-card driver module to load automatically at boot
if_re_name="/boot/modules/if_re.ko"     # specify the full path of the re network-card driver module to override the kernel's built-in re(4) driver
```

Enough buffer space to receive jumbo frames is allocated by default. A jumbo frame is a frame larger than the standard Ethernet frame (1500 bytes), usually 9000 bytes. Jumbo frames can reduce network overhead and improve transmission efficiency, but may cause compatibility problems in some network environments. The relevant configuration parameters of the re network card are as follows:

| Parameter | Recommended value | Effect |
| --------- | ----------------- | ------ |
| `hw.re.max_rx_mbuf_sz` | `2048` | Shrinks the receive buffer, lowering memory requirements and avoiding driver hangs caused by memory fragmentation |
| `hw.re.s5wol` | `1` | Enables wake from S5 sleep |
| `hw.re.s0_magic_packet` | `1` | Enables magic-packet wake (Wake-on-LAN) |

The configuration method is to use `sysrc` to write the parameters into **/boot/loader.conf**, for example:

```sh
# sysrc -f /boot/loader.conf hw.re.max_rx_mbuf_sz="2048"
# sysrc -f /boot/loader.conf hw.re.s5wol="1"
# sysrc -f /boot/loader.conf hw.re.s0_magic_packet="1"
```

After completing the above settings, the system must be rebooted for them to take effect.

References:

- FreshPorts. realtek-re-kmod: Kernel driver for Realtek PCIe Ethernet Controllers[EB/OL]. [2026-03-25]. <https://www.freshports.org/net/realtek-re-kmod>. The Realtek network-card driver page on FreshPorts, providing installation information and version updates.
- Bug 275882 - **net/realtek-re-kmod**: Problem with checksum offload since +199.00[EB/OL]. [2026-03-26]. <https://bugs.freebsd.org/bugzilla/show_bug.cgi?id=275882>.

### Intel Network Cards

Intel network cards are also a common type of network adapter, and FreeBSD supports them well.

#### 2.5 G

The Intel i225-V and i226-V 2.5 G network cards work by default, without additional configuration. Tested and working on the I226-V rev04 model, using the `igc` driver; the network card appears as `igc0`.

References:

- FreeBSD Project. igc: Intel Ethernet Controller I225 driver[EB/OL]. [2026-03-25]. <https://man.freebsd.org/cgi/man.cgi?query=igc&sektion=4>. The manual page, detailing how to use the Intel I225/I226 series network-card driver.

#### Gigabit, Fast Ethernet, and Other Ethernet Cards

> **Warning**
>
> The following content is theoretical and has not been practically tested. It is provided for reference only; if you can use it, please submit an [issue](https://github.com/FreeBSD-Ask/FreeBSD-Ask-Flat/issues) so this tag can be removed.

In addition to 2.5 G network cards, Intel has many other models of Ethernet cards. The i210 and i211 network cards are driven by the `igb` driver and usually can be used without additional configuration.

For the support list and more, see:

- FreeBSD Project. em, lem, igb: Intel(R) PRO/1000 Gigabit Ethernet adapter driver[EB/OL]. [2026-03-25]. <https://man.freebsd.org/cgi/man.cgi?query=em&sektion=4>. The manual page, including a description of the Intel PRO/1000 series gigabit network-card driver.

## Appendix: Recommended USB Network Cards

USB network cards are highly portable and convenient to use, suitable for temporary use or when a device has no built-in network card. The following introduces related recommendations for USB network cards.

> **Warning**
>
> Gigabit and 2.5 G network cards all had intermittent disconnection failures before 15.0-RELEASE. If there is a more stable recommendation, please submit a PR.
>
> For 2.5 G USB network cards, the only currently available models are the RTL8156 and RTL8156B.

| Type | Brand/Model | Chipset/Parameters | Notes |
| ---- | ----------- | ------------------ | ----- |
| USB Ethernet card | UGREEN USB Fast Ethernet Card CR110 | AX88772A 100M | / |
| USB Ethernet card | UGREEN USB Gigabit Ethernet Card CM209 | AX88179A 1000M | Connection drops before 15.0-RELEASE |
| Type-C Ethernet card | UGREEN Type-C to Fast Ethernet Card 30287 | AX88772A 100M | / |
| Type-C Ethernet card | UGREEN Type-C to Gigabit Ethernet Card CM199 | AX88179A 1000M | Connection drops before 15.0-RELEASE. Testing on a Raspberry Pi 5 shows that under 15.0-RELEASE the AX88179A and RTL8156B network cards can now run continuously and stably without connection drops, with the longest continuous run exceeding 72 hours |
| USB wireless network card | COMFAST CF-WU810N (discontinued) | RTL8188EUS 2.4 G 150 M | Driven by `rtwn` |
| USB wireless network card | COMFAST CF-912AC | RTL8812AU 2.4 G & 5 G 1200 M | Driven by `rtwn` |
| USB wireless network card | COMFAST CF-915AC | RTL8811AU 2.4 G & 5 G 600 M | Driven by `rtwn`; theoretically supported, not actually tested; for reference only — if it works for you, please submit an issue |
| USB wireless network card | UGREEN N300 M | RTL8192EU 2.4 G 300 M | Driven by `rtwn`; theoretically supported, not actually tested; for reference only — if it works for you, please submit an issue |
| USB wireless network card | UGREEN AC 1300 M-Dual Band | RTL8812AU 2.4 G & 5 G 1300 M | Driven by `rtwn`; theoretically supported, not actually tested; for reference only — if it works for you, please submit an issue |
| USB Ethernet card | UGREEN USB 2.5 G Network Card CM275 | RTL8156 2.5 G | Connection drops before 15.0-RELEASE |
| Type-C Ethernet card | UGREEN Type-C to 2.5 G Network Card | RTL8156 2.5 G | Connection drops before 15.0-RELEASE |

VendorID and ProductID are the two standard identifiers of USB/PCI devices; the driver uses these two IDs to identify and match hardware.

Hardware with the same chipset may be produced by different vendors and use different VendorIDs/ProductIDs.

If you buy a network card based only on the chipset information, FreeBSD may not support its `VendorID` and `ProductID`; for example, the DOREWIN brand.

In that case, you need to contact the driver developer to add the hardware information to the driver and recompile the kernel before it can be used.

Related bug reports:

- FreeBSD Bugzilla. Bug 166724 - if_re(4): watchdog timeout[EB/OL]. [2026-03-25]. <https://bugs.freebsd.org/bugzilla/show_bug.cgi?id=166724>. Records the historical bug report of the Realtek network-card driver watchdog timeout problem.
- FreeBSD Bugzilla. Bug 267514 - AXGE(4) ASIX AX88179A ue0: link state changed to DOWN[EB/OL]. [2026-03-25]. <https://bugs.freebsd.org/bugzilla/show_bug.cgi?id=267514>. Records the bug report of the unstable ASIX USB gigabit network-card connection.
- FreeBSD Project. if_re(4) -- Realtek PCI Ethernet driver[EB/OL]. [2026-04-17]. <https://man.freebsd.org/cgi/man.cgi?query=if_re&sektion=4>. The Realtek PCI Ethernet card driver manual page.
- FreeBSD Project. axge(4) -- ASIX USB Gigabit Ethernet driver[EB/OL]. [2026-04-17]. <https://man.freebsd.org/cgi/man.cgi?query=axge&sektion=4>. The ASIX USB gigabit network-card driver manual page.
- FreeBSD Project. rtwn(4) -- Realtek USB IEEE 802.11 wireless network driver[EB/OL]. [2026-04-17]. <https://man.freebsd.org/cgi/man.cgi?query=rtwn&sektion=4>. The Realtek USB wireless network-card driver manual page.
- FreeBSD Project. igb(4) -- Intel PRO/1000 Gigabit Ethernet adapter driver[EB/OL]. [2026-04-17]. <https://man.freebsd.org/cgi/man.cgi?query=igb&sektion=4>. The Intel PRO/1000 gigabit network-card driver manual page.
- FreeBSD Project. pciconf(8) -- PCI configuration utility[EB/OL]. [2026-04-17]. <https://man.freebsd.org/cgi/man.cgi?query=pciconf&sektion=8>. The PCI device configuration tool manual page.
- FreeBSD Project. usbconfig(8) -- USB configuration utility[EB/OL]. [2026-04-17]. <https://man.freebsd.org/cgi/man.cgi?query=usbconfig&sektion=8>. The USB device configuration tool manual page.

## Appendix: Sharing Hardware Data with the Database

If the reader wants to upload their own data to <https://bsd-hardware.info> and share it with the community, follow the operations in this section.

### Installing hw-probe

- Install hw-probe with pkg:

```sh
# pkg install hw-probe
```

- Or install hw-probe with Ports:

```sh
# cd /usr/ports/sysutils/hw-probe/
# make install clean
```

### Uploading Hardware Data

Executing the following command collects hardware information and uploads it to the hw-probe database:

```sh
# hw-probe -all -upload
Probe for hardware ... Ok
Reading logs ... Ok
Uploaded to DB, Thank you!

Probe URL: https://bsd-hardware.info/?probe=f64606c4b1
```

Visit the above link to view the device information. What is uploaded here is the configuration information of a Radxa x4.

For other operating systems, see linuxhw. hw-probe/INSTALL.BSD.md[EB/OL]. [2026-03-25]. <https://github.com/linuxhw/hw-probe/blob/master/INSTALL.BSD.md>; this document provides installation instructions for the hw-probe tool on BSD systems.

## Appendix: Image Resources

FreeBSD `-RELEASE` historical version download addresses:

| Version range | Download address |
| ------------- | ---------------- |
| 5.1-RELEASE to 9.2-RELEASE | <http://ftp-archive.freebsd.org/pub/FreeBSD-Archive/old-releases/amd64/ISO-IMAGES> |
| 9.3-RELEASE to the latest `-RELEASE` version | <http://ftp-archive.freebsd.org/pub/FreeBSD-Archive/old-releases/amd64/amd64/ISO-IMAGES/> |

FreeBSD image BitTorrent download address (unofficial; check the file checksum before use): <https://fosstorrents.com/distributions/freebsd/>
