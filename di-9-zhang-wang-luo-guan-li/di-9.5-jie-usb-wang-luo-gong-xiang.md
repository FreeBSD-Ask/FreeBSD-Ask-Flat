# 9.5 USB Network Tethering

## Overview

USB network tethering is a technique that shares a mobile device's (such as a smartphone or tablet) wide-area-network (WAN) connection with a computer system through the Universal Serial Bus (USB) physical layer.

The following configuration method has been tested and verified on a Redmi Note 12 5G; it supports Android devices and iOS devices up to the iPhone 13 (iPhone 14 and later models are temporarily unavailable because of NCM protocol compatibility issues; see the explanation of the Apple device driver below).

### The Traffic Characteristics of Wi-Fi Tethering

Some Android phones (such as the Google Pixel 3 and later models) can share their network with FreeBSD after Wi-Fi is turned on and mobile data is turned off. This function works by forwarding the phone's already-established Wi-Fi connection to FreeBSD through the USB interface, producing no mobile-data traffic.

![USB Network Tethering](../.gitbook/assets/tethering.png)

An Android device that has obtained root privileges can also share the phone's VPN connection with a FreeBSD device through a data cable. For the relevant software, see [VPN hotspot](https://github.com/mygod/vpnhotspot); for usage, see [Sharing a V2Ray proxy by creating a Wi-Fi hotspot](https://www.sainnhe.dev/post/v2ray-hotspot/).

## Loading the Kernel Modules

First you need to load the corresponding kernel module so that the system can recognize the USB tethering device (if it is not loaded by default).

### The Generic Android Device Driver

General Android devices use the Remote Network Driver Interface Specification (RNDIS) protocol, and the following kernel module needs to be loaded:

```sh
# kldload if_urndis
```

This command loads the USB RNDIS network driver, enabling the system to recognize Android devices using the RNDIS protocol.

### The Apple Device Driver

Apple iPhone/iPad devices need the following kernel module loaded:

```sh
# kldload if_ipheth
```

This command loads the iPhone/iPad Ethernet network driver, enabling the system to recognize the USB tethering function of iOS devices. After loading succeeds, the system usually creates a network interface like `ue0`.

> **Note**
>
> Since the iPhone 14 series, Apple has switched the USB tethering protocol from traditional IP-over-USB to the NCM protocol. FreeBSD's if_ipheth driver currently does not support NCM mode, and the if_cdce driver also has compatibility problems with Apple's NCM implementation (Apple's NCM implementation does not fully conform to the standard), which may make the connection unavailable. As of the end of 2025, there is no complete solution to this problem.

### The Newer Android Device Driver (CDC NCM)

Since the Google Pixel 6 series (2021), Google has switched Android's native USB tethering protocol from RNDIS to the Network Control Model (NCM), and newer devices from some other manufacturers have gradually followed suit. Such devices need the following kernel module loaded:

```sh
# kldload if_cdce
```

This command loads the USB CDC ECM/NCM network driver, enabling the system to recognize Android devices using the NCM protocol. After loading succeeds, the system usually creates a network interface like `ue0`.

## Persisting the Driver-Loading Mechanism

If you need the above modules to be loaded automatically at system boot, choose the corresponding entry according to the device type and write it into the **/boot/loader.conf** file:

```ini
if_urndis_load="YES"  # set the USB RNDIS network driver to load automatically at boot
if_cdce_load="YES"    # set the USB CDC ECM/NCM network driver to load automatically at boot
if_ipheth_load="YES"  # set the iPhone/iPad Ethernet driver to load automatically at boot
```

After editing, save the file and restart the system to make the changes take effect.

## Physical Connection and Enabling Tethering

After loading the required kernel modules, connect the USB data cable between the FreeBSD system and the mobile device, then enable USB tethering on the mobile device. The specific way to enable it varies by device brand and system version; the relevant option is usually found in the mobile device's “Settings,” “Network,” or “Personal Hotspot” menu. Note that some Android devices may need USB debugging enabled first before they recognize USB tethering devices (most modern Android devices do not need this step); iOS devices may need you to confirm trusting the computer in the pop-up dialog for it to work properly.

## Obtaining an IP Address

After the mobile device enables USB tethering, the FreeBSD system automatically creates the corresponding network interface, usually named `ue0`; you can confirm the actual interface name with the `ifconfig` command. After confirming the interface name, obtain an IP address for it through DHCP:

```sh
# dhclient ue0
```

This command sends a DHCP request for the `ue0` interface, obtaining network configuration parameters such as the IP address, subnet mask, default gateway, and DNS server from the mobile device. After obtaining it successfully, you can use the `ifconfig ue0` command to view the assigned IP address.

## References

- FreeBSD Project. if_urndis -- USB Remote NDIS Ethernet device[EB/OL]. [2026-04-14]. <https://man.freebsd.org/cgi/man.cgi?query=if_urndis&sektion=4>. The USB RNDIS network device driver manual page, for Android USB tethering.
- FreeBSD Project. if_cdce -- Communication Device Class Ethernet device[EB/OL]. [2026-04-14]. <https://man.freebsd.org/cgi/man.cgi?query=if_cdce&sektion=4>. The USB CDC Ethernet device driver manual page.
- FreeBSD Project. if_ipheth -- Apple iPhone USB Ethernet device[EB/OL]. [2026-04-14]. <https://man.freebsd.org/cgi/man.cgi?query=if_ipheth&sektion=4>. The iPhone USB tethering driver manual page.
- FreeBSD Project. dhclient -- Dynamic Host Configuration Protocol client[EB/OL]. [2026-04-14]. <https://man.freebsd.org/cgi/man.cgi?query=dhclient&sektion=8>. The DHCP client manual page, describing automatic IP-address configuration.
- FreeBSD Project. ifconfig -- configure network interface parameters[EB/OL]. [2026-04-14]. <https://man.freebsd.org/cgi/man.cgi?query=ifconfig&sektion=8>. The manual page of the network-interface configuration tool.
- FreeBSD Project. loader.conf -- kernel and module configuration[EB/OL]. [2026-04-14]. <https://man.freebsd.org/cgi/man.cgi?query=loader.conf&sektion=5>. The manual page of the kernel module loading configuration-file format.
