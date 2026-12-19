# 6.2 Installing FreeBSD with VirtualBox

Oracle VirtualBox is a Type-2 hypervisor that provides computing, storage, and network resources to virtual machines through device emulation and paravirtualization technologies. VirtualBox supports multiple virtual-disk image formats, defaulting to VDI (Virtual Disk Image) while remaining compatible with VMDK (VMware), VHD (Microsoft), and other formats. This virtualization software runs on mainstream operating systems such as Windows, macOS, Linux, and Oracle Solaris, and FreeBSD can install VirtualBox OSE through Ports as the host.

FreeBSD runs stably as a virtual machine in VirtualBox. The demonstration environment for this section is VirtualBox 7.2.8 and Windows 11 25H2.

> **Note**
>
> VirtualBox currently maintains two parallel branches: 7.1.x and 7.2.x. The 7.2 series was first released in August 2025, added Windows/Arm platform support, and is the current mainstream version; the 7.1.x series still continues to receive maintenance updates. In FreeBSD Ports, `emulators/virtualbox-ose` (6.1.x) has been marked DEPRECATED, with an expiration date of 2026-12-31; `emulators/virtualbox-ose-72` is recommended.

## Downloading VirtualBox

Visit the official website [https://www.virtualbox.org](https://www.virtualbox.org), click the `Download` button on the right of the page, and choose the installer for the corresponding platform to complete the installation.

## Installation and Setup

After VirtualBox is installed, create and configure a virtual machine in turn.

![VirtualBox Main Interface](../.gitbook/assets/virtualbox-1.png)

Select “New” in the VirtualBox main interface.

![New Virtual Machine](../.gitbook/assets/virtualbox-2.png)

Enter “FreeBSD” in the “Name” field, and the related options below will be filled in automatically.

![Setting the Virtual-Machine Name](../.gitbook/assets/virtualbox-3.png)

Allocate the memory size and number of CPUs, and enable the EFI support option.

> **Tip**
>
> It is recommended to use the UEFI boot method; Xorg can automatically recognize the graphics driver, with no need to write **/usr/local/etc/X11/xorg.conf** manually.

![Hardware Settings](../.gitbook/assets/virtualbox-4.png)

Adjust the virtual hard-disk capacity.

![Disk Size Settings](../.gitbook/assets/virtualbox-4-5.png)

Enter the virtual-machine settings.

![Virtual-Machine Settings](../.gitbook/assets/virtualbox-5.png)

Set the graphics controller to `VBoxSVGA`.

> **Warning**
>
> Do not check “Enable 3D Acceleration.” VirtualBox Guest Additions under FreeBSD do not support 3D acceleration; enabling it will cause display anomalies.

![Display Settings](../.gitbook/assets/virtualbox-5-5.png)

If needed, you can switch the virtual hard disk to an NVMe controller:

![NVMe Hard Disk](../.gitbook/assets/virtualbox-5-6.png)

Click “Start” to begin installing FreeBSD.

![FreeBSD Installation Interface](../.gitbook/assets/virtualbox-6.png)

![FreeBSD Installation Interface](../.gitbook/assets/virtualbox-7.png)

![FreeBSD Installation Interface](../.gitbook/assets/virtualbox-8.png)

After installation, you need to shut down manually and remove the installation disc in the virtual-machine settings (if a forced-release prompt appears, agree to it); otherwise the next boot still enters the installation interface.

![Ejecting the Disc After Installation](../.gitbook/assets/virtualbox-removecd.png)

The installed FreeBSD virtual-machine system:

![FreeBSD System Interface](../.gitbook/assets/virtualbox-9.png)

## Solving the Problem of Not Shutting Down Normally Under EFI

Edit the **/etc/sysctl.conf** file and add the following:

```ini
hw.efi.poweroff=0
```

Then reboot the system and shut down to restore normal. This setting disables the EFI power-off function, so the system completes shutdown through ACPI.

### References

- mib. 12.0-U8.1 -> 13.0-U2 poweroff problem & solution[EB/OL]. (2022-12-23)[2026-03-26]. <https://www.truenas.com/community/threads/12-0-u8-1-13-0-u2-poweroff-problem-solution.104813/>. Provides a solution to the FreeBSD shutdown problem under an EFI environment.
- FreeBSD Forums. EFI: VirtualBox computer non-stop after successful shutdown of FreeBSD[EB/OL]. (2022-04-28)[2026-03-26]. <https://forums.freebsd.org/threads/efi-virtualbox-computer-non-stop-after-successful-shutdown-of-freebsd.84856/>. Analyzes in detail the technical causes and the fix for the FreeBSD shutdown anomaly under VirtualBox.

## Network Settings

In terms of virtual networking, VirtualBox provides NAT, bridged (Bridged), internal network (Internal), host-only (Host-Only), and other network modes, each corresponding to a different network topology and connectivity.

### Bridged Mode

> **Tip**
>
> VirtualBox's bridged mode can achieve network intercommunication in all directions.

Bridging is a convenient way for the host and the virtual machine to intercommunicate; the virtual machine can obtain an IP address on the same network segment as the host. For example, if the host IP is **192.168.5.123**, the virtual machine IP will be **192.168.5.x**.

![Bridged Network Settings](../.gitbook/assets/virtualbox-bridge-network.png)

Make sure the network card selected as “Name(N)” in the figure above is the one currently in use; otherwise the virtual machine cannot access the network.

After setting it up, running `dhclient em0` obtains an IP address immediately. To make it valid long-term, add `ifconfig_em0="DHCP"` to **/etc/rc.conf**.

If you cannot access the Internet, set DNS to **223.5.5.5**. For the specific operation steps, see the DNS-configuration sections of this chapter.

### NAT and Host-Only Modes

Unlike VMware, in VirtualBox's default NAT mode, the host and the virtual machine cannot directly intercommunicate. The virtual machine can access the host's special address **10.0.2.2** and the services running on it, but the host cannot access the virtual machine's ports, and the networks of the virtual machines are also isolated from each other.

When bridged mode cannot take effect, you can switch to the dual-network-card scheme. If you want to control the FreeBSD system inside the virtual machine through the host (such as Windows 11), you need to configure two network cards: one in NAT mode for connecting to the Internet; the other in host-only mode for intercommunicating with the host.

First set the NAT-mode network card for the Internet connection:

![Dual-NIC Settings](../.gitbook/assets/virtualbox-dual-nic-1.png)

In the network-type drop-down list, the “Network Address Translation (NAT)” and “NAT Network” options are similar in function. Their main difference: under the “NAT Network” mode, virtual machines can intercommunicate, while under the “Network Address Translation (NAT)” mode, the networks of the virtual machines are isolated from each other.

Then set the second network card (host-only mode) for the local network:

![Host-Only Mode Settings](../.gitbook/assets/virtualbox-dual-nic-2.png)

Execute `ifconfig` to view the network status. If the second network card `em1` does not obtain an IP address, obtain it temporarily via DHCP: `dhclient em1`. To make it valid long-term, add `ifconfig_em1="DHCP"` to **/etc/rc.conf**.

![NAT and Host-Only Modes](../.gitbook/assets/virtualbox-dual-nic-3.png)

```sh
# netstat -rn -f inet | egrep 'default|10\.0\.2\.0/24|192\.168\.56\.0/24'
default            10.0.2.2           UGS             em0 # NAT network card, default gateway
10.0.2.0/24        link#1             U               em0
192.168.56.0/24    link#2             U               em1 # host-only network card, for intercommunicating with the host
```

Under this configuration, the virtual machine and the local network where the host resides cannot directly intercommunicate. You should SSH through the `em1` IP address, usually `192.168.56.X`, rather than `10.0.2.X`.

The network topology of the dual-network-card scheme is shown in the figure below:

![Network Topology of the Dual-NIC Scheme](../.gitbook/assets/two-net-cards.png)

### References

- Oracle. Network Address Translation (NAT)[EB/OL]. [2026-03-26]. <https://www.virtualbox.org/manual/topics/networkingdetails.html#network_nat>. You can also use the manual's port forwarding to connect to the network.
- Oracle Corporation. 6.3. Network Address Translation (NAT)[EB/OL]. [2026-04-04]. <https://www.virtualbox.org/manual/topics/networkingdetails.html#network_nat>. The difference between the “Network Address Translation (NAT)” and “NAT Network” options.

## Virtual-Machine Enhancement Tools

VirtualBox's virtual-machine enhancement tools (Guest Additions) are a group of drivers and system services running inside the virtual machine, providing the following support:

- Shared clipboard.
- Integrated mouse pointer.
- Host time synchronization.
- Window scaling.
- Seamless mode.

> **Note**
>
> The following commands are run inside the FreeBSD virtual machine.

### Installing the Enhancement Tools

- Install with pkg:

```sh
# pkg install virtualbox-ose-additions-72
```

- Or install with Ports:

```sh
# cd /usr/ports/emulators/virtualbox-ose-additions-72/
# make install clean
```

- After installation, you can view the enhancement tools' configuration instructions with the following command:

```sh
# pkg info -D virtualbox-ose-additions-72
```

### Service Management

After installing the enhancement tools, you need to enable the relevant services and set them to start at boot.

Enable the VirtualBox virtual-machine enhancement driver:

```sh
# service vboxguest enable
```

Enable the VirtualBox service:

```sh
# service vboxservice enable
```

Add the regular user ykla to the wheel group to obtain administrative privileges:

```sh
# pw groupmod wheel -m ykla
```

If the ntpd(8) time service is used, you should disable host time synchronization and add the following to **/etc/rc.conf**:

```ini
vboxservice_flags="--disable-timesync"
```

### Desktop Preview

In a Wayland environment, because the corresponding DRM/KMS driver support is lacking, the desktop functionality is temporarily unavailable. The following demonstrates installing and starting KDE under X11 in the virtual machine:

![FreeBSD System Interface](../.gitbook/assets/virtualbox-kde.png)

Functions such as window scaling and seamless mouse switching all work normally.

![FreeBSD System Interface](../.gitbook/assets/virtualbox-kde2.png)

Video playback is fairly smooth, but the default volume is low; you can appropriately raise the system volume.

### Shared Folders

Shared folders are used to transfer files between the host and the virtual machine, and can be mounted and accessed through the `mount_vboxvfs` command. The following example creates a shared folder **C:\Users\ykla\\** in the VirtualBox graphical interface and mounts it at **/mnt/bsdboxshare** inside the virtual machine:

![Editing a Shared Folder](../.gitbook/assets/virtualbox-file.png)

Note that the “Folder Name” is the file name that the operating system (the FreeBSD virtual machine) will see, and it must not contain spaces.

View the folder to be mounted in the FreeBSD virtual machine:

```sh
$ dmesg | grep -i VBOXVFS
VBOXVFS[1]: sfprov_mount: path: [ykla]
```

The command to mount the shared folder in the FreeBSD virtual machine is as follows:

```sh
# mkdir -p /mnt/bsdboxshare # create the shared-folder mount point
# mount_vboxvfs -w ykla /mnt/bsdboxshare # mount the shared folder ykla in writable mode
```

List the contents of the shared folder:

```sh
# ls /mnt/bsdboxshare/

……(other output omitted)……

/mnt/bsdboxshare/SendTo/
/mnt/bsdboxshare/SiYuan/
/mnt/bsdboxshare/Templates/
```

## Troubleshooting and Loose Ends

### The Mouse Is Captured Inside the Virtual-Machine Window and Cannot Move Out

Press the right `Ctrl` key to release the mouse (there is a `Ctrl` key on the left and right of the keyboard by default). If you need to restore the screen because of auto-scaling or cannot find the menu bar, press `Home` + the right `Ctrl`.

> **Tip**
>
> On a standard 108-key keyboard, the `Home` key is located below the `Scroll Lock` key.

### UEFI Firmware Settings

Press the `Esc` key repeatedly at boot to enter the UEFI firmware setup interface of the VirtualBox virtual machine.
