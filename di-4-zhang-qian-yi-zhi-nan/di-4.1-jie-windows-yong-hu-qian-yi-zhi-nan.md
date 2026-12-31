# 4.1 Migration Guide for Windows Users

Migrating between operating systems involves multidimensional differences in concepts such as file systems, character encoding, line-ending conventions, and time-zone handling. Users migrating from Windows to FreeBSD first need to understand these differences in order to transition smoothly.

## File System Fundamentals

First, observe the following two images:

![Bamboo grove behind the house](../.gitbook/assets/filesystem-bamboo-2.jpg)

![Street trees at dusk](../.gitbook/assets/filesystem-bamboo-3.jpg)

The first image shows bamboo (Bambusoideae), and the second shows several street trees.

Aristotle believed that a seed can grow into a large tree because the seed contains a potential, which can grow into a tree when the environmental conditions are present (*Metaphysics* IX.7, 1049b). The difference between a person and an object is that a person has no fixed, unchanging potential—this matches the Confucian ideal of “the gentleman is not a vessel” (君子不器) and Sartre's “existence precedes essence.” From this point of view, understanding the similarities and differences between the UNIX directory and the Windows directory reveals the logic of operating-system design and implementation.

![File System Fundamentals](../.gitbook/assets/filesystem-bamboo.png)

The growth of bamboo is often used as a classic case in biology: many bamboo groves that look dense and thriving may actually have only one bamboo truly alive—they all grow from the same underground root system and look like many independent individuals, yet they are really one whole. Botany calls this phenomenon **clonal growth**, which is the origin of the saying “spring bamboo shoots after rain.” However far apart bamboo plants are, they rise and fall together. For this reason, the flowering of bamboo (Bambusoideae) often signals the death of a large bamboo grove.

This is the picture of the UNIX directory: all directories in the system rest on the root (root directory). The root (**/**) is the starting point of all directories, forming a **single-rooted directory hierarchy**. For example, **/home/ykla/nihao**, **/bin/sh**, and **/etc/fstab**, traced back to their origin, all start from the root directory. In other words, deleting **/** means deleting the entire system, and the directories on all devices will be deleted together.

![File System Fundamentals](../.gitbook/assets/windows-file-explorer.png)

Street trees are different: each grows independently. Even if two trees stand right next to each other, they remain independent individuals. Street trees are like Windows directories, each with its own drive letter—**C:\Program Files (x86)\Google\Update**, **D:\BaiduNetdiskDownload\工具列表**, **E:\123\app**: the `C`, `D`, and `E` drives are isolated from one another and do not interfere. Formatting the `D` drive does not affect the files stored on the `E` drive. Even if you format the `C` drive in PE (it may not show up as the `C` drive), the files on the `E` drive are unaffected.

Windows's “drive letters” are not fixed. In the PE environment, the `C` drive may appear as another drive letter (such as `X`); a running Windows can also assign drive letters arbitrarily.

Windows determines the correspondence between partitions and drive letters based on the GPT partition type UUID (such as the Windows data partition type UUID `EBD0A0A2-B9E5-4433-87C0-68B6B72699C7`, that is, the Microsoft Basic Data type, which applies to all Windows data partitions, not just the `C` drive) and the partition's unique GUID (the relevant configuration is written by the Windows Mount Manager to the registry **HKLM\SYSTEM\MountedDevices**), rather than relying on the drive letter itself.

To see the mapping of drive letters and volumes:

```powershell
PS C:\WINDOWS\system32> Get-ItemProperty -Path "HKLM:\SYSTEM\MountedDevices"


\DosDevices\C:                          : {68, 77, 73, 79...}   # C: drive-letter mapping entry, corresponding to a disk volume's binary identifier (Volume GUID/volume structure data)
#{6dc6b5e1-fff0-11f0-bf73-b0416f0b5119} : {68, 77, 73, 79...}   # Volume GUID (unique volume identifier), indicating a physical partition; on the right is the volume's internal binary data
\DosDevices\D:                          : {68, 77, 73, 79...}   # D: drive-letter mapping entry, corresponding to another disk volume's identifier data
PSPath
                 :
……(other output omitted)……
```

A drive letter is an abstract mapping and has no fixed physical meaning of its own. There is no hard-coded `C` drive identifier in the file system; this also explains why, in other operating systems (including Windows dual-boot environments), no `C` drive is visible. Only after the system actually boots can Windows determine which partition corresponds to the `C` drive and write it to the registry. The allocation of other drive letters is uncertain; it is common for the `D` drive to become the `E` drive, for example, a virtual optical drive may be loaded automatically at boot.

> **Thinking Question**
>
> Read *Windows Internals (7th Edition) (Volume 2)* (978-7-115-61974-7, People's Posts & Telecommunications Press) and other related literature, and answer the following: under the traditional BIOS + MBR boot, how does Windows identify the `C` drive?

### The Concept and Mechanism of Mounting

![How to Understand Mounting](../.gitbook/assets/mount-concept.png)

From a horticultural point of view, one usually cuts a section of a branch from tree A and grafts it onto tree B, wrapping and securing it in place; after it heals, the two become one—for example, a peach tree (UNIX) can bear peaches (the Windows `C` drive mounted).

This method is called “grafting.” Its essence is to mount the branch (file system) of tree A onto tree B (the graft point is the mount point, which in the end rests on the root directory **/**).

