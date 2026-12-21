# 5.4 Restoring a USB Boot Drive to a Normal Storage Device in Windows

After a USB storage medium has been used as a system installation medium, its partition-table structure may change, so that the operating system cannot fully recognize its usable storage space.

Three methods are provided below for restoring a USB storage medium under Windows.

> **Warning**
>
> The operations described in this section are high-risk and may damage some or all data. Do not perform them unless you have clearly accepted the worst possible outcome, made a complete and verifiable backup, and have a usable rollback plan.
>
> If you cannot resolve it yourself, seek professional technical service.

After using software such as Rufus or Win32DiskImager to create a USB boot drive for installing a system, users may find that the visible capacity of the USB drive is only about 30–100 MB (that is, the EFI system partition; the exact size varies by image).

![A USB boot drive created with Rufus](../.gitbook/assets/usb-efi-boot-disk.png)

This USB drive has a capacity of 64 GB.

## Restoring a USB Boot Drive with DiskGenius

First, the method for restoring a USB drive with DiskGenius is described. DiskGenius is a disk-management tool whose official website is <https://www.diskgenius.cn/>. The free version of this software meets the needs of the operations described in this section.

### Downloading DiskGenius

First, download the DiskGenius software. When downloading, most users should choose DiskGenius. DiskGenius Download Page[EB/OL]. [2026-03-25]. <https://www.diskgenius.cn/download.php>; this page provides download links for the various versions of the DiskGenius software.

After downloading, you will get a ZIP archive.

![The Downloaded DiskGenius](../.gitbook/assets/diskgenius-1.png)

Create a new folder `1` on the desktop (path **C:\Users\username\Desktop\1**) and extract all files in the archive into that folder.

Related file structure:

```powershell
C:\Users\username\
└── Desktop\
    └── 1\
        └── DiskGenius\
            └── DiskGenius.exe # DiskGenius executable file
```

![The Downloaded DiskGenius](../.gitbook/assets/diskgenius-2.png)

The extracted files should look like the figure below:

![Verifying the DiskGenius Extraction Result](../.gitbook/assets/diskgenius-3.png)

### Starting DiskGenius

After downloading and extracting, start DiskGenius. Just find and run the extracted executable file.

To start DiskGenius, double-click `DiskGenius.exe` (for example, at **C:\Users\username\Desktop\1\DiskGenius\DiskGenius.exe**; the exact path depends on where you extracted it).

![DiskGenius](../.gitbook/assets/diskgenius-4.png)

Accept the license:

![DiskGenius](../.gitbook/assets/diskgenius-5.png)

### Determining Which Device Is the USB Drive

After starting DiskGenius, first determine which device is the target USB drive.

Determining which is the target USB drive is usually based on the USB drive's capacity. If you are unsure of the capacity, check the purchase record or remove the USB drive and look at the capacity printed on its housing.

- By capacity: a 64 GB USB drive usually shows as about 57–59.6 GB in Windows/Linux (because the operating system uses binary units, GiB, but labels them as GB; 64×10⁹÷1024³≈59.6, and the actual display is further affected by file-system overhead), while it shows as 64 GB in macOS (which uses decimal units);
- By drive letter: in the figure below, you can tell by “EFISYS(E:)” (the `E` drive); this is a USB boot drive created with Rufus;
- By the interface shown in DiskGenius: the “HDD 1 Interface: USB” label at the top indicates that this is a USB device, that is, the target USB drive.

![DiskGenius](../.gitbook/assets/diskgenius-6.png)

### Restoring the USB Drive

Once the target USB drive is determined, begin the restore operation. First delete all existing partitions on the USB drive.

After confirming the target USB drive, right-click the USB drive and choose “Delete All Partitions”:

![DiskGenius](../.gitbook/assets/diskgenius-7.png)

Choose “Yes” to confirm.

![DiskGenius](../.gitbook/assets/diskgenius-8.png)

The state of the USB drive after deletion:

![DiskGenius](../.gitbook/assets/diskgenius-9.png)

Right-click the blank area and choose “Create New Partition”.

![DiskGenius](../.gitbook/assets/diskgenius-10.png)

Set the parameters as follows: choose `exFAT` as the file system (broad compatibility: all mainstream operating systems support reading and writing it, and it is not limited by the 4 GB single-file size limit), check “Align to the following number of sectors,” and choose “4096 sectors” (to achieve 4K alignment).

![DiskGenius](../.gitbook/assets/diskgenius-11.png)

Click the “Save Changes” button in the upper-left corner.

