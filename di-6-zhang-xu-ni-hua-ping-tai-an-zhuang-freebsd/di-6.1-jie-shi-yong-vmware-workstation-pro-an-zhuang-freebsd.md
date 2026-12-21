# 6.1 Installing FreeBSD with VMware Workstation Pro

VMware Workstation Pro is a Type-2 hypervisor that runs on top of a host operating system and virtualizes the x86 instruction set through binary translation and hardware-assisted virtualization (based on Intel VT-x or AMD-V technology).

> **Tip**
>
> Since November 11, 2024, Broadcom has made VMware Workstation Pro free for all users (personal, educational, and commercial), with no license key required. When installing, just choose the free edition on the license-key screen. The free policy applies to Workstation Pro 17.5.2 and later.

## Video Tutorials

The following video tutorials demonstrate installing VMware Workstation Pro 17 on Windows 11:

FreeBSD Chinese Community. 001-Windows 11 Installs VMware 17[EB/OL]. [2026-04-04]. <https://www.bilibili.com/video/BV1Qji2YLEgS>.

## Downloading the Image

Before starting the installation, download the FreeBSD installation medium image first.

> **Tip**
>
> Virtual machines can also use the official FreeBSD-built [virtual-machine images](https://download.freebsd.org/releases/VM-IMAGES/15.0-RELEASE/amd64/Latest/). These images are preconfigured and need manual resizing when used; the file system can be UFS or ZFS.
>
> Virtual machines usually use ISO optical-disc images such as `FreeBSD-15.0-RELEASE-amd64-disc1.iso`, but `FreeBSD-15.0-RELEASE-amd64-memstick.img` is not only for USB drives; it can also be used in virtual machines. For the specific usage, see the other chapters.

## Configuring the Virtual Machine

After the image is downloaded, create a new virtual machine in VMware Workstation Pro.

![VMware Installing FreeBSD](../.gitbook/assets/vmware-1.png)

![VMware Installing FreeBSD](../.gitbook/assets/vmware-2.png)

![VMware Installing FreeBSD](../.gitbook/assets/vmware-3.png)

Be sure to choose “Install operating system later”; otherwise it may cause boot problems.

![VMware Installing FreeBSD](../.gitbook/assets/vmware-4.png)

Choose “Other,” then choose FreeBSD.

> **Tip**
>
> In a test environment, choosing another operating-system type also boots normally, but to keep the configuration consistent and avoid potential compatibility problems, FreeBSD is recommended. For older FreeBSD versions, older VMware Tools (the closed-source version) may have compatibility problems.

![VMware Installing FreeBSD](../.gitbook/assets/vmware-5.png)

A virtual machine usually occupies a large amount of disk space. If you do not want the system disk (such as the `C` drive) to run short, adjust the virtual machine's storage location yourself.

![VMware Installing FreeBSD](../.gitbook/assets/vmware-6.png)

Adjust the maximum size of the virtual disk according to your actual needs. The default may be too small. If you want to install a graphical desktop environment, it is recommended to allocate at least 20 GB of disk space.

![VMware Installing FreeBSD](../.gitbook/assets/vmware-7.png)

![VMware Installing FreeBSD](../.gitbook/assets/vmware-8.png)

![VMware Installing FreeBSD](../.gitbook/assets/vmware-9.png)

The default 256 MB of memory is enough to boot the system, but it is not suitable for everyday use. The minimum recommended configuration is 512 MB.

![VMware Installing FreeBSD](../.gitbook/assets/vmware-10.png)

The default 1 CPU core can boot, but for better performance, adjust it according to the host's resources.

![VMware Installing FreeBSD](../.gitbook/assets/vmware-11.png)

At “Use ISO image file,” click “Browse,” find and select the downloaded `FreeBSD-15.0-RELEASE-amd64-disc1.iso` file.

![VMware Installing FreeBSD](../.gitbook/assets/vmware-12.png)

> **Tip**
>
> Testing shows that FreeBSD also supports the VMware graphics driver in a UEFI environment.

> **Warning**
>
> FreeBSD Bug 250580 – VMware UEFI guests crash in virtual hardware after r366691[EB/OL]. (2020-10-24)[2026-04-04]. <https://bugs.freebsd.org/bugzilla/show_bug.cgi?id=250580>. FreeBSD 11-RELEASE/12-RELEASE may fail to boot under VMware's UEFI environment. Testing shows that FreeBSD 13.0-RELEASE boots normally.

![VMware Installing FreeBSD](../.gitbook/assets/vmware-13.png)

![VMware Installing FreeBSD](../.gitbook/assets/vmware-14.png)

![VMware Installing FreeBSD](../.gitbook/assets/vmware-15.png)

## Network Settings

Use NAT mode (the default setting). If the virtual machine cannot communicate with the host (the physical machine), open VMware's “Edit” menu, choose “Virtual Network Editor,” and click “Restore Defaults” until the configuration returns to normal.

> **Note**
>
> Testing shows that in bridged mode, the file-transfer speed between the virtual machine and the host is low.

> **Tip**
>
> If “Restore Defaults” does not work and the list of network adapters is abnormal (for example, there is always only a single mode), you can try manually configuring the network as shown in the figure below.

> **Warning**
>
> NAT mode's “Name” is bound to the `VMware Network Adapter VMnet8` in the host's `Control Panel\Network and Internet\Network Connections`; the default binding is `8`. In other words, NAT mode's “Name” must by default be set to `VMnet8` as shown below, otherwise the virtual machine will have no network.
>
> ![VMware Network on FreeBSD](../.gitbook/assets/vmware-nat-vmnet8.png)

![VMware Network on FreeBSD](../.gitbook/assets/vmware-network-1.png)

Usually no manual setting is needed. If the network interface inside the virtual machine keeps reporting `no link`, try restarting the host, then open VMware's Virtual Network Editor and perform “Restore Defaults” again (manual configuration is not recommended and may not work).

If you cannot connect to the network, try setting the DNS server inside the virtual machine to **223.5.5.5**. For other network configuration methods, see the other sections of this chapter.

If after configuring bridged mode you still cannot obtain an IP address via DHCP, try changing the network adapter's “Bridged to” option from “Automatic” to the physical network card the host is currently using.

![VMware Network on FreeBSD](../.gitbook/assets/vmware-network-2.png)

## Virtual-Machine Enhancement Tools and Graphics Drivers

open-vm-tools, the open-source implementation of VMware's paravirtualized drivers, provides shared folders, clipboard sharing, time synchronization, and other functions through proprietary protocols such as HGFS (Host-Guest File System), improving the virtual machine's I/O performance and user experience.

To achieve good integration between the virtual machine and the host, install xf86-video-vmware (the VMware graphics driver) and xf86-input-vmmouse (the VMware virtual mouse driver). The pkg commands are:

```sh
# pkg install xf86-video-vmware open-vm-tools xf86-input-vmmouse
```

Or compile and install with the Ports system:

```sh
# cd /usr/ports/x11-drivers/xf86-video-vmware/ && make install clean
# cd /usr/ports/emulators/open-vm-tools/ && make install clean
# cd /usr/ports/x11-drivers/xf86-input-vmmouse/ && make install clean
```

> **Note**
>
> If you do not need graphical-interface support, you can install the version without an X11 dependency (still the Port `emulators/open-vm-tools`):
>
> ```sh
> # pkg install open-vm-tools-nox11
> ```

After installation, the virtual machine's screen usually adapts automatically without extra configuration.

> **Note**
>
> The driver must be installed even in a Wayland environment.

> **Tip**
>
> If the screen displays abnormally (too large), try the following: edit the virtual machine's settings → Hardware → Display → Monitor → Specify monitor settings → Maximum resolution of any monitor, and set it to the host's resolution or slightly below. For the specific steps, see the troubleshooting section.

### Mouse Integration: Freely Switching the Mouse Between Host and Virtual Machine

Install the graphics driver and the virtual-machine enhancement tools first.

```sh
# service moused enable        # enable the moused service and write it to the system configuration
# Xorg -configure             # generate the default Xorg configuration file
# mv /root/xorg.conf.new /usr/local/etc/X11/xorg.conf.d/xorg.conf  # install the Xorg configuration file
```

Related file structure:

```sh
/
├── root/
│   └── xorg.conf.new # the generated default Xorg configuration file
└── usr/
    └── local/
        └── etc/
            └── X11/
                └── xorg.conf.d/
                    └── xorg.conf # the finally installed Xorg configuration file
```

Edit the **/usr/local/etc/X11/xorg.conf.d/xorg.conf** file and modify the following section (leaving the rest unchanged):

```ini
Section "ServerLayout"
        Identifier     "X.org Configured"
        Screen          0  "Screen0" 0 0
        InputDevice    "Mouse0" "CorePointer"
        InputDevice    "Keyboard0" "CoreKeyboard"
        Option          "AutoAddDevices" "Off"  # forbid Xorg from automatically adding input devices
EndSection

…………(part omitted)…………

Section "InputDevice"
      Identifier  "Mouse0"
      Driver      "vmmouse"  # use the VMware virtual mouse driver
      Option      "Protocol" "auto"
      Option      "Device" "/dev/sysmouse"
      Option      "ZAxisMapping" "4 5 6 7"
EndSection

…………(part omitted)…………
```

## Shared Folders

Install the virtual-machine enhancement tools (Open VM Tools) first.

### Setting Up a Shared Folder on the Physical Machine

![FreeBSD VMware Shared Folder](../.gitbook/assets/vmware-shared-folder-1.png)

> **Note**
>
> In this example, the virtual-machine name shows as “Windows 11” because that virtual machine is configured as a Windows 11 and FreeBSD dual-boot setup; this is normal.

List the currently available VMware shared folders:

```sh
# vmware-hgfsclient
123pan
```

### Loading the fuse Module

Add the following to the **/boot/loader.conf** file:

```sh
fusefs_load="YES"
```

This loads the fusefs kernel module at system boot.

Related file structure:

```sh
/
├── boot/
│   └── loader.conf    # the system boot-load configuration file
├── etc/
│   └── fstab          # the file-system mount configuration
└── mnt/
    └── hgfs/          # the VMware shared-folder mount point
```

### Mounting

#### Manual Mounting

> **Note**
>
> Replace `123pan` in the following commands with the shared-folder name set in VMware.

Mount the VMware shared directory `123pan` at **/mnt/hgfs**:

```sh
# vmhgfs-fuse .host:/123pan /mnt/hgfs
```

#### Automatic Mounting

Edit the **/etc/fstab** file. Add the following mount entry (replace `123pan` with the actual shared-folder name):

```sh
.host:/123pan      /mnt/hgfs    fusefs  rw,mountprog=/usr/local/bin/vmhgfs-fuse,allow_other,failok 0 0
```

The system will automatically mount the VMware shared directory.

Mount all unmounted file systems in fstab and check for errors (no error output means it is normal); a wrong configuration may prevent the system from booting normally:

```sh
# mount -al
```

### Viewing the Shared Folders

List the contents of the mounted VMware shared folders:

```sh
# ls /mnt/hgfs/
Downloads
# ls /mnt/hgfs/Downloads/
零跑
```

![FreeBSD VMware Shared Folder](../.gitbook/assets/vmware-shared-folder-2.png)

The file contents are identical.

### References

- MaRcOGO. Solving the Problem of VMware Shared Folders on Ubuntu[EB/OL]. (2022-07)[2026-03-26]. <https://www.cnblogs.com/MaRcOGO/p/16463460.html>. Introduces how to configure VMware shared folders.
- FreeBSD Forums. fuse: failed to open fuse device[EB/OL]. [2026-03-26]. <https://forums.freebsd.org/threads/fuse-failed-to-open-fuse-device.44544/>. Resolves the problem of the fuse device not opening (such as `fuse: failed to open fuse device: No such file or directory`), providing a key reference for configuring shared folders.
- FreeBSD Forums. VMware shared folders[EB/OL]. [2026-03-26]. <https://forums.freebsd.org/threads/vmware-shared-folders.10318/>. Details the specific method for mounting VMware shared folders under FreeBSD.

## Troubleshooting and Loose Ends

When installing and running FreeBSD with VMware, you may encounter the following problems.

> **Note**
>
> Remotely connecting to another Windows desktop through Windows Remote Desktop or other XRDP tools, then operating FreeBSD through the VMware virtual machine running on it, may cause mouse anomalies. This is normal.

- Every time you enter the graphical interface, the window enlarges abnormally.

Adjusting the virtual machine's maximum resolution resolves the problem.

![VMware Installing FreeBSD](../.gitbook/assets/vmware-16.png)

Hardware → Display → Monitor → Specify monitor settings → Maximum resolution of any monitor (M); changing it from the default maximum of `2560 x 1600` (2.5K / WQXGA) to another, smaller value also works; you can also customize a value.

- No sound

Because the default volume is low, if there is still no sound after loading the sound card, turn the volume to the maximum and test again.