At the level of operating-system technology, mounting means attaching a file system to an existing directory (the mount point) in the system's directory tree. A file system can be seen as a tree structure rooted at **/**; a file system must be mounted to some directory in another file system. After file system B is mounted to directory A, B's root replaces A, and the directories contained in B appear; A's original files are temporarily hidden until B is unmounted from A.

The `mount` tool invokes the nmount(2) system call to map and graft a special device or remote node (rhost:path) onto the position of a node in the file-system tree. The system maintains a list of currently mounted file systems. If you call `mount` without any arguments, it prints this list.

> **Note**
>
> FreeBSD's `mount` derives from 4.4BSD and is largely compatible with Linux's `mount` in terms of option syntax, but FreeBSD uses the nmount(2) system call, not Linux's mount(2). FreeBSD's `mount` automatically invokes **/sbin/mount_type** programs according to the file-system type (such as `mount_nfs`, `mount_msdosfs`).

### The Concept and Mechanism of Unmounting

![How to Understand Unmounting](../.gitbook/assets/unmount-concept.png)

Readers familiar with horticulture should not be unfamiliar with the plant-propagation method of “cutting”:

Cut a new side branch of a tree, insert it into the soil, and tend it carefully. After a while, you get a young seedling.

This is the same principle as unmounting: detaching a file system (such as **/mnt/test**) from the complete root (**/**) means severing its association with the directory tree.

At the technical level, unmounting is the inverse of mounting; it separates a mounted file system from the system's directory tree. After file system B is unmounted from A, A's original files reappear.

### The fstab File

During the boot process, the system automatically mounts the file systems listed in the **/etc/fstab** file (except entries marked with the `noauto` option).

The format of an entry in this file is as follows:

```sh
Device       Mount point  File system      Options        Dump   fsck order
```

Explanation:

| Field | Description |
| ----- | ----------- |
| `Device` | An existing device name |
| `Mount point` | An existing directory, used to mount the file system |
| `File system` | The file-system type passed to mount(8) |
| `Options` | `rw` means read-write, `ro` means read-only; it can be followed by other options. A common option is `noauto`, meaning do not mount this file system at boot |
| `Dump` | Used by dump(8) to determine which file systems need backing up. The default value is `0` |
| `fsck order` | Determines which file systems fsck(8) should check after a reboot, and in what order. File systems to skip are set to `0`. The root file system should be checked first, set to `1`, and other file systems should be set to a value greater than `1`. If multiple file systems have the same `passno`, fsck(8) will try to check them in parallel |

Example: the **/etc/fstab** file under a standard ZFS installation.

```sh
# Device		Mountpoint	FStype	Options		Dump	Pass#
/dev/gpt/efiboot0		/boot/efi	msdosfs	rw		2	2	# EFI partition
/dev/nda0p2		none	swap	sw		0	0	# swap partition
```

> **Note**
>
> ZFS does not use the **/etc/fstab** file, so it is normal for no ZFS file system (**/**) to be present in that file.

Example: the **/etc/fstab** file under a standard UFS installation.

```sh
# Device	Mountpoint	FStype	Options	Dump	Pass#
/dev/nda0p2	/		ufs	rw	1	1	# root partition
/dev/nda0p1	/boot/efi		msdosfs	rw	2	2	# EFI partition
/dev/nda0p3	none		swap	sw	0	0	# swap partition
```

### References

- SARTRE J P. Philosophical Essays of Sartre[M]. Translated by PAN Peiqing. Hefei: Anhui Literature and Art Publishing House, 1998. ISBN: 7-5396-1632-6.
- HE Yan, commentary; XING Bing, subcommentary. The Analects with Commentaries and Subcommentaries[M]. Beijing: China Zhi Gong Publishing House, 2016. ISBN: 978-7-5145-0846-8.
- Microsoft. PARTITION_INFORMATION_GPT[EB/OL]. [2026-04-18]. <https://learn.microsoft.com/en-us/windows/win32/api/winioctl/ns-winioctl-partition_information_gpt>. The GPT partition type GUID definitions, in which the Microsoft Basic Data type is EBD0A0A2-B9E5-4433-87C0-68B6B72699C7.
- Microsoft. Supporting Mount Manager Requests in a Storage Class Driver[EB/OL]. [2026-04-18]. <https://learn.microsoft.com/en-us/windows-hardware/drivers/storage/supporting-mount-manager-requests-in-a-storage-class-driver>. The Windows Mount Manager persistently stores the mapping of drive letters and partitions in the registry **HKLM\SYSTEM\MountedDevices**.
- GBIF. Bambusoideae Luerss.[EB/OL]. [2026-04-18]. <https://www.gbif.org/species/113642445>. Many species in the bamboo subfamily have the gregarious flowering trait; they often die from resource exhaustion after flowering, and bamboos grow by clonal growth through an underground rhizome system, with individuals of the same clone sharing resources.
- Aristotle. Metaphysics[M]. Translated by W. D. Ross. Oxford: Clarendon Press, 1908. Book IX (Theta), Chapter 7, 1049b. Aristotle on potentiality and actuality: a seed can grow into a large tree because it conceals a potential.

## Differences in Filename Conventions

### Illegal Characters

Many filenames or paths that are legal in FreeBSD are illegal in Windows (that is, they contain illegal characters). This situation is fairly common when pulling a project with Git on Windows.

The following lists only a few typical cases:

- A file or folder name cannot contain an English colon `:`.

![Illegal Characters](../.gitbook/assets/windows-invalid-char-1.png)

- You cannot name a file or folder `con`.

![Illegal Characters](../.gitbook/assets/windows-invalid-char-2.png)

For more requirements, see: Microsoft. Naming Files, Paths, and Namespaces[EB/OL]. [2026-03-26]. <https://learn.microsoft.com/zh-cn/windows/win32/fileio/naming-a-file>.

> **Tip**
>
> You can use the Git tool on Windows to pull the [freebsd-doc](https://github.com/freebsd/freebsd-doc) project to verify compatibility issues. Related bug report: [The colon in the file name of the security report of the FreeBSD doc is not compatible with Microsoft Windows](https://bugs.freebsd.org/bugzilla/show_bug.cgi?id=267636)

### Case Sensitivity

A comparison of the case sensitivity of common file systems:

| Operating system/file system | Case behavior | Notes |
| ---------------------------- | ------------- | ----- |
| FreeBSD ZFS | Case-sensitive | Default |
| FreeBSD UFS | Case-sensitive | Default |
| macOS HFS+ | Insensitive by default | A case-sensitive variant can be chosen when formatting |
| macOS APFS | Insensitive by default | A case-sensitive variant can be chosen when formatting |
| Windows FAT32 | Insensitive | / |
| Windows NTFS | Case-preserving, insensitive by default | After Windows 10 version 1803, case sensitivity can be enabled per directory with `fsutil.exe file setCaseSensitiveInfo <path> enable`, and the case-sensitivity state of a directory can be queried with `fsutil.exe file queryCaseSensitiveInfo <path>`, mainly for WSL compatibility |

- Case-insensitive under Windows

![Case Sensitivity](../.gitbook/assets/windows-case-sensitive.png)

In Windows, `abc` and `ABC` are treated as the same file and cannot coexist.

> **Tip**
>
> A simple way to tell what type of web server a site is running: if both `https://example.com/path` and `https://example.com/PATH` are accessible and return the same content, the site may be running on a Windows operating system.

- Case-sensitive under FreeBSD

```sh
$ touch ABC    # creates the file ABC
$ touch abc    # creates the file abc
$ ls           # lists the contents of the current directory (case-sensitive in filenames)
abc    ABC
```

In FreeBSD, `abc` and `ABC` are two independent files and can coexist.

#### References

- Microsoft. Adjusting Case Sensitivity[EB/OL]. [2026-03-26]. <https://learn.microsoft.com/en-us/windows/wsl/case-sensitivity>. Windows file systems support setting case sensitivity per directory via attribute flags, providing cross-platform file-compatibility support.
- Microsoft. FAT32 File System[EB/OL]. [2026-04-18]. <https://learn.microsoft.com/en-us/previous-versions/aa364047(v=vs.85)>. FAT file-system volumes are case-insensitive.
- Apple. File system formats available in Disk Utility[EB/OL]. [2026-04-18]. <https://support.apple.com/guide/disk-utility/file-system-formats-dsku19ed921c/mac>. APFS and HFS+ are both case-insensitive by default, but a case-sensitive variant can be chosen when formatting.

## Differences in Line Endings

Carriage Return (CR) and Line Feed (LF) are different concepts; both originated in the era of the teleprinter (the real TTY).

| Concept | Full name | Effect |
| ------- | --------- | ------ |
| Carriage Return CR | Carriage Return | Moves the cursor to the beginning of the current line |
| Line Feed LF | Line Feed | Moves the cursor to the next line |

It can be seen that in the early days, the two were independent of each other; otherwise CRLF would “sink” the current line by one line.

The default text line ending in the Windows operating system is CRLF (that is, `\r\n`, 0x0D 0x0A, `^M$`), while UNIX defaults to LF (that is, `\n`, 0x0A, `$`), and Classic Mac OS uses `\r` (0x0D).

To this day, these two symbols are usually seen at the end of each line.

The two are incompatible with each other. Placing a file that uses Windows line endings on a UNIX system may cause a `^M` character to appear at the end of each line; some tools will then produce recognition errors, and for FreeBSD Port-related files, multiple lines may be recognized as a single line.

However, the two line endings can be converted into each other. In FreeBSD, you can use the Port **converters/dos2unix**, which contains two commands: `dos2unix` (Windows to UNIX line endings) and `unix2dos` (UNIX to Windows line endings). The basic usage is `dos2unix -n a.txt b.txt`; if you do not need to keep the source file, you can directly `dos2unix a.txt b.txt c.txt` (convert multiple files at once). You can use the command `file a.txt` to determine the line-ending type of a file:

- A plain text file with ordinary UNIX line endings

```sh
$ file a.txt  # view the file type
a.txt: Unicode text, UTF-8 text
```

- A text file with Windows line endings

```sh
$ file b.txt  # view the file type
b.txt: Unicode text, UTF-8 text, with very long lines (314), with CRLF line terminators
```

### References

- IETF. RFC 2046: Multipurpose Internet Mail Extensions (MIME) Part Two: Media Types[EB/OL]. [2026-04-18]. <https://datatracker.ietf.org/doc/html/rfc2046>. Specifies that the canonical line ending for the text type is CRLF (0x0D 0x0A).
- IETF. RFC 20: ASCII format for network interchange[EB/OL]. [2026-04-18]. <https://www.rfc-editor.org/rfc/rfc20.html>. The ASCII character-encoding standard, defining a 7-bit encoding of 128 characters, in which 0x41 is the uppercase letter A; the standard defines CR as 0x0D (control character 13) and LF as 0x0A (control character 10), both originating from the physical operations of the teleprinter era.
- Wasserburger E. dos2unix / unix2dos - Text file format converters[EB/OL]. [2026-04-18]. <https://dos2unix.sourceforge.io/>. The dos2unix and unix2dos command-line tools, used to convert between CRLF (Windows) and LF (UNIX) line formats; the FreeBSD Port path is converters/dos2unix. The base-system version and the Port version are different programs; the Port is the enhanced version, supporting more options.

## Differences in Character Encoding

A computer recognizes only `0` and `1`, so character encoding is the set of rules for converting characters into numeric representations. A character may be text visible on the screen, or an invisible control mark such as a line feed (LF) or carriage return (CR), covering common elements such as digits, emoji, Chinese characters, and Latin letters. The encoding process assigns each of these characters a unique numeric identifier (usually an integer), that is, a code point.

For example, in ASCII (American Standard Code for Information Interchange, ANSI X3.4) encoding, `0x41` (binary `0100 0001`) represents the uppercase letter `A`. ASCII supports only English letters, digits, and common punctuation, for a total of 128 characters.

In the Unicode encoding system, the code point of the Chinese character “你” is U+4F60. In UTF-8 (8-bit Unicode Transformation Format) encoding, it becomes the byte sequence `0xE4 0xBD 0xA0` (binary `11100100 10111101 10100000`). The character range covered by UTF-8 far exceeds GBK (the National Standard Extension), and even includes Egyptian hieroglyphs; if you can see the three characters 𓀀 𓃕 𓌊 on the current screen, you are probably using UTF-8 encoding (if these characters still cannot be displayed even with UTF-8 encoding, the font probably does not support these character sets, rather than it being an encoding problem).

How does a program recognize the text encoding? Some files use a specific byte sequence at the beginning (the BOM, byte order mark) to indicate the encoding. For example, the BOM for UTF-8 is `0xEF 0xBB 0xBF`. But many text files have no BOM, so the reading program must guess the encoding from context, which often leads to garbled text. Although analyzing the text content of a program (such as counting character distributions or extracting characters to compute) can guess the encoding, this method is not necessarily reliable. The root cause of encoding problems is that the default encodings differ between systems, or no encoding is explicitly specified.

Windows defaults to GBK (in a Simplified Chinese environment, a superset of GB2312), while Linux or UNIX usually uses UTF-8.

- To view the current console code page on Windows 11 24H2:

```powershell
PS C:\Users\ykla> chcp
Active code page: 936 # CP936 encoding (approximately GBK)
```

- To output the character encoding of the current locale on Ubuntu 24.04/FreeBSD:

```sh
root@ykla:/home/ykla# locale charmap
UTF-8
```

In addition, you can also set the system character encoding of Windows 10 and later to UTF-8. However, doing so often only introduces more encoding problems and is hard to solve fundamentally.

FreeBSD's encoding is set in the [main/usr.bin/login/login.conf](https://github.com/freebsd/freebsd-src/blob/main/usr.bin/login/login.conf) file, whose compiled path is **/etc/login.conf**.

### References

- Microsoft. Code pages[EB/OL]. [2026-03-26]. <https://learn.microsoft.com/en-us/globalization/encoding/code-pages>. Microsoft officially states that 936 is GBK, used for Simplified Chinese character encoding; code page 936 initially covered the GB 2312 character set, then was extended to GBK. Strictly speaking, CP936 and GBK differ in two places: CP936 adds the Euro symbol (U+20AC → 0x80) but lacks the 95 PUA (Private Use Area) character mappings defined in GBK 1.0; the two are not entirely equivalent.
- Unicode Consortium. UTF-8, UTF-16, UTF-32 BOM[EB/OL]. [2026-04-18]. <https://www.unicode.org/faq/utf_bom.html>. The BOM for UTF-8 is the byte sequence 0xEF 0xBB 0xBF.
- Microsoft. Use UTF-8 code pages in Windows apps[EB/OL]. [2026-04-18]. <https://learn.microsoft.com/en-us/windows/apps/design/globalizing/use-utf8-code-page>. Windows 10 and later versions can enable UTF-8 support through the system locale settings (a beta feature), but this may cause compatibility problems with older applications.
- FreeBSD Project. login.conf(5)[EB/OL]. [2026-04-18]. <https://man.freebsd.org/cgi/man.cgi?query=login.conf&sektion=5>. The FreeBSD login-class capability database, whose source file is in **usr.bin/login/login.conf** and whose compiled path is **/etc/login.conf**, used to set the character encoding and other user environment.

## Differences in Time and Time Zones

China uniformly uses UTC+8, that is, the China Standard Time Zone. UTC (Coordinated Universal Time) is almost equivalent in everyday use to GMT (Greenwich Mean Time). UTC is based on the length of the second of International Atomic Time (temps atomique international, TAI) (the two are not entirely identical): the cesium (Cs) frequency ΔνCs—that is, the fixed value of 9,192,631,770 Hz when expressed in Hz (s⁻¹) for the undisturbed ground-state hyperfine transition frequency of the cesium-133 atom—defines the second, after which several corrections were applied to International Atomic Time.

Users who have installed both Windows and UNIX systems will find that Windows and UNIX time always differ by 8 hours. The motherboards of modern computers are usually equipped with an RTC (Real-time clock chip) powered by a button cell, which keeps time after the system is powered off.

When a computer boots, it reads the RTC time to set the system time. The RTC time has no time-zone label.

Windows reads the RTC value directly and treats it as local time (Local Time); UNIX treats the RTC data as UTC time, and this is why the dual-boot time differs by 8 hours.

For example, suppose the RTC time is 12:00 noon on June 6, 2025 (UTC+8). Under Windows it displays as 12:00 noon on June 6, 2025 (UTC+8); UNIX treats the 12:00 in the RTC as UTC, and after adding the UTC+8 offset gets 12+8=20, so under UNIX it displays as 8:00 p.m. on June 6, 2025. Because UNIX treats the RTC as UTC rather than local time, its displayed time is 8 hours faster than Windows.

```sh
Difference in RTC time handling (taking UTC+8 as an example)

RTC hardware clock: 12:00 (no time-zone label)
  │
  ├─ Windows: treats the RTC as local time
  │     Displayed time = 12:00 (UTC+8)
  │
  └─ UNIX: treats the RTC as UTC
        Displayed time = 12:00 + 8 = 20:00 (UTC+8)

The two differ by 8 hours.
```

For today's modern computer networks, time accuracy is crucial: a deviation in system time can cause HTTPS certificate validation to fail (the TLS certificate contains a validity-period field, and the client compares the system time with the certificate's validity; clock skew can cause the handshake to fail). A simple experiment can verify this—set the system time before the certificate's validity, open a browser, and you will find that most websites cannot be accessed.

Time zones in a computer are specified by the IANA Time Zone Database, which has a long history.

In the twenty-eighth year of the Republic of China (1939), the ROC government divided China into five time zones, called at the time the Changbai time zone (UTC+8:30), the Central Plains Standard time zone (UTC+8), the Longshu time zone (UTC+7), the Xinzang time zone (UTC+6), and the Kunlun time zone (UTC+5:30). In the IANA Time Zone Database, these correspond to `Asia/Harbin`, `Asia/Shanghai`, `Asia/Chongqing`, `Asia/Urumqi`, and `Asia/Kashgar`.

In terms of actual geographic time zones, Xinjiang belongs to East 6 (although the whole country uniformly uses Beijing time). If the Beijing region sees the sun rise at 5:00 a.m. Beijing time, Xinjiang does not see the sun rise until 7:00 a.m. Beijing time.

In the 2025b version of the Time Zone Database, `Asia/Harbin`, `Asia/Chongqing`, and `Asia/Shanghai` are all equivalent to Beijing time. `Asia/Urumqi` resolves to UTC+6 (Xinjiang time) in the IANA Time Zone Database, and `Asia/Kashgar` is a backward-compatibility link pointing to `Asia/Urumqi`, also resolving to UTC+6.

In FreeBSD, Beijing time is also `Asia/Shanghai` (East 8). Some domestic operating systems define the `Asia/Beijing` time zone themselves; this does not conform to international standards and specifications and may cause serious consequences—for example, causing the time to fall back to UTC.

> **Note**
>
> The local time of Beijing (East longitude 116°) is not entirely equal to UTC+8. Beijing time is not Beijing's local time, but the local time of the 120th meridian east longitude (Shanghai is also at East longitude 120°).

> **Tip**
>
> China once also observed daylight saving time (six summers, 1986–1991; officially suspended in 1992; clocks were moved forward one hour in summer, because the sun rises earlier in summer).

> **Thinking Question**
>
> What time zone is used in outer space (spacecraft, planets, etc.)? Why?

## SSH and SCP Clients

### WinSCP

SCP (Secure Copy) is a tool for securely transferring files between different devices, functioning like a secure version of the `cp` command.

WinSCP is a graphical wrapper for the `scp` command and also supports multiple protocols such as FTP; it can transfer files between Windows and Linux or BSD systems.

WinSCP official download address: [https://winscp.net/eng/download.php](https://winscp.net/eng/download.php)

Since OpenSSH 9.0, the `scp` command uses the SFTP protocol for file transfer by default. WinSCP uses SFTP by default. FreeBSD users can use WinSCP without any modification.

### Xshell

Xshell is a terminal tool for the Windows platform, supporting serial, SSH, and Telnet protocols.

Xshell download address (enter the username and email to get it):

[https://www.netsarang.com/zh/free-for-home-school](https://www.netsarang.com/zh/free-for-home-school)

If prompted to re-authenticate, visit the above website to obtain the installer again.

### MobaXterm

MobaXterm is a terminal software that integrates the `scp` function and multiple network tools.

MobaXterm currently does not support Chinese; download address <https://mobaxterm.mobatek.net/download-home-edition.html>, choose either.

![MobaXterm](../.gitbook/assets/mobaxterm-1.jpg)

![MobaXterm](../.gitbook/assets/mobaxterm-2.jpg)

The mouse operation is similar to Xshell.

### PuTTY

Download address: <https://www.chiark.greenend.org.uk/~sgtatham/putty/latest.html>

The PuTTY interface is relatively awkward to operate and does not support internationalization (i18n); it has known security vulnerabilities ([CVE-2024-31497](https://nvd.nist.gov/vuln/detail/CVE-2024-31497), fixed in PuTTY 0.81) and is usually used indirectly as a component of other software. In the past, a Chinese modified version was found to have malicious code injected into it ([reference](https://safe.it168.com/a2012/0201/1305/000001305829.shtml)); users are advised to obtain it only from official channels.

### Termius

![Termius](../.gitbook/assets/termius.jpg)

Termius download address: <https://termius.com/download/>

It currently does not support Chinese and requires a login and registration before use. Termius's mouse operation is similar to PuTTY, but its right-click operation differs from Xshell.

### References

- China National Institute of Metrology. Definition of the Second[EB/OL]. [2026-03-26]. <https://www.nim.ac.cn/520/node/4.html>. The definition of the second, based on the hyperfine transition frequency of the cesium atom.
- BIPM. SI base unit: second[EB/OL]. [2026-04-18]. <https://www.bipm.org/en/si-base-units/second>. The SI definition of the second by the International Bureau of Weights and Measures, taking the undisturbed ground-state hyperfine transition frequency of the cesium-133 atom as a fixed value of 9,192,631,770 Hz.
- IANA. Time Zone Database[EB/OL]. [2026-03-26]. <https://www.iana.org/time-zones>. The Time Zone Database, providing standardized global time-zone information.
- Eggert P. Simplify China's time zones from five to two[EB/OL]. [2026-04-18]. <https://github.com/eggert/tz/commit/15b01c042afa770acd5068054c50e7c5c663cbd2>. This 2014 revision simplified China's time zones from five to two, removing the 1980 transition of Asia/Urumqi to UTC+8 (now UTC+6), and changing Asia/Harbin, Asia/Chongqing, and Asia/Kashgar to backward-compatibility links.
- Microsoft. Why does Windows keep your BIOS clock on local time?[EB/OL]. [2026-04-18]. <https://devblogs.microsoft.com/oldnewthing/20040902-00/?p=37983>. The historical reason Windows treats the hardware clock (RTC) as local time rather than UTC by default.
- Purple Mountain Observatory, Chinese Academy of Sciences. A Brief Introduction to Fundamental Astronomical Terms[EB/OL]. [2026-03-26]. <http://www.pmo.cas.cn/xwdt2019/kpdt2019/202203/t20220314_6389637.html#b4>. The terms involved in this section can be referenced here for precise explanations.
- Xinhua News Agency. How “Beijing Time” Came to Be[EB/OL]. [2026-04-18]. <https://www.xinhuanet.com/politics/2015-10/28/c_1116958394.htm>. Beijing time is not the local time of Beijing (East longitude 116.4°) but the zone time of the 120th meridian east longitude; China also observed daylight saving time from 1986 to 1991.
- IETF. RFC 5280: Internet X.509 Public Key Infrastructure Certificate and CRL Profile[EB/OL]. [2026-04-18]. <https://www.rfc-editor.org/rfc/rfc5280>. The X.509 certificate contains the notBefore and notAfter validity-period fields (Section 4.1.2.5: Validity); during the TLS handshake, the client compares the system time with the certificate's validity, and clock skew can cause the handshake to fail.
- IETF. RFC 6557: Procedures for Maintaining the Time Zone Database[EB/OL]. [2026-04-18]. <https://www.rfc-editor.org/rfc/rfc6557>. The maintenance procedures of the IANA Time Zone Database (BCP 175), which was created by Arthur David Olson in the mid-1980s (at least traceable to 1986) and has been maintained by ICANN/IANA since October 2011.

## Further Reading

### Windows

The following books are for readers who want to further research the design and implementation of the Windows operating system:

- Russinovich M, Solomon D, Ionescu A, et al. Windows Internals: 7th Edition. Volume 1[M]. Translated by LIU Hui. Beijing: Posts & Telecom Press, 2021. ISBN: 978-7-115-55694-3. Microsoft's official textbook, which systematically explains the Windows kernel architecture.
- Russinovich M, Solomon D, Ionescu A, et al. Windows Internals: 7th Edition. Volume 2[M]. Translated by LIU Hui. Beijing: Posts & Telecom Press, 2024. ISBN: 978-7-115-61974-7. Microsoft's official textbook, which details the Windows system components.

### Astronomy and the Calendar

- Purple Mountain Observatory, Chinese Academy of Sciences. 2026 Chinese Astronomical Almanac[M]. Beijing: Science Press, 2025. ISBN: 978-7-03-082584-1. Note: one edition per year. Ordinary calendars usually write the times of tides and the sun rising and setting, while this book is comprehensive and provides precise astronomical data.
- HU Zhongwei. A Course in Astronomy (Part One)[M]. Shanghai: Shanghai Jiao Tong University Press, 2019. ISBN: 978-7-3132-1655-7. Astronomy has a long history; this is a modern introductory book to astronomy, an undergraduate textbook that systematically introduces the fundamentals of astronomy.
- HU Zhongwei. A Course in Astronomy (Part Two)[M]. Shanghai: Shanghai Jiao Tong University Press, 2020. ISBN: 978-7-3132-3572-5. Astronomy is a first-level discipline, which goes into astrophysics and cosmology in depth.
- Dodelson S, Schmidt F. Modern Cosmology[M]. Translated by YU Haoran. 2nd ed. Beijing: Science Press, 2024. ISBN: 978-7-03-078693-7. This book uses mathematics and physics to describe the cosmos in the macro as a whole rather than specific celestial bodies and planets, providing a theoretical framework for modern cosmology.
- LU Yang. Ancient Chinese Astrology[M]. Beijing: China Science and Technology Press, 2013. ISBN: 978-7-5046-6140-1. An introduction to ancient Chinese astronomy, in which astrology interprets astronomy through philosophy or mysticism, sorting out the ancient astrological culture.
- Carroll B W, Ostlie D A. An Introduction to Modern Astrophysics[M]. Translated by JIANG Biwei, LI Qingkang, GAO Jian, et al. 2nd ed. Beijing: Science Press, 2023. ISBN: 978-7-03-076666-3. Astrophysics interprets astronomy through physics and is the core of modern astronomy (there are also some measurement, classification, astronomical-calendar, and other matters that do not belong to this category), providing a systematic introduction to astrophysics.

> **Thinking Question**
>
> There are too many ways for us to describe the world. As Marx said, “Philosophers have only interpreted the world in different ways; the point is to change it” (Theses on Feuerbach, Article 11: the mission of Marxist philosophy).
>
> What do you think are the advantages of interpreting the world through mathematics and physics? If you set aside pragmatism, positivism, and empiricism, what is left?
>
> What do you think are the disadvantages of interpreting the world through philosophy and mysticism/religious theology? If you set aside pragmatism and empiricism, what is left?

> Marx also believed that only necessary free time can ensure true freedom (Deng Xiaomang. On Marx's “Existence and Time”[J]. Philosophical Trends, 2000(6): 11-14):
>>
>> “Sensuous time must be liberated from compulsory, socially abstract time.”
>>
>> “Practice must not be distorted into alienated productive activity, that is, muscular activity like that of animals or the expenditure of physical strength; at least alienated labor must not be taken as practice in the Marxist sense of the word.”
>
> How do you understand this fact: we **clearly have** sufficient free time, yet we still **cannot have** the so-called “free” time—to learn some “meaningless” things (for non-academic purposes), such as astronomy?
>
> Is the effort we continuously spend on scrolling short videos and reading web novels, to some extent, also a form of **productive activity**? Is the time we spend, in a sense, a kind of **socially general (average) labor time**? In other words, is this relaxation of free time truly freedom, or a capital-illusory alternative form of work (in fact, still another form of work)? This free time is often seen as relaxation from work, for the sake of working better rather than realizing free time for its own sake; and the happiness and **wages** we obtain through platforms are far below the value that platforms gain from algorithmic, personalized data, content subject matter, and advertising derived from users. How do you view this capital-alienation of free time?

## Exercises

1. In FreeBSD, mount a Windows NTFS partition, use **converters/dos2unix** to batch-convert text files containing Windows line endings, and write a shell script to automate the processing.
2. Look up the logic in the FreeBSD kernel source code for how the UFS/ZFS file system handles case sensitivity, and analyze its implementation mechanism and the differences from Windows NTFS's case-insensitive design.
3. Modify the Windows registry so that it treats the hardware clock as UTC, and record the difference in the time display between FreeBSD and Windows in a dual-boot setup, before and after the modification.