![DiskGenius](../.gitbook/assets/diskgenius-12.png)

Choose “Yes” to confirm.

![DiskGenius](../.gitbook/assets/diskgenius-13.png)

Choose “Yes” to confirm.

![DiskGenius](../.gitbook/assets/diskgenius-14.png)

Final result:

![DiskGenius](../.gitbook/assets/diskgenius-15.png)

Open File Explorer:

![DiskGenius](../.gitbook/assets/diskgenius-16.png)

The restore is complete.

## Restoring a USB Boot Drive with AOMEI Partition Assistant

Besides DiskGenius, you can also use AOMEI Partition Assistant to restore the USB drive. The usage is essentially the same as the DiskGenius method described above.

### Downloading and Installing AOMEI Partition Assistant

First, download the AOMEI Partition Assistant software.

AOMEI Partition Assistant official website: <https://www.disktool.cn/>; this website is the official site of AOMEI Partition Assistant.

Click AOMEI Technology. AOMEI Partition Assistant Download Page[EB/OL]. [2026-03-25]. <https://www.disktool.cn/download.html>; this page provides download links for the various versions of AOMEI Partition Assistant; the “portable edition” is recommended (no installation needed, can be run directly). In the extracted directory, find “PartAssist.exe” (the executable name may differ slightly), right-click it, and choose “Open”.

![AOMEI Partition Assistant](../.gitbook/assets/aomei-partition-1.png)

> **Tip**
>
> The Professional edition will prompt for an authorization code; enter “1122”. See AOMEI Technology. AOMEI Partition Assistant FAQ[EB/OL]. [2026-03-25]. <https://www.disktool.cn/faq/partition-assistant.html>; this page provides answers to frequently asked questions about using AOMEI Partition Assistant, “Partition Assistant usage code: 1122”.
>
> ![AOMEI Partition Assistant Professional Edition Usage Code](../.gitbook/assets/aomei-partition-2.png)

### Determining the USB Device

After starting AOMEI Partition Assistant, first determine which device is the target USB drive.

You can determine whether a device is a USB drive from the following information (if the interface is not fully displayed, you can scroll down with the mouse wheel):

![AOMEI Partition Assistant](../.gitbook/assets/aomei-partition-3.png)

Open “Properties & Health”:

![AOMEI Partition Assistant](../.gitbook/assets/aomei-partition-4.png)

Observe the interface:

![AOMEI Partition Assistant](../.gitbook/assets/aomei-partition-5.png)

### Restoring the USB Boot Drive

Once the target USB drive is determined, begin the restore operation: first delete all partitions, then create new partitions.

#### Deleting All Partitions

First, delete all partitions on the USB drive.

Select the USB device and right-click “Delete All Partitions”.

![AOMEI Partition Assistant](../.gitbook/assets/aomei-partition-6.png)

Click “OK” in the confirmation dialog to execute the “Delete All Partitions” operation.

![AOMEI Partition Assistant](../.gitbook/assets/aomei-partition-7.png)

The interface after the operation is shown in the figure below. Click the “Commit” button in the upper-left corner to confirm and apply the changes.

![AOMEI Partition Assistant](../.gitbook/assets/aomei-partition-8.png)

Click “Execute”.

![AOMEI Partition Assistant](../.gitbook/assets/aomei-partition-9.png)

Confirm.

![AOMEI Partition Assistant](../.gitbook/assets/aomei-partition-9-1.png)

The partitions are deleted.

![AOMEI Partition Assistant](../.gitbook/assets/aomei-partition-10.png)

#### Creating a New Partition

After deleting all partitions, create a new partition for the USB drive.

Click the USB drive at the bottom, right-click, and choose “Create Partition”.

![AOMEI Partition Assistant](../.gitbook/assets/aomei-partition-11.png)

Set the file system to “exFAT”, then click the “OK” button.

![AOMEI Partition Assistant](../.gitbook/assets/aomei-partition-12.png)

Then click “Commit” in the upper-left corner.

![AOMEI Partition Assistant](../.gitbook/assets/aomei-partition-13.png)

In the confirmation window that pops up:

![AOMEI Partition Assistant](../.gitbook/assets/aomei-partition-14.png)

Execute:

![AOMEI Partition Assistant](../.gitbook/assets/aomei-partition-15.png)

At this point, the software has automatically assigned the drive letter `E` to the USB drive.

![AOMEI Partition Assistant](../.gitbook/assets/aomei-partition-16.png)

## Restoring with the diskpart Command

