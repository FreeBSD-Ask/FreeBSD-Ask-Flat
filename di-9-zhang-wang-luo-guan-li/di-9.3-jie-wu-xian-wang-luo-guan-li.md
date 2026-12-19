# 9.3 Wireless Network Management

FreeBSD supports a variety of wireless network adapters and authentication methods.

> **Tip**
>
> “Wi-Fi” is not an abbreviation of any word. The term is a registered trademark of the [Wi-Fi Alliance](https://www.wi-fi.org/) and carries no extended meaning such as “Wireless Fidelity.” (Doctorow C. WiFi isn't short for “Wireless Fidelity”[EB/OL]. (2005-11-08)[2026-04-21]. <https://boingboing.net/2005/11/08/wifi-isnt-short-for.html>.)

## Quick Connection (Based on the COMFAST CF-912AC 1200M 802.11AC)

### Wireless Network Configuration

A basic wireless network consists of multiple stations interconnected through radio communication on the 2.4 GHz and 5 GHz bands (support for the 6 GHz band on FreeBSD is still under development). Configuring a wireless network involves three steps:

1. Scan and select an access point
2. Authenticate the station
3. Configure an IP address or use DHCP

### Example Adapter

This section uses the COMFAST CF-912AC 1200M 802.11AC wireless adapter as an example to introduce the general driver-configuration method for a wireless adapter. This adapter uses a Realtek chipset; the configuration method for other adapters using Realtek chips is similar.

### Identifying the Wireless Adapter

Before configuring the wireless network, confirm whether the system has recognized the wireless adapter. You can check the kernel's list of wireless devices to confirm the hardware-recognition status:

```sh
# sysctl net.wlan.devices
net.wlan.devices: rtwn0
```

The `rtwn0` in the output above is the device name of the example adapter (the COMFAST CF-912AC); the actual output varies with hardware. If what follows the colon `:` in the output is empty, the wireless adapter is not recognized; in that case check the hardware connection or switch to a better-compatible wireless adapter.

### The Virtual Wireless Interface Mechanism

In FreeBSD, wireless networking uses a layered architecture, so you must create a virtual wireless interface `wlan0` and bind it to a physical wireless adapter before it can be used.

Create a new wireless interface `wlan0` and bind it to the physical device `rtwn0`:

```sh
# ifconfig wlan0 create wlandev rtwn0
```

In the command above, `rtwn0` is the physical adapter name in the output of `sysctl net.wlan.devices` and must be replaced according to the actual hardware (~~unless the COMFAST CF-912AC 1200M 802.11AC is also being used~~).

> **Tip**
>
> In the above examples, `wlan0`, `rtwn0`, **192.168.1.100**, `freebsdap`, and `freebsdcn` are placeholders that must be replaced with actual values.

After creation, you can use the `ifconfig` command to view the interface status (the following output omits the Ethernet card and `lo0` interface):

```sh
# ifconfig

……(part omitted)……

wlan0: flags=8802<BROADCAST,SIMPLEX,MULTICAST> metric 0 mtu 1500
	options=200001<RXCSUM,RXCSUM_IPV6>
	ether 20:0d:b0:c4:ab:59
	groups: wlan
	ssid "" channel 1 (2412 MHz 11b)
	regdomain FCC country US authmode OPEN privacy OFF txpower 30 bmiss 7
	scanvalid 60 wme bintval 0
	parent interface: rtwn0
	media: IEEE 802.11 Wireless Ethernet autoselect (autoselect)
	status: no carrier
	nd6 options=29<PERFORMNUD,IFDISABLED,AUTO_LINKLOCAL>
```

Under normal circumstances, the output should contain the `wlan0` interface.

### Scanning Wireless Networks

Before connecting to a wireless network, scan the surrounding available wireless networks. Use ifconfig(8) to scan the available wireless networks:

```sh
# ifconfig wlan0 up scan
SSID/MESH ID                      BSSID              CHAN RATE    S:N     INT CAPS

……(part omitted)……

test_5G                           50:d6:c5:93:d7:64   36   54M  -78:-95   100 EP   APCHANREP WPA RSN WPS BSSLOAD HTCAP VHTCAP VHTOPMODE WME
```

Parameter description:

| Parameter | Meaning |
| --------- | ------- |
| **SSID/MESH ID** | Identifies the network name |
| **BSSID** | Identifies the MAC address of the access point |
| **CHAN** | The channel |
| **RATE** | The rate |
| **S:N** | Signal strength and quality |
| **INT** | The beacon interval |
| **CAPS** | Identifies the type of each network and the features supported by its stations |

The scan results show the list of available wireless networks.

### The Definition and Role of the SSID

The Service Set Identifier (SSID) is the name of a wireless network, used to distinguish different wireless networks.

Connect the `wlan0` interface to a wireless network whose SSID is `test_5G` (suitable for an open, passwordless network):

```sh
# ifconfig wlan0 ssid test_5G
```

In the command above, `test_5G` is an example Wi-Fi name (SSID) that must be replaced with the actual network name.

If you cannot scan the Wi-Fi network, you may need to modify the wireless regional settings or the router channel; reconfigure as follows:

```sh
# ifconfig wlan0 destroy
# ifconfig wlan0 create wlandev rtwn0
# ifconfig wlan0 country HR regdomain ETSI
```

The first command destroys the existing `wlan0` interface and releases its occupied resources, to avoid an `ifconfig: SIOCS80211: Device busy` error; the second command recreates the wireless interface and binds it to the physical device; the third command sets the wireless country code to HR and uses the ETSI wireless-band specification. This setting is needed when the target network uses a channel greater than 48 (a DFS channel); if the channel is less than 48, this step can be omitted.

After completing the above configuration, restart the network services to access the Wi-Fi:

```sh
# service netif restart
# dhclient wlan0
```

The first command restarts the network-interface service, and the second obtains a dynamic IP address for the `wlan0` interface.

### Using WPA2 Authentication

Connecting to an encrypted wireless network requires a Wi-Fi Protected Access (WPA) profile. WPA2 is the wireless security protocol FreeBSD can currently use normally, providing data encryption and identity authentication. For WPA3/SAE, the FreeBSD base system's `wpa_supplicant` can support SAE negotiation configuration through the `CONFIG_SAE=y` compile option, but the kernel net80211 protocol stack has not completed SAE authentication support, so the actual client connection fails because the available key management type is empty (`available key_mgmt 0x0`) (as of the end of 2025, measurements by multiple users on FreeBSD 14.3 and 15.0 have confirmed this situation). The FreeBSD Foundation has listed updating the net80211 protocol stack as in-progress work.

The authentication process in a wireless network is managed by wpa_supplicant(8). You can use the wpa_passphrase(8) tool to convert the SSID and a plaintext password into a secure PSK configuration entry, avoiding writing the plaintext password directly into the configuration file. In addition, wpa_cli(8) provides an interactive command-line management interface to wpa_supplicant, usable for runtime debugging and status queries. Create the **/etc/wpa_supplicant.conf** configuration file with the following content:

```ini
ctrl_interface=/var/run/wpa_supplicant   # optional, the control-interface path, used for wpa_supplicant to communicate with tools such as wpa_cli
fast_reauth=1                             # optional, enable fast re-authentication to speed up reconnection to authenticated networks
network={
ssid="test_5G"
psk="freebsdcn"
}
```

Configuration description:

| Parameter | Description |
| --------- | ----------- |
| `ssid` | Specifies the SSID (Wi-Fi name) of the wireless network to connect to; the example here is `test_5G` |
| `psk` | Specifies the password of the wireless network; the example here is `freebsdcn` |

If you cannot obtain the SSID and pre-shared key (PSK, Pre-Shared Key) of the wireless network, contact the network administrator or reset the network device to obtain the credentials.

Next, configure the wireless connection in the **/etc/rc.conf** file. Using a dynamic address:

```sh
# sysrc ifconfig_wlan0="WPA DHCP"
```

Then restart the network:

```sh
# service netif restart
```

If the network connection is normal, you can configure it permanently. In the **/etc/rc.conf** file, add or modify the following configuration:

```ini
wlans_rtwn0="wlan0"                      # bind the physical wireless device rtwn0 to the wlan0 interface
ifconfig_wlan0="WPA SYNCDHCP"           # configure wlan0 to use WPA and obtain an IP address automatically via DHCP (SYNCDHCP is synchronous mode, pausing boot until DHCP completes; for asynchronous/background mode use DHCP)
create_args_wlan0="country HR regdomain ETSI"  # when creating the wlan0 interface, set the wireless country code to HR and use the ETSI band specification. If the channel is greater than 48 (DFS), this setting is needed.
```

### The Wireless Network Configuration File Structure

FreeBSD wireless networking involves the following configuration files.

```sh
/etc/
├── rc.conf              # system boot configuration file
└── wpa_supplicant.conf  # WPA wireless network configuration file
```

After completing the above configuration, restart the system or the network services to make all configurations take effect.

After restarting, use `ifconfig` to view the connection status; under normal circumstances you can see a successful connection (the example output shows an IP of **192.168.31.178**):

```sh
……(part of the output omitted)……

wlan0: flags=8843<UP,BROADCAST,RUNNING,SIMPLEX,MULTICAST> metric 0 mtu 1500
	options=200001<RXCSUM,RXCSUM_IPV6>
	ether 11:7c:e8:c4:ab:58
	inet 192.168.31.178 netmask 0xffffff00 broadcast 192.168.31.255
	groups: wlan
	ssid test_5G channel 36 (5180 MHz 11a ht/20) bssid 50:d6:c5:93:d7:64
	regdomain NONE country CN authmode WPA2/802.11i privacy ON
	deftxkey UNDEF TKIP 2:128-bit txpower 17 bmiss 7 mcastrate 6
	mgmtrate 6 scanvalid 60 ht20 ampdulimit 64k ampdudensity 4 shortgi
	-stbc -uapsd wme roaming MANUAL
	parent interface: rtwn0
	media: IEEE 802.11 Wireless Ethernet MCS mode 11na
	status: associated
	nd6 options=29<PERFORMNUD,IFDISABLED,AUTO_LINKLOCAL>
```

## An Overview of the Intel Wireless Adapter Drivers

Intel (Intel) adapters are among the most widely used wireless adapters currently. The chips supported by the iwlwifi driver are a superset of those supported by iwm: iwlwifi currently ports only the mvm sub-driver of the Linux upstream driver, covering all chips supported by iwm as well as newer Wi-Fi 6E/7 chips. The Linux upstream iwlwifi driver also contains the MLD/MLO extension features (for Wi-Fi 7 MLO multi-link operation), but new Wi-Fi 7 features such as MLO are still under development on FreeBSD.

Add the following configuration to the **/etc/rc.conf** file:

```ini
wlans_iwlwifi0="wlan0"        # bind the physical wireless device iwlwifi0 to the wlan0 interface
ifconfig_wlan0="WPA SYNCDHCP"  # configure wlan0 to use WPA and obtain an IP address automatically via DHCP
```

Create the **/etc/wpa_supplicant.conf** configuration file:

```sh
network={
ssid="Wi-Fi name (SSID)"
psk="Wi-Fi password"
}
```

After completing the configuration, run the following commands to start the Wi-Fi test:

```sh
# ifconfig wlan0 create wlandev iwlwifi0
# service netif start wlan0
```

The first command creates the `wlan0` interface and binds it to the physical wireless device `iwlwifi0`; the second starts the `wlan0` interface.

For troubleshooting and loose ends, see: [wiki/WiFi/Iwlwifi](https://wiki.freebsd.org/WiFi/Iwlwifi)

### References

- FreeBSD Project. iwm(4) -- Intel IEEE 802.11ac wireless network driver[EB/OL]. [2026-04-17]. <https://man.freebsd.org/cgi/man.cgi?query=iwm&sektion=4>. Intel wireless adapter driver technical documentation.
- FreeBSD Project. iwlwifi(4) -- Intel IEEE 802.11a/b/g/n/ac/ax/be wireless network driver[EB/OL]. [2026-04-17]. <https://man.freebsd.org/cgi/man.cgi?query=iwlwifi&sektion=4>. Intel wireless adapter driver technical documentation.

## The Broadcom Adapter Drivers

Broadcom is another common wireless adapter manufacturer. FreeBSD has two main built-in Broadcom network drivers: `bwi` and `bwn`. `bwi` supports older models, and `bwn` supports newer models; their support ranges partially overlap, but `bwn` has better hardware compatibility. These two drivers support only 802.11b/g; there is currently no native driver on FreeBSD for modern 802.11ac/ax Broadcom adapters.

For detailed information on driver selection, see Fuller L. Broadcom WiFi Improvements for FreeBSD[EB/OL]. (2018-01-22)[2026-04-05]. <https://web.archive.org/web/20240203102135/https://www.landonf.org/code/freebsd/Broadcom_WiFi_Improvements.20180122.html>.

### Example: BCM4301, BCM4303, BCM4306 rev 2

According to the references, adapters of the above models can use only the `bwi` driver.

First, add the following configuration to the **/boot/loader.conf** file so that the system loads the `bwi` driver at boot:

```sh
if_bwi_load="YES"
```

Then use Ports to install the firmware for the Broadcom wireless device (no binary package is provided for this firmware):

```sh
# cd /usr/ports/net/bwi-firmware-kmod/
# make install clean
```

You can first obtain a network connection through USB network sharing or Ethernet to install it, or download the required dependencies in advance to a specified directory.

Add the following configuration to the **/etc/rc.conf** file, binding the physical wireless device `bwi0` to the `wlan0` interface:

```ini
wlans_bwi0="wlan0"
```

After completing the above configuration, restart the system.

### Example: Configuring the bwn Driver

Install the firmware for the Broadcom wireless device:

```sh
# cd /usr/ports/net/bwn-firmware-kmod/
# make install clean
```

### The File Structure Related to the Broadcom Adapter Drivers

The Broadcom network drivers involve the following files:

```sh
/
├── boot/
│   └── loader.conf        # system boot-load configuration file
├── usr/
│   ├── ports/
│   │   └── net/
│   │       ├── bwi-firmware-kmod/   # Broadcom bwi firmware Port
│   │       └── bwn-firmware-kmod/   # Broadcom bwn firmware Port
│   └── src/
│       └── sys/
│           └── amd64/
│               └── conf/              # kernel configuration-file directory
```

Edit the **/boot/loader.conf** file and add the following configuration so that the system loads the `bwn` driver at boot:

```ini
if_bwn_load="YES"
```

Add the following configuration to the **/etc/rc.conf** file, binding the physical wireless device `bwn0` to the `wlan0` interface:

```ini
wlans_bwn0="wlan0"
```

## Wireless Network Troubleshooting

If no access point is listed in the scan, try switching the router channel or downgrading the protocol to Wi-Fi 4.

If the device cannot associate with an access point, verify that the configuration matches the settings on the access point, including the authentication scheme and security protocol. It is recommended to simplify the configuration as much as possible. If you use a security protocol such as WPA2 or WPA, first configure the access point with open authentication and disable security features, to verify whether traffic can pass.

If the system can associate with an access point, use tools such as ping(8) to diagnose the network configuration.

## Appendix: Being Unable to Use Wireless Networking After a System Update

### The Compatibility Problem Between Firmware and System Updates

In FreeBSD, firmware (Firmware) is the low-level software that hardware devices need to work normally, providing a communication interface between the hardware device and the operating-system kernel. The firmware interface may change with a kernel-version update.

### The Method to Re-acquire Firmware

After a system-version update, if wireless networking cannot be used, you need to re-acquire firmware compatible with the current kernel version. FreeBSD provides the `fwget` tool to automatically obtain and install the required firmware:

```sh
# fwget
```

If the current system has no network connection, you can first temporarily obtain one through USB network sharing and then run the above command; or manually download the required firmware package from the [USTC mirror site](https://mirrors.ustc.edu.cn/freebsd-pkg/FreeBSD%3A14%3Aamd64/kmods_latest_3/All/) (replace the `14` in the URL with the current system's major version number), then install it with the following command:

```sh
# pkg add /path/to/firmware.pkg
```

## Appendix: Special Models Need a Compiled Kernel

Special models of Broadcom wireless adapters may need a recompiled kernel to obtain full support.

FULLER L. FreeBSD Broadcom Wi-Fi Improvements[EB/OL]. [2026-03-26]. <https://web.archive.org/web/20240203102135/https://www.landonf.org/code/freebsd/Broadcom_WiFi_Improvements.20180122.html> lists some models with a `$` annotation: `The optional bwn(4) PHY driver is derived from b43 GPL code, and must be explicitly enabled.`, which indicates that this PHY sub-module depends on code based on the GNU General Public License (GPL) (located in `sys/gnu/dev/bwn/phy_n/`). The bwn(4) driver body uses the BSD 2-Clause license, but the kernel and base system that FreeBSD builds by default do not compile this GPL PHY sub-module; you need to explicitly enable the `BWN_GPL_PHY` option in the kernel configuration and recompile the kernel.

```sh
# cd /usr/src/  # this is the FreeBSD kernel-source installation directory
# cd sys/amd64/conf/  # switch to the FreeBSD kernel configuration-file directory; note to choose the corresponding architecture
# cp GENERIC MYKERNEL  # copy the default kernel configuration file GENERIC to a custom kernel MYKERNEL
# echo "options BWN_GPL_PHY" >> MYKERNEL  # add the BWN_GPL_PHY option to the MYKERNEL kernel configuration file
# cd /usr/src  # this is the FreeBSD kernel-source installation directory
# make -j4 buildkernel KERNCONF=MYKERNEL  # use the MYKERNEL configuration and compile the kernel with 4 parallel jobs
# make -j4 installkernel KERNCONF=MYKERNEL  # install the kernel compiled with the MYKERNEL configuration, with 4 parallel jobs
```

In the above commands, **/usr/src/** is the FreeBSD kernel-source directory; note to choose the corresponding configuration-file directory according to the actual architecture.

Then add the following configuration to the **/boot/loader.conf** file:

```ini
hw.bwn.usedma="1"               # enable DMA mode (enabled by default; set to 0 to use PIO mode)
if_bwn_load="YES"               # load the bwn driver at boot
bwn_v4_ucode_load="YES"         # load the BWN V4 wireless firmware
bwn_v4_lp_ucode_load="YES"      # load the BWN V4 low-power-mode wireless firmware
```

After completing this, restart the system, use `ifconfig` to check whether there is a `wlan0` interface, and then configure it according to the method described earlier.

### References

- FreeBSD Foundation. Broadcom Wi-Fi Modernization[EB/OL]. [2026-03-26]. <https://freebsdfoundation.org/project/broadcom-wi-fi-modernization/>. An overview of the Broadcom Wi-Fi driver modernization project funded by the FreeBSD Foundation.
- FreeBSD Project. Revision 326841[EB/OL]. [2026-03-26]. <https://svnweb.freebsd.org/base?view=revision&revision=326841>. The commit record that brought the Broadcom wireless drivers into the FreeBSD base system.
- FreeBSD Forums. Installing Broadcom BCM43236 WiFi on 11.3 missing firmware error[EB/OL]. [2026-03-26]. <https://forums.freebsd.org/threads/installing-broadcom-bcm43236-wifi-on-11-3-missing-firmware-error.76470/>. A forum discussion on the problem of missing Broadcom wireless adapter firmware making it unusable.
- helloSystem. ISO[EB/OL]. [2026-03-26]. <https://github.com/helloSystem/ISO/issues/78>. Feedback on Wi-Fi support issues in the helloSystem project.

## Overview of Troubleshooting

### Cannot Connect or Cannot Find a Specific Channel

The wireless regional code setting affects the list of available channels. You can try adjusting the wireless regional code setting.

Add the following configuration to the **/etc/rc.conf** file:

```ini
create_args_wlan0="country CN regdomain NONE"
```

This configuration sets the wireless country code to CN when the `wlan0` interface is created, without setting a specific wireless-band restriction.

After completing the configuration, restart the system.

### Disconnecting Wi-Fi

Disable the `wlan0` interface:

```sh
# ifconfig wlan0 down
```

### WPA Authentication

Configure the `wlan0` interface to use WPA in the **/etc/rc.conf** file, and set a static IP address and subnet mask:

```ini
ifconfig_wlan0="WPA inet 192.168.1.100 netmask 255.255.255.0"
```

### Setting a Static IP

Configure a static IPv4 address and subnet mask for the `wlan0` interface:

```sh
# ifconfig wlan0 inet 192.168.0.100 netmask 255.255.255.0
```

### Enabling a Wireless Hotspot

Before configuring a wireless hotspot, confirm whether the adapter supports hostap mode. You can use the following command to list the wireless features and capabilities supported by the `wlan0` interface:

```sh
# ifconfig wlan0 list caps
drivercaps=591c541<STA,FF,IBSS,HOSTAP,SHSLOT,SHPREAMBLE,MONITOR,WPA1,WPA2,WME>
cryptocaps=b<WEP,TKIP,AES_CCM>
htcaps=207002d<LDPC,SHORTGI20>
```

If the output contains `HOSTAP`, it indicates that the adapter supports the hostap function.

After confirming the adapter supports it, destroy the existing `wlan0` interface and release its occupied resources:

```sh
# ifconfig wlan0 destroy
```

Recreate the `wlan0` interface and configure it as hotspot mode:

```sh
# ifconfig wlan0 create wlandev rtwn0 wlanmode hostap
# ifconfig wlan0 inet 192.168.0.1 netmask 255.255.255.0 ssid freebsdap mode 11g channel 1
```

The first command creates the `wlan0` interface, binds it to `rtwn0`, and sets it to Host AP mode; the second command configures `wlan0`'s IP address, SSID, wireless mode, and channel.

![Creating a Wireless Hotspot](../.gitbook/assets/wifi-hotspot.png)

## Appendix: Graphical Network Configuration Tools

FreeBSD provides graphical network-management tools with functionality similar to Linux's NetworkManager:

Install with pkg:

```sh
# pkg install net-mgmt/networkmgr
```

Or install with Ports:

```sh
# cd /usr/ports/net-mgmt/networkmgr/
# make install clean
```

## Exercises

1. Create virtual wireless interfaces on FreeBSD using two wireless adapters from different vendors (such as Realtek and Intel), connect to the same AP respectively, use `systat -if` to monitor the throughput and latency differences between the two, and analyze the impact of driver-implementation differences on performance.

2. Configure FreeBSD as a wireless hotspot (Host AP mode), modify the default channel and transmit-power parameters, connect with another device and test the signal-strength and throughput changes, and analyze the channel-selection strategy under Host AP mode.

3. Look up the creation logic of the `wlan` interface in the FreeBSD source code, and analyze the design considerations behind the system's use of a “physical adapter + virtual interface” layered architecture rather than directly managing the physical device.
