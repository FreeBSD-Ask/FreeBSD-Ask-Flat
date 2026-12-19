# 6.4 Installing FreeBSD Based on Apple M1 and Parallels Desktop

In the environment of macOS 15.7.3 and Parallels Desktop 26.3.3 (57507), FreeBSD 16.0's graphical interface, keyboard, and mouse all work normally.

> **Warning**
>
> This section is based on Apple M1, so you should choose the FreeBSD of the aarch64 architecture.

## Configuring the Virtual Machine

Once the environment is ready, install FreeBSD. The figure below shows the new page; check “Install Windows, Linux or macOS from an image file,” then confirm and continue.

![New](../.gitbook/assets/parallels-1.png)

Click “Continue without a source,” then confirm and continue.

![Continue without a source](../.gitbook/assets/parallels-2.png)

On the “Please select your operating system” screen, select “Other”.

![Please select your operating system](../.gitbook/assets/parallels-3.png)

Preview the operating-system type, then confirm and continue.

![Preview the operating-system type](../.gitbook/assets/parallels-3-2.png)

On the “Name and Location” page, you can adjust the settings. Check “Customize settings before installation,” then confirm and continue.

![Name and Location](../.gitbook/assets/parallels-3-3.png)

After entering the configuration page, you can adjust the various settings.

![Name and Location](../.gitbook/assets/parallels-3-4.png)

Select the “Hardware” tab at the top, select “CD/DVD” in the left sidebar, and in the “Source” field on the right select the downloaded FreeBSD image.

![CD/DVD](../.gitbook/assets/parallels-4.png)

After previewing the virtual-machine configuration, click Continue.

![CD/DVD](../.gitbook/assets/parallels-4-1.png)

> **Tip**
>
> Parallels Desktop's default settings are usually sufficient; it uses UEFI boot by default, with no need to adjust the hardware configuration.

## Installing FreeBSD

Begin installing the FreeBSD system.

![Installing the FreeBSD System](../.gitbook/assets/parallels-8.png)

A preview of the effect after installing the desktop environment:

![Desktop Interface](../.gitbook/assets/parallels-9.png)

After installing the desktop environment, the system runs normally, but the resolution cannot be adjusted.

## Verifying CPU Usage

After manually installing the Port **sysutils/htop** and observing, CPU usage is normal, with no additional adjustment needed.

![htop](../.gitbook/assets/parallels-10.png)
