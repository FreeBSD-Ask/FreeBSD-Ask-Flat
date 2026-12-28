# An Introduction to microSD Card Specifications

Storage card specifications are set by the [SD Association](https://www.sdcard.org/).

The SD card standard is fairly complex; its complexity is comparable to that of the USB standard set by the USB-IF association.

The SD card standard is complex because, as technology advances, the SD Association neither deprecates old standards nor often upgrades existing ones (such as raising version numbers); instead it creates new standards of higher tiers. Different standards use different speed class systems (such as Speed Class, UHS Speed Class, Video Speed Class, and so on), and these systems overlap and differ.

![SanDisk microSD card](../.gitbook/assets/sd.png)

The picture shows a microSD (Micro Secure Digital) card, commonly used in devices such as the Raspberry Pi and mobile phones.

> **Note**
>
> Only the oldest Raspberry Pi models use standard SD cards; standard full-size SD cards are now mainly used in cameras.

microSD is also commonly called a TF card (TF was/SanDisk's original trade name TransFlash, later adopted by the SD Association and renamed microSD; the two are the same physical product), and it is also often called a phone memory card.

This SanDisk microSD card is labeled with the following information:

| Parameter label | Meaning |
| --------------- | ------- |
| `SanDisk Ultra` | `SanDisk` is the brand name; `Ultra` is SanDisk's product model series, usually translated as “Extreme High Speed” |
| `128 GB` | The card's capacity is 128 GB |
| `C10` (`10` surrounded by a circular “C” symbol) | This parameter has limited reference value for current products; almost all memory cards on sale are now labeled C10, and products below this class are relatively rare |
| `U1` (`1` surrounded by a circular “U” symbol) | `U1` has a minimum sustained write speed of 10 MB/s, and `U3` of 30 MB/s. **There is no U2 class.** Currently there are only U1 and U3; usually only older or slower products are labeled U1 |
| `microSDXC` | Indicates that the card's capacity is above 32 GB up to 2 TB (common products on the market start at 64 GB); the 4 GB–32 GB specification is called microSDHC. The remaining specifications are now extremely rare, including capacities of at most 2 GB (microSD) or above 2 TB up to 128 TB (microSDUC). Since memory cards are already clearly labeled with their capacity, this parameter has limited reference value in actual selection. The SD Association (SD Association) defines: the SD standard is up to 2 GB, the SDHC standard is above 2 GB to 32 GB, the SDXC standard is above 32 GB to 2 TB, and the SDUC standard is above 2 TB to 128 TB |
| `1` (to the right of XC, below U1) | Indicates the use of the UHS-I bus, whose theoretical maximum rate is 104 MB/s; the theoretical rate of UHS-II is 312 MB/s. This bus specification determines the theoretical speed ceiling of the memory card |
| `A1` | Indicates the application performance class, mainly reflecting random read/write capability. Currently there are only A1 and A2; no label means A1 is not reached. The official Raspberry Pi recommendation is to use A2-class memory cards |

## Other Parameter Notes

- `667x`, `1066x`: Lexar usually labels 667x or 1066x. This labeling method mainly comes from the optical drive speed multiplier system; it is now used only in fields such as optical disc devices and is a rather old labeling method (originating in the 1980s).

① 667x = 150 KB/s × 667 ≈ 100 MB/s;

② 1066x = 150 KB/s × 1066 ≈ 156 MB/s.

- `V30`: New products usually label `U3` as `V30`. There is no need to deliberately choose V60: products of that class are more expensive (an ordinary A2 memory card costs about CNY 1/GB, V60 about CNY 3/GB, and V60 and A2 specifications usually do not coexist). V90-class microSD cards are currently relatively rare, as are those below V30, which are usually labeled `U1`.

Speed standard correspondence: ***C10 = U1 = V10***. These three classes have the same meaning, but are usually labeled together.

This SanDisk microSD memory card is labeled with 7 parameters, of which 4 have low reference value in actual use.

## Summary of Memory Card Selection

For the Raspberry Pi, the main considerations are capacity (at least 32 GB recommended), sequential read/write performance (at least V30), and random read/write performance (A2). However, memory cards on the market generally use this labeling scheme today. Moreover, apart from the Raspberry Pi 5, other devices (such as the Switch) mostly cannot reach the bus rates for which SD cards are designed, **so in actual purchasing, focusing on the A1 or A2 parameter is sufficient.**

## Do They Match the Rated Specifications?

**Capacity-expanded cards are no longer a mainstream problem**

In the early days, cheap high-capacity memory cards were mostly capacity-expanded cards. However, because the Raspberry Pi boot disk creation tool includes a built-in image verification program, such cards cannot pass its verification. If the rated capacity and the actual capacity do not match, the image cannot be written completely. For the Raspberry Pi, therefore, this problem need not be considered.

Storage chip costs have dropped substantially, and capacity expansion is usually no longer used. Unless the rated capacity is obviously abnormal (for example, over 128 GB at an extremely low price), this problem usually does not occur.

**Some rated parameters do not match actual tests, and cards drop out**

**MOVE SPEED**

![MOVE SPEED 128 GB A2 U3 V30 memory card speed test](../.gitbook/assets/ys1.png)

![MOVE SPEED 128 GB A2 U3 V30 memory card speed test](../.gitbook/assets/ys2.png)

The measured speed of this MOVE SPEED card is even higher than that of some Samsung products. ~~Is this trading space for time?~~ Some A2 memory cards measured 4K read/write below 1.5 MB/s, which goes beyond the range of inflated specifications.

Testing showed that the MOVE SPEED 128 GB A2 U3 V30 memory card dropped out after writing only about 60 GB.

![MOVE SPEED 128 GB A2 U3 V30 memory card drops out](../.gitbook/assets/yisusd.png)

![MOVE SPEED 128 GB A2 U3 V30 memory card drops out](../.gitbook/assets/yisusd2.png)

## How to Test Memory Cards and Hard Drives?

`CrystalDiskInfo` can be used to view a hard drive's. S.M.A.R.T. information and basic parameters; `CrystalDiskMark` can be used to test the read/write speed of hard drives and memory cards (use a USB 3.0 or higher card reader).

The two programs above are developed by the same developer, but the [official website](https://crystalmark.info/en/) contains a lot of advertising, which may lead users to download non-official files by mistake.

Download CrystalDiskInfo from **[the CrystalDiskInfo SourceForge page](https://sourceforge.net/projects/crystaldiskinfo)**; download CrystalDiskMark from **[the CrystalDiskMark SourceForge files](https://sourceforge.net/projects/crystaldiskmark/files/)**.

Because the final download links still redirect to those pages, visiting the official website directly is not recommended.

At the time of writing, the downloads used were `CrystalDiskInfo9_3_2Shizuku.exe` and `CrystalDiskMark8_0_5Shizuku.exe`. If there is no special visual-effect requirement, “CrystalDiskInfo9_3_2.exe” and “CrystalDiskMark8_0_5.exe” can be chosen instead.

When choosing a solid-state drive, do not look only at read/write speed; pay more attention to the SSD's controller, NVMe protocol version, and support status.

Most niche-brand SSDs do not support ASPM (Active State Power Management). This technology can cool an SSD while maintaining its operating efficiency; tests show that enabling ASPM under certain conditions can lower the drive temperature to some degree.

Some niche-brand SSDs do not adapt well, drop out once ASPM is enabled, and therefore actively disable the technology in firmware. Other niche-brand SSDs have older firmware and use lower NVMe protocol versions. There are even cases where several drives share the same serial number. A drive serial number is no less important than a network card's MAC address and in principle should not be duplicated; if duplicated, the system may fail to recognize several drives correctly.

### Using CrystalDiskInfo to View the Parameters of a Fanxiang S690 (1 TB) NVMe SSD PCIe 4.0 Drive

![Fanxiang S690 (1 TB) NVMe SSD PCIe4.0](../.gitbook/assets/pciessd3.png)

### Using CrystalDiskMark to Test the Read/Write Speed of a Fanxiang S690 (1 TB) NVMe SSD PCIe 4.0

![Fanxiang S690 (1 TB) NVMe SSD PCIe4.0 read/write speed](../.gitbook/assets/pcie4ssd2.png)

![Fanxiang S690 (1 TB) NVMe SSD PCIe 4.0 read/write speed](../.gitbook/assets/pcie4ssd1.png)

### Using CrystalDiskMark to Test the Read/Write Speed of a Lexar 1066x A2 U3 128 GB Memory Card (Using a USB 3.0 Card Reader)

![Lexar 1066x A2 U3 128 GB memory card read/write speed](../.gitbook/assets/lkssd2.png)

![Lexar 1066x A2 U3 128 GB memory card read/write speed](../.gitbook/assets/lkssd1.png)

The actual test results of the Lexar 1066x A2 U3 128 GB memory card deviate seriously from the rated parameters: the A2 class should reach 4000 random read IOPS and 2000 random write IOPS, but the measured random read/write performance is only half the rated value.

### microSD Cards Rated Above 104 MB/s Have Limited Significance in Ordinary Use

There are two reasons: first, an overclocked card reader (that is, the Lexar reader supplied with the card, used to support its proprietary protocol) is not used; second, the theoretical upper limit of the UHS-I protocol is 104 MB/s (SDR104), and in theory no memory card can exceed that speed unless UHS-II (two rows of gold contacts) is used. However, microSD cards rarely use UHS-II; UHS-II is mainly used in standard-size SD cards (used in cameras). Although a few UHS-II microSD products exist on the market, such as the Zhiyu Catalyst series and the Sabrent Rocket series, they are relatively expensive and the choice is limited.

Therefore, any product on the market rated above the theoretical UHS-I limit that is not UHS-II usually achieves it through a non-standard protocol. **Such non-standard protocols can be supported only by the matching official card reader (which costs more and is usually bundled), and other devices do not support that rate, so it has no practical significance.**

### Using CrystalDiskMark to Test the Read/Write Speed of a Samsung BAR Plus USB 3.1 Flash Drive 64 GB

That is, the metal version.

![Samsung BAR Plus USB 3.1 Flash Drive 64 GB read/write speed](../.gitbook/assets/san1.png)

![Samsung BAR Plus USB 3.1 Flash Drive 64 GB read/write speed](../.gitbook/assets/san2.png)

## References

- Kingston Technology. SD 卡和 microSD 卡类型指南[EB/OL]. [2026-03-25]. <https://www.kingston.com/cn/blog/personal-storage/microsd-sd-memory-card-guide>. Introduces the specification categories and application scenarios of SD card types.
- Kingston Technology. SD 卡和 microSD 卡速度等级指南[EB/OL]. [2026-03-25]. <https://www.kingston.com/cn/blog/personal-storage/memory-card-speed-classes>. Explains the meaning of speed class markings and purchasing references.
- Kingston Technology. 了解 SD 卡和 microSD 卡的命名惯例和标签[EB/OL]. [2026-03-25]. <https://www.kingston.com/cn/blog/personal-storage/microsd-sd-memory-card-naming-conventions>. Explains the performance parameters represented by each field in memory card product labels.
- odinkuo. 電腦概論中的考古題，關於光碟機的倍數是指什麼[EB/OL]. [2026-03-25]. <https://www.mobile01.com/topicdetail.php?f=300&t=2126605&p=3>. Explains the optical drive speed multiplier concept and its conversion relationship to the original CD transfer rate.
- RC丸钢. 移速（MOVE SPEED）64 GB TF（MicroSD）存储卡测试[EB/OL]. [2026-03-25]. <https://www.bilibili.com/read/mobile?id=21681916>. Actual read/write speed testing and evaluation of a MOVE SPEED TF card.
- SilentNocturne. 移速这个卡虚标了，速度只有标注的二分之一[EB/OL]. [2026-03-25]. <https://post.smzdm.com/talk/p/az6o8zkr/>. Points out that the measured speed of a MOVE SPEED memory card differs substantially from its rated value.
- 远航的加菲猫. Mvespeed 移速 400G 内存卡简单测评[EB/OL]. [2026-03-25]. <https://post.smzdm.com/p/arq759g7/>. Actual capacity and performance testing of a high-capacity MOVE SPEED memory card.
- 尼奥叔叔. 移速 TF 卡翻不翻车？看来没翻（附游戏测试）[EB/OL]. [2026-03-25]. <https://post.smzdm.com/p/awzqn9z4/>. Verifies the actual experience of a MOVE SPEED TF card from the perspective of game loading.
- Western Digital. 闪迪至尊超极速移动 ™ microSDXC™ UHS-I 存储卡: 128GB[EB/OL]. [2026-03-25]. <https://www.westerndigital.com/zh-cn/products/memory-cards/sandisk-extreme-pro-uhs-i-microsd?sku=SDSQXCY-128G-ZN6MA>. See note 8: “uses patented technology.”
- 滕飞et. 存储卡也超频？实测结果非常意外[EB/OL]. [2026-03-25]. <https://mp.weixin.qq.com/s/CMioVrUx0YJbF_v7zvQMRA>. Testing found that some memory cards can run above their rated speeds under certain conditions.
- Samsung. BAR 升级版 + USB3.1 闪存盘[EB/OL]. [2026-03-25]. <https://www.samsung.com.cn/memory-storage/usb-flash-drive/usb-3-1-flash-drive-bar-plus-64gb-titanium-gray-muf-64be4-cn/>. Product specifications and performance parameters of the Samsung USB 3.1 flash drive.
- See SD Association. Capacity SD/SDHC/SDXC/SDUC[EB/OL]. [2026-04-16]. <https://www.sdcard.org/developers/sd-standard-overview/capacity-sd-sdhc-sdxc-sduc/>. This page defines the SD/SDHC/SDXC/SDUC capacity standards.
- Lexar. Lexar Professional 667x microSDXC UHS-I 产品规格[EB/OL]. [2026-04-16]. <https://resources.lexar.com/download/236/667x-microsdxc/1963/lexar-productsheet-pro-667x-microsd-en-201911.pdf>. This document is the product specification sheet for the Lexar 667x microSD card. The official Lexar 667x memory card is rated at a read speed of 100 MB/s.
- SD Association. SD Specifications[EB/OL]. [2026-04-18]. <https://www.sdcard.org/developers/sd-standard-overview/>. Definitions of SD card capacity standards and speed classes.
- B&H Photo Video. UHS-II microSDXC Memory Cards[EB/OL]. [2026-04-18]. <https://www.bhphotovideo.com/c/buy/micro-sd-cards/ci/39505/cp/13296+3496+23730+39505>. UHS-II microSD products exist.
