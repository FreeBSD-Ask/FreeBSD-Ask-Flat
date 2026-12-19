# 6.3 Installing FreeBSD with Hyper-V

Hyper-V is an enterprise-class hypervisor developed by Microsoft (Microsoft) for Windows and Windows Server, and is a built-in component of the system. This section introduces the complete flow of installing and configuring FreeBSD in Hyper-V.

## An Introduction to Hyper-V

A hypervisor is software that creates and runs virtual machines, allowing multiple operating systems to run simultaneously on the same computer. By the theoretical classification of virtualization technology, Hyper-V belongs to the Type-1 architecture, in which the virtualization layer directly manages hardware resources.

A comparison of the two architectures, Type-1 and Type-2, is as follows:

```sh
Type-1 (bare-metal, such as Hyper-V, ESXi):
  ┌─────────────────────────────┐
  │       VM          VM        │
  ├──────────────┬──────────────┤
  │   Hypervisor (virtualization layer)   │
  ├─────────────────────────────┤
  │           Hardware           │
  └─────────────────────────────┘

Type-2 (hosted, such as VMware Workstation, VirtualBox):
  ┌─────────────────────────────┐
  │       VM          VM        │
  ├──────────────┬──────────────┤
  │   Hypervisor (virtualization layer)   │
  ├─────────────────────────────┤
  │         Host OS              │
  ├─────────────────────────────┤
  │           Hardware           │
  └─────────────────────────────┘
```

Hyper-V is divided into two virtual-machine architectures: Gen 1 (first generation) and Gen 2 (second generation), which differ in hardware support and boot method. The difference between Gen 1 and Gen 2 is shown in the following table:

| Hyper-V generation | Disk | Boot method |
| ------------------ | ---- | ----------- |
| Gen 1 | IDE + SCSI | Supports only MBR |
| Gen 2 | SCSI only | Supports only UEFI (including Secure Boot and PXE support) |

The virtual machine created quickly by default is a Gen 2 architecture.

> **Note**
>
> It is recommended to disable Secure Boot when using Gen 2. The FreeBSD boot loader is not signed by Microsoft and cannot pass verification directly under Hyper-V's default Secure Boot configuration. FreeBSD provides the uefisign(8) tool for users to manually sign boot components to achieve Secure Boot, but it requires manually configuring keys and is not yet usable out of the box. If you do not know how to sign manually, disable Secure Boot before installation.

FreeBSD implements integration support for Hyper-V through the following kernel modules:

| Module | Function |
| ------ | -------- |
| `hv_utils` | Provides integration functions such as time synchronization, heartbeat detection, and shutdown notification |
| `hv_vmbus` | Implements the Hyper-V virtual bus, the foundation for the other Hyper-V device drivers |
| `hv_netvsc` | Provides a network paravirtualized driver (high-performance network communication) |
| `hv_storvsc` | Provides a storage paravirtualized driver (virtual-disk I/O support) |

## Test Environment

This section is tested and demonstrated based on the following software and hardware environment; the experimental results are affected by the environment.

| Item | Version/configuration |
| ---- | --------------------- |
| Operating system | Windows 11 24H2 Professional |
| FreeBSD | 15.0-RELEASE |
| Hyper-V version | 10.0.26100.7019 |
| Virtual-machine generation | Second generation |

## Installing Hyper-V

> **Note**
>
> Hyper-V is not supported on Windows Home edition or Chinese Home edition.

Enable the Hyper-V feature component in the Windows system. Right-click the Windows logo and choose “Terminal (Administrator)” or “Windows PowerShell (Administrator)” from the pop-up menu. Enter the following command:

```powershell
PS C:\WINDOWS\system32> DISM /Online /Enable-Feature /All /FeatureName:Microsoft-Hyper-V
```

The output is as follows:

```powershell
Deployment Image Servicing and Management tool
Version: 10.0.26100.5074

Image Version: 10.0.26200.8246

Enabling one or more features
[==========================100.0%==========================]
The operation completed successfully.
```

The system will prompt you to restart; Hyper-V is installed during the restart.

![Hyper-V](../.gitbook/assets/hyperv-1.png)

## Creating a Virtual Machine

After Hyper-V installation is complete, create a virtual machine. Right-click the host name in the Hyper-V Manager and choose “New” → “Virtual Machine”.

![Hyper-V](../.gitbook/assets/hyperv-2.png)

Click “Next”.

![Hyper-V](../.gitbook/assets/hyperv-3.png)

Set a name for the virtual machine; this example uses “FreeBSD 15.0-RELEASE”; you can also customize the virtual machine's storage path. Then click “Next”.

![Hyper-V](../.gitbook/assets/hyperv-4.png)

Choose “Second Generation”. Then click “Next”.

![Hyper-V](../.gitbook/assets/hyperv-generation-select.png)

Allocate the memory size, then click “Next”.

![Hyper-V](../.gitbook/assets/hyperv-5.png)

Configure the network: in the drop-down list choose “Default Switch”, then click “Next”.

![Hyper-V](../.gitbook/assets/hyperv-6.png)

Specify the name, size, and storage location of the virtual hard disk, then click “Next”.

![Hyper-V](../.gitbook/assets/hyperv-7.png)

Click “Install an operating system from a bootable image file,” then click “Browse” to find and select the downloaded **FreeBSD-15.0-RELEASE-amd64-dvd1.iso** file, then click “Next”.

![Hyper-V](../.gitbook/assets/hyperv-8.png)