Besides graphical tools, you can also use the built-in Windows command-line tool diskpart to restore the USB drive. To restore the USB drive with the command-line tool, first open PowerShell as administrator, then choose the corresponding steps according to the USB drive's partition-table type.

MBR (Master Boot Record) and GPT (GUID Partition Table) are the two common disk partition-table formats, compared as follows:

| Feature | MBR | GPT |
| ------- | --- | --- |
| Full name | Master Boot Record | GUID Partition Table |
| Suitable scenario | Older computers | Modern computers |
| Maximum disk capacity | 2 TB | 9.4 ZB |
| Maximum number of partitions | 4 primary partitions | 128 (Windows) |
| Boot method | BIOS/Legacy | UEFI |

A comparison of the two partition tables' on-disk storage structures:

![Partition Table Structure Comparison](../.gitbook/assets/gpt-mbr-diff.png)

Open PowerShell: right-click the Windows icon and choose “Windows PowerShell (Administrator)”.

### MBR Partition Table

First, the method for restoring a USB drive with an MBR partition table is described.

```powershell
PS C:\WINDOWS\system32> diskpart # enter diskpart

Microsoft DiskPart version 10.0.26100.1150

Copyright (C) Microsoft Corporation.
On computer: DESKTOP-M5P610N

DISKPART> list disk # list all disks. Disk 1 has no GPT marker, indicating that it uses an MBR partition table

  Disk ###  Status         Size     Free     Dyn  GPT
  --------  -------------  -------  -------  ---  ---
  Disk 0    Online           931 GB    41 MB        *
  Disk 1    Online            57 GB  5120 KB

DISKPART> sel disk 1 # select Disk 1

Disk 1 is now the selected disk.

DISKPART> clean # clear all partitions on Disk 1

DiskPart succeeded in cleaning the disk.

DISKPART> cre part pri # create a primary partition on Disk 1

DiskPart succeeded in creating the specified partition.

DISKPART> list part # list all primary partitions on Disk 1

  Partition ###  Type              Size     Offset
  -------------  ----------------  -------  -------
* Partition   1  Primary               57 GB  1024 KB

DISKPART> sel part 1 # select primary partition 1

Partition 1 is now the selected partition.

DISKPART> format fs=exfat quick # quickly format the selected partition as the exFAT file system

  100 percent completed

DiskPart successfully formatted the volume.

DISKPART> active # mark primary partition 1 as the active partition

DiskPart marked the current partition as active.

DISKPART> ass letter=E # mount to the E drive; you can also remove and reinsert the USB drive

DiskPart successfully assigned the drive letter or mount point.
```

### GPT Partition Table

```powershell
PS C:\WINDOWS\system32> diskpart

Microsoft DiskPart version 10.0.26100.1150

Copyright (C) Microsoft Corporation.
On computer: DESKTOP-M5P610N

DISKPART> list disk # list disks

  Disk ###  Status         Size     Free     Dyn  Gpt
  --------  -------------  -------  -------  ---  ---
  Disk 0    Online           931 GB    41 MB        *
  Disk 1    Online            57 GB      0 B

DISKPART> sel disk 1 # select Disk 1

Disk 1 is now the selected disk.

DISKPART> list disk # the currently selected disk is marked with *

  Disk ###  Status         Size     Free     Dyn  Gpt
  --------  -------------  -------  -------  ---  ---
  Disk 0    Online           931 GB    41 MB        *
* Disk 1    Online            57 GB      0 B

DISKPART> clean # wipe the disk

DiskPart succeeded in cleaning the disk.

DISKPART> convert gpt # convert the selected disk to the GPT partition-table format

DiskPart successfully converted the selected disk to GPT format.

DISKPART> list disk # list all disks

  Disk ###  Status         Size     Free     Dyn  Gpt
  --------  -------------  -------  -------  ---  ---
  Disk 0    Online           931 GB    41 MB        *
* Disk 1    Online            57 GB    57 GB        *

DISKPART> cre part pri # create a primary partition

DiskPart succeeded in creating the specified partition.

DISKPART> list part # list all partitions on Disk 1

  Partition ###  Type              Size     Offset
  -------------  ----------------  -------  -------
* Partition   1  Primary               57 GB  1024 KB

DISKPART> format fs=exfat quick # quickly format the selected partition as the exFAT file system

  100 percent completed

DiskPart successfully formatted the volume.

DISKPART> ass letter=E # assign the USB drive to drive letter E

DiskPart successfully assigned the drive letter or mount point.
```
