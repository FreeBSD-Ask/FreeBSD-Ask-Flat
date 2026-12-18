# 5.3 Installation Troubleshooting

The most common blocking problems during installation include being unable to reach the installation interface, partition-table errors, and lost boot capability. This section gives troubleshooting steps and recovery methods for each.

## Unable to Reach the Installation Interface

If you cannot reach the installation interface, first distinguish between a virtual-machine environment and a physical-machine environment, then troubleshoot each separately.

If it is a virtual machine, check the virtual-machine configuration.

If it is a physical machine, check the following items in order:

- Is the computer a standard personal computer?
- Is the processor brand Intel or AMD?
- Has Secure Boot been disabled in the BIOS?
- Was the image downloaded from <https://www.freebsd.org>?
- Was the latest RELEASE image downloaded?
- Is the downloaded image file's extension `img` (USB device) or `iso` (optical-disc image)?
- Did the image checksum (SHA-256) pass?
- Does the downloaded image contain the string `amd64` (standard personal computer)?
  - Make sure it is `amd64` (for standard x86 personal computers) and **not** `arm64` (for ARM-architecture devices such as Raspberry Pi and other embedded platforms).
- Is the USB drive a fake-capacity drive (a product with a falsified capacity)?
- Was the Ventoy tool used?
  - If Ventoy - a multi-boot USB drive creation tool <https://www.ventoy.net/cn/index.html> cannot boot, try burning with Rufus - Create bootable USB drives the easy way <https://rufus.ie/zh/> instead.

If problems persist, first ask on the official FreeBSD forum <https://forums.freebsd.org/> in English; if you get no answer, submit a bug as directed in the other chapters.

## After Rebooting, You Enter the Installer Again

When you reboot the system after finishing the installation, you may enter the installer again; in that case, check the boot device.

If it is a virtual machine, manually eject or disconnect the automatic connection of the virtual DVD drive, then reboot. If it is a physical machine, remove the USB drive or eject the installation disc, then reboot.

## Several ACPI-Related Error Messages at Boot

> **Warning**
>
> Some articles suggest disabling ACPI. That approach lacks a technical basis on modern hardware, and disabling ACPI may prevent the system from booting normally or limit functionality. ACPI is closely tied to power-state management, device power saving, and multiprocessor support; the option to disable ACPI should be regarded as a legacy feature.

If ACPI error messages appear, in most cases they do not affect normal operation. They can usually be resolved by updating the motherboard BIOS or firmware. In rare cases, it may be necessary to patch the SSDT (Secondary System Description Table) and DSDT (Differentiated System Description Table).

Some manufacturers recommend upgrading the motherboard BIOS/firmware only when necessary. The upgrade process **may** go wrong (for example, an unexpected power failure), leaving the BIOS firmware incomplete and causing the computer to malfunction.

## Boot Hangs on Some Service

When installing an older version, the system boot may stay for a long time on services such as sendmail; when a static IP address needs to be configured, the system may instead keep trying DHCP.

In this case, try pressing **Ctrl** + **C** to interrupt that service, allowing the system to continue booting.

### References

- FreeBSD Project. FreeBSD 14.0-RELEASE Release Notes[EB/OL]. [2026-04-17]. <https://www.freebsd.org/releases/14.0R/relnotes/>. From FreeBSD 14.0, the default mail transfer agent (MTA) was replaced from sendmail with dma (DragonFly Mail Agent); sendmail no longer starts by default, resolving the boot-hang problem of older versions.