Preview it; once confirmed correct, click “Finish”.

![Hyper-V](../.gitbook/assets/hyperv-9.png)

## Adjusting the Virtual-Machine Configuration

After the virtual machine is created, select the new virtual machine “FreeBSD 15.0-RELEASE” and click “Settings…” at the lower right to adjust some settings.

![Hyper-V Settings](../.gitbook/assets/hyperv-10.png)

Be sure to disable Secure Boot (see the note above); otherwise you cannot boot the installer from the installation medium. Click “Hardware,” select “Security,” and in the right sidebar uncheck “Enable Secure Boot”.

![Hyper-V Secure Boot](../.gitbook/assets/hyperv-11.png)

The Guest Service Interface is part of the Hyper-V integration services and is used to copy files between the host and the virtual machine. Time synchronization is handled by a separate Time Synchronization Service. Its role is detailed in the references. Click “Management,” then click “Integration Services,” and in the right sidebar check “Guest services”.

![Hyper-V Guest Services](../.gitbook/assets/hyperv-12.png)

You can choose to turn off “Use automatic checkpoints” (that is, turn off the automatic-snapshot function) to save space and time; its role is detailed in the references. Click “Management,” then click “Checkpoint,” and in the right sidebar uncheck “Enable checkpoints”.

![Hyper-V Checkpoints](../.gitbook/assets/hyperv-16.png)

## Installing FreeBSD in Hyper-V

After adjusting the virtual-machine settings, prepare to install the FreeBSD system. Start the virtual machine “FreeBSD 15.0-RELEASE”:

![Hyper-V](../.gitbook/assets/hyperv-13.png)

Install FreeBSD according to the prompts.

![Hyper-V](../.gitbook/assets/hyperv-14.png)

After installation, you must eject the DVD manually: click “Media,” then click “DVD Drive,” and select “Eject FreeBSD-15.0-RELEASE-amd64-dvd1.iso.” Otherwise the next boot returns to the installation interface.

Boot the new system:

![Hyper-V](../.gitbook/assets/hyperv-15.png)

If it cannot boot because of the boot order (you need to wait for a while on the IPv4 screen), try adjusting in the settings: click “Hardware,” select “Firmware,” in the right sidebar check “Hard Drive,” select “Move Up,” and put it at the top. In this way you can boot the FreeBSD virtual machine directly.

![Hyper-V](../.gitbook/assets/hyperv-15-1.png)

## Desktop Environment

After installation, test the basic functions of the virtual machine.

Both the mouse and keyboard work normally and can switch seamlessly between the host and the virtual machine, but the virtual-machine desktop resolution cannot adapt automatically.

You can connect via SSH to the IP address assigned to the default network interface “hn0”.

![Hyper-V](../.gitbook/assets/hyperv-summary.png)

Because Hyper-V's Enhanced Session Mode does not yet support FreeBSD, the audio-redirection function is unavailable.

Before deleting the virtual machine, you must shut down the virtual machine first.

## References

- Microsoft. Install Hyper-V[EB/OL]. (2025-05-23)[2026-04-04]. <https://learn.microsoft.com/zh-cn/windows-server/virtualization/hyper-v/get-started/install-hyper-v?tabs=powershell&pivots=windows>. Points out that Hyper-V virtualization is not supported on the Home edition.
- Microsoft. Hyper-V virtualization in Windows Server and Windows[EB/OL]. [2026-03-26]. <https://learn.microsoft.com/zh-cn/windows-server/virtualization/hyper-v/overview>. Microsoft's official explanation of Hyper-V, detailing the Hyper-V virtualization architecture and features.
- Microsoft. Install Hyper-V on Windows[EB/OL]. [2026-03-26]. <https://learn.microsoft.com/zh-cn/virtualization/hyper-v-on-windows/quick-start/enable-hyper-v>. Microsoft's official tutorial, providing multiple methods to enable Hyper-V.
- Microsoft. Hyper-V integration services[EB/OL]. [2026-03-26]. <https://learn.microsoft.com/zh-cn/virtualization/hyper-v-on-windows/reference/integration-services>. Details the functions and configuration of Hyper-V integration services.
- Microsoft. Use checkpoints to restore a virtual machine to a previous state[EB/OL]. [2026-03-26]. <https://learn.microsoft.com/zh-cn/virtualization/hyper-v-on-windows/user-guide/checkpoints?source=recommendations&tabs=hyper-v-manager%2Cpowershell>. Introduces how to create and use Hyper-V checkpoints.
- Microsoft. Choose between standard checkpoints and production checkpoints in Hyper-V[EB/OL]. [2026-03-26]. <https://learn.microsoft.com/zh-cn/windows-server/virtualization/hyper-v/manage/choose-between-standard-or-production-checkpoints-in-hyper-v>. Compares the differences and suitable scenarios of standard and production checkpoints.
- nanorkyo. FreeBSD13 を Hyper-V 環境 にインストールしてみた 所感[EB/OL]. [2026-03-26]. <https://qiita.com/nanorkyo/items/d33e1befd4eb9c004fcd>. Provides installation experience and tips for FreeBSD under a Hyper-V environment.
- FreeBSD Foundation. FreeBSD UEFI Secure Boot[EB/OL]. [2026-04-17]. <https://freebsdfoundation.org/freebsd-uefi-secure-boot/>. A technical explanation of FreeBSD Secure Boot, elaborating the relationship between boot-loader signing and UEFI firmware verification.
