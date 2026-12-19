# 9.1 Computer Networking Basics

FreeBSD is an ideal operating system for Internet or intranet servers: it provides robust network services under extremely high load, uses memory efficiently, and maintains good response times under thousands of concurrent user processes.

FreeBSD network configuration involves several core commands and configuration files:

| Command/file | Purpose |
| ------------ | ------- |
| `ifconfig` | Configure network-interface parameters |
| `route` | Manually manipulate the network routing table |
| **/etc/rc.conf** | The core file for system boot configuration; the persistent configuration of network interfaces is all stored in this file |
| **/etc/resolv.conf** | Configure DNS resolver information |
| **/etc/hosts** | Provides static mappings from local hostnames to IP addresses |

## Network Model Basics

A computer network is a system that connects multiple computers and their peripheral devices, which are geographically distributed and have independent functions, through communication lines. Under the management and coordination of the network operating system, network-management software, and network communication protocols, this network realizes resource sharing and information transfer.

FreeBSD's network subsystem is implemented on the TCP/IP protocol suite and follows the layered architecture of the Internet protocol suite.

The TCP/IP protocol suite organizes network functions using a four-layer model:

| Layer | Name | Functional description |
| ----- | ---- | ---------------------- |
| First layer | Link Layer | Responsible for sending and receiving data frames on the physical network medium and for resolving hardware addresses (MAC addresses). This layer corresponds to the network-interface driver in FreeBSD, whose configuration is managed by the `ifconfig` command. The sending and receiving of Ethernet frames and address resolution (ARP, Address Resolution Protocol) are all completed at this layer |
| Second layer | Internet Layer | Responsible for routing and forwarding packets; the core protocol is IP (Internet Protocol), which also handles logical addressing (IP addresses), fragmentation and reassembly, and route selection. Routing-table management and the operations of the `route` command belong to this layer |
| Third layer | Transport Layer | Provides end-to-end communication services; the main protocols are TCP (Transmission Control Protocol) and UDP (User Datagram Protocol). TCP provides reliable connection-oriented transport, and UDP provides connectionless unreliable transport. FreeBSD implements a multi-TCP-stack coexistence architecture, allowing the system to load multiple TCP protocol-stack implementations at the same time |
| Fourth layer | Application Layer | Contains various user-facing network application protocols, such as HTTP, SSH, DNS, and SMTP. FreeBSD provides a large amount of network-service software through Ports and pkg |

The TCP/IP four-layer model and the data-encapsulation process are as follows:

![TCP/IP Four-Layer Model and Data Encapsulation](../.gitbook/assets/tcpip.png)

### References

- Kurose J F, Ross K W. Computer Networking: A Top-Down Approach (8th Edition)[M]. Translated by CHEN Ming. Beijing: China Machine Press, 2022. ISBN: 978-7-111-71236-7.

## Identifying Network Adapters

FreeBSD supports a wide variety of wired and wireless network adapters. Check the hardware-compatibility list for the FreeBSD version you use to confirm whether the network adapter is supported.

### Identifying Network Adapters with the pciconf Command

To obtain the network adapter the system uses, run the following command:

```sh
% pciconf -lv | grep -A1 -B3 network
```

Example output:

```sh
em0@pci0:2:1:0:	class=0x020000 rev=0x01 hdr=0x00 vendor=0x8086 device=0x100f subvendor=0x15ad subdevice=0x0750
    vendor     = 'Intel Corporation'
    device     = '82545EM Gigabit Ethernet Controller (Copper)'
    class      = network
    subclass   = ethernet

iwm0@pci0:3:0:0: class=0x028000 rev=0x00 hdr=0x00 vendor=0x8086 device=0x4237 subvendor=0x8086 subdevice=0x1211
    vendor     = 'Intel Corporation'
    device     = 'PRO/Wireless 5100 AGN [Shiloh] Network Connection'
    class      = network
```

The text before the `@` symbol is the name of the driver that controls the device. In this example they are em(4) and iwm(4), respectively.

### Identifying Network Adapters with the ifconfig Command

Use the `ifconfig` command to view the list of network interfaces in the system and their status. The output should be similar to the following:

```sh
em0: flags=1008843<UP,BROADCAST,RUNNING,SIMPLEX,MULTICAST,LOWER_UP> metric 0 mtu 1500
	options=4e504bb<RXCSUM,TXCSUM,VLAN_MTU,VLAN_HWTAGGING,JUMBO_MTU,VLAN_HWCSUM,LRO,VLAN_HWFILTER,VLAN_HWTSO,RXCSUM_IPV6,TXCSUM_IPV6,HWSTATS,MEXTPG>
	ether 00:0c:29:84:0f:86
	inet 192.168.5.22 netmask 0xffffff00 broadcast 192.168.5.255
	inet6 fe80::20c:29ff:fe84:f86%em0 prefixlen 64 scopeid 0x1
	inet6 240e:341:207:a600:2d60:b653:3a68:8605 prefixlen 64 autoconf pltime 101808 vltime 188208
	media: Ethernet autoselect (1000baseT <full-duplex>)
	status: active
	nd6 options=823<PERFORMNUD,ACCEPT_RTADV,AUTO_LINKLOCAL,STABLEADDR>
lo0: flags=1008049<UP,LOOPBACK,RUNNING,MULTICAST,LOWER_UP> metric 0 mtu 16384
	options=680003<RXCSUM,TXCSUM,LINKSTATE,RXCSUM_IPV6,TXCSUM_IPV6>
	inet 127.0.0.1 netmask 0xff000000
	inet6 ::1 prefixlen 128
	inet6 fe80::1%lo0 prefixlen 64 scopeid 0x2
	groups: lo
	nd6 options=21<PERFORMNUD,AUTO_LINKLOCAL>
wlan0: flags=8843<UP,BROADCAST,RUNNING,SIMPLEX,MULTICAST> metric 0 mtu 1500
	options=200001<RXCSUM,RXCSUM_IPV6>
	ether 20:0d:b0:c4:ab:59
	inet 192.168.5.23 netmask 0xffffff00 broadcast 192.168.5.255
	groups: wlan
	ssid test_5G channel 153 (5765 MHz 11a vht/80-) bssid e4:60:4d:97:00:e8
	regdomain FCC country US authmode WPA2/802.11i privacy ON
	deftxkey UNDEF AES-CCM 2:128-bit AES-CCM ucast:128-bit txpower 17
	bmiss 7 mcastrate 6 mgmtrate 6 scanvalid 60 ampdulimit 64k
	ampdudensity 2 shortgi -stbc -uapsd vht vht40 vht80 -vht160 -vht80p80
	wme roaming MANUAL
	parent interface: rtwn0
	media: IEEE 802.11 Wireless Ethernet VHT mode 11ac
	status: associated
	nd6 options=829<PERFORMNUD,IFDISABLED,AUTO_LINKLOCAL,STABLEADDR>
```

FreeBSD names network interfaces as the driver name followed by a unit number. The unit number indicates the order in which the adapter was detected at boot or when subsequently detected. For example, `em0` is the first network card in the system using the em(4) driver, and `wlan0` is the first wireless interface created using the rtwn(4) driver.

This example shows the following devices:

- `em0`: an Ethernet interface.
- `lo0`: the local loopback interface, used for internal communication on the local machine; it is not a physical network card. It can be used for performance analysis, software testing, and local communication.
- `wlan0`: a generic WiFi 802.11 link-layer interface, used to connect to a wireless network.

  > **Tip**
  >
  > If the `ifconfig` output shows only the `lo0` interface, the system has not recognized a physical network card; in that case check the network card's hardware connection and driver-loading status. You can use the `dmesg | grep ether` command to view the network card driver-loading log.

This example shows that `em0` and `wlan0` are up and running normally.

Key indicators:

| Indicator | Description |
| --------- | ----------- |
| **UP** | Indicates the interface has been enabled by the administrator (is in the up state); both `em0` and `wlan0` are currently enabled |
| **inet** (IPv4 address) | The wired interface `em0`'s address is updated to **192.168.5.22**; the wireless interface `wlan0`'s address is **192.168.5.23** |
| **inet6** (IPv6 address) | `em0` currently has two IPv6 addresses: the link-local address `fe80::20c:29ff:fe84:f86%em0` and the global dynamic address `240e:341:207:a600:2d60:b653:3a68:8605` |
| **netmask** (subnet mask) | The masks of `em0` and `wlan0` are both `0xffffff00`, which is equivalent to the standard **255.255.255.0** |
| **broadcast** (broadcast address) | The valid broadcast address of the network segment the two interfaces are currently on is both **192.168.5.255** |
| **ether** (MAC address) | The physical address of the wired interface `em0` is `00:0c:29:84:0f:86`; the physical address of the wireless interface `wlan0` is `20:0d:b0:c4:ab:59` |
| **media** (physical medium) | `em0` shows Ethernet autoselect mode (`Ethernet autoselect (1000baseT <full-duplex>)`); `wlan0` shows wireless high-speed mode (`IEEE 802.11 Wireless Ethernet VHT mode 11ac`) |
| **status** (link status) | `em0`'s status is `active`, meaning the network cable is connected and the carrier signal is normal; `wlan0`'s status is `associated`, meaning it has successfully associated with the wireless base station (the SSID shows externally as `test_5G`) |

In addition, the key indicators of `wlan0` are as follows:

| Indicator | Description |
| --------- | ----------- |
| **ssid** (wireless network name) | The name of the currently connected Wi-Fi is `test_5G` |
| **channel** (working channel and frequency) | Currently working on channel 153 at 5765 MHz (in the 5GHz band), with 80MHz bandwidth enabled (vht/80-) |
| **bssid** (wireless router MAC address) | The physical address of the currently connected Wi-Fi hotspot is `e4:60:4d:97:00:e8` |
| **country / regdomain** (country region code and wireless regulatory domain) | Currently follows the U.S. standard (country US) and the radio laws and regulations of the U.S. Federal Communications Commission (regdomain FCC) |
| **authmode / privacy** (authentication and encryption mode) | The authentication method is WPA2/802.11i (the current mainstream secure wireless authentication standard), and privacy encryption is enabled (privacy ON); the unicast and transmit keys use AES-CCM (128-bit) |
| **txpower** (transmit power) | The current wireless transmit power is 17 dBm |

If the ifconfig(8) output is similar to the following, the network interface is waiting to be configured:

```sh
em0: flags=1008843<UP,BROADCAST,RUNNING,SIMPLEX,MULTICAST,LOWER_UP> metric 0 mtu 1500
        options=4e504bb<RXCSUM,TXCSUM,VLAN_MTU,VLAN_HWTAGGING,JUMBO_MTU,VLAN_HWCSUM,L
RO,VLAN_HWFILTER,VLAN_HWTSO,RXCSUM_IPV6,TXCSUM_IPV6,HWSTATS,MEXTPG>
        ether 00:0c:29:84:0f:86
        inet6 fe80::20c:29ff:fe84:f86%em0 prefixlen 64 scopeid 0x1
        inet6 240e:341:207:a600:2d60:b653:3a68:8605 prefixlen 64 autoconf pltime 1018
08 vltime 188208
        media: Ethernet autoselect (1000baseT <full-duplex>)
        status: active
        nd6 options=823<PERFORMNUD,ACCEPT_RTADV,AUTO_LINKLOCAL,STABLEADDR>
lo0: flags=1008049<UP,LOOPBACK,RUNNING,MULTICAST,LOWER_UP> metric 0 mtu 16384
        options=680003<RXCSUM,TXCSUM,LINKSTATE,RXCSUM_IPV6,TXCSUM_IPV6>
        inet 127.0.0.1 netmask 0xff000000
        inet6 ::1 prefixlen 128
        inet6 fe80::1%lo0 prefixlen 64 scopeid 0x2
        groups: lo
        nd6 options=21<PERFORMNUD,AUTO_LINKLOCAL>
```

## Gateways and Routes

**Routing** is the mechanism by which a system finds a network path to other systems. Each route is defined by a pair of addresses, representing the “destination” and the “gateway” respectively. A route indicates that, when connecting to the specified destination, packets should be sent through the specified gateway. Destinations fall into three types: a single host, a subnet, and “default.” The “default route” takes effect when no other route applies. Gateways likewise fall into three types: a single host, an interface (also called a link), and an Ethernet hardware (MAC) address. Known routes are stored in the routing table.

### Routing Basics

Use netstat(1) to view the routing table of a FreeBSD system. Adding the `-n` option avoids reverse-DNS-resolution delays, which is especially important when troubleshooting network problems:

```sh
$ netstat -rn
Routing tables

Internet:	# IPv4
Destination        Gateway            Flags         Netif Expire
default            192.168.179.2      UGS             em0   # default route, via the em0 interface
localhost          link#3             UH              lo0   # loopback address, using the lo0 interface
192.168.5.0/24     link#2             U               em1   # 192.168.5.0/24
192.168.5.16       link#3             UHS             lo0   # 192.168.5.16
192.168.179.0/24   link#1             U               em0   # the 192.168.179.0/24 subnet
192.168.179.128    link#3             UHS             lo0   # local host address 192.168.179.128

Internet6:	# IPv6
Destination        Gateway            Flags         Netif Expire
::/96              link#3             URS             lo0   # IPv4-compatible IPv6 address block (deprecated, RFC 4291)
default            fe80::5%em1        UG              em1   # default IPv6 route, next hop is the link-local address fe80::5; the UG flag means reachable and acting as a gateway
localhost          link#3             UHS             lo0   # IPv6 local loopback address ::1
::ffff:0.0.0.0/96  link#3             URS             lo0   # IPv4-mapped IPv6 address
240e:341:22b:ae00: link#2             U               em1   # global unicast address
240e:341:22b:ae00: link#3             UHS             lo0   # local host route
fe80::%lo0/10      link#3             URS             lo0   # link-local IPv6 network
fe80::%em0/64      link#1             U               em0   # link-local IPv6 address of the em0 interface
fe80::20c:29ff:fe8 link#3             UHS             lo0   # static host route
fe80::%em1/64      link#2             U               em1   # link-local IPv6 address of the em1 interface
fe80::20c:29ff:fe8 link#3             UHS             lo0   # static host route (duplicate of the previous fe80::20c:29ff:fe8 entry; normal routing-table cache behavior)
fe80::%lo0/64      link#3             U               lo0   # link-local subnet of the lo0 interface
fe80::1%lo0        link#3             UHS             lo0   # lo0 local host link-local address, static host route
ff02::/16          link#3             URS             lo0   # IPv6 multicast address
```

The entries of this example are as follows:

- **default**:
  The default route. When the local system needs to connect to a remote host, it checks the routing table to determine whether a known path exists. If the remote host matches an entry in the table, the system checks whether the connection can be completed through the interface specified by that entry.
  The default route is used when no more specific prefix matches, regardless of the state of other paths. For a host on a local network, the `Gateway` field of the default route should be set to a system that can connect directly to the Internet. When reading this entry, confirm that the `Flags` column indicates the gateway is reachable (`UG`).

  For a host acting as an external gateway, its default route points to the gateway connected to the Internet service provider (ISP).

  In the IPv4 network, the default gateway is **192.168.179.2**, marked UGS (Up, Gateway, Static). All IPv4 traffic sent to an unknown external network (such as the Internet) is sent through the `em0` interface to this router for forwarding.

  In the IPv6 section, the default route specifies the next hop with the link-local address **fe80::5%em1**; this next hop is usually the router provided by the ISP. The flag is UG, and all unmatched IPv6 traffic is sent through the em1 interface. Link-local addresses are an IPv6 feature, used only for local-link communication, and are not equivalent to publicly reachable addresses.

  This machine has dual-stack networking capability; its IPv4 and IPv6 egress depend on different network cards (em0 and em1) respectively.

- **localhost**: the second route. The interface specified for `localhost` in the `Netif` column is **lo0**, also called the loopback device. All traffic sent to this destination stays inside the local machine and is not sent over the network.

- **Subnets**

  The IPv4 routing table shows that this device is connected to two local networks at the same time: **192.168.5.0/24** and **192.168.179.0/24**. The corresponding gateways are `link#2` and `link#1` respectively, and the flags contain only U (Up), indicating that both are “directly connected networks.” When this machine communicates with other devices in these two network segments (such as computers in the `192.168.5.x` range), packets do not need to go through a router; instead, after ARP resolves the target MAC address, they are sent directly through the em1 and em0 interfaces as link-layer unicast frames.

- **Global unicast addresses**

  In the IPv6 routes (Internet6), the entries starting with **240e:341:22b:ae00:** are bound to the em1 interface. This address is a global unicast address, usually allocated by an operator (such as China Telecom, whose addresses start with 240e); it is theoretically routable on the Internet, but actual reachability depends on protection policies and service configuration.

- **Flags**

  The `Flags` column shows the properties of each route. The table below summarizes common routing-table flags and their meanings.

  **Common routing-table flags**

  | Flag | Purpose |
  | ---- | ------- |
  | U | Route is usable |
  | H | The route target is a single host |
  | G | Forward any traffic to this destination to this gateway, and the gateway decides how to forward it further |
  | S | The route is statically configured |
  | M | The route has been modified by redirection |
  | B | Blackhole route: silently discards matching packets |
  | D | Dynamically created by redirection |
  | L | Link-layer route, involving an Ethernet hardware-address reference |
  | R | Reject route: the target host or network is unreachable |
  | b | The route represents a broadcast address |

### Tracing Route Information

After an address space is allocated to a network, the service provider configures its own routing table to ensure that all traffic is sent to that site's link. How does an external site determine which ISP it should send packets for that network to?

The Internet tracks all allocated address space through the global routing system and defines its connection nodes to the Internet backbone (the core lines that carry Internet traffic). Every backbone router keeps a copy of the main routing table, directing traffic for a specific network to the corresponding backbone operator, and then passing it level by level through a series of service providers to the target network.

Service providers must advertise their connection points to the backbone sites so that traffic can reach that network. This process is called route propagation.

![Internet Route Propagation Diagram](../.gitbook/assets/internalnet-b.png)

Route propagation occasionally fails, causing some sites to become unreachable. In that case, the common command for finding the break in the route is `traceroute` (for IPv6, `traceroute6`), especially useful when `ping` fails.

Using `traceroute` requires the address of the remote host. The output shows the gateway hosts along the path, ending when it reaches the target host or the connection is interrupted.

The following is an IPv6 path trace to the `freebsd.org` domain name:

```sh
$ traceroute6 freebsd.org
traceroute6 to freebsd.org (2610:1c1:1:606c::50:15) from 240e:341:22b:ae00:f534:e5cb:2367:c033, 64 hops max, 28 byte packets
 1  * * *
 2  240e:c::201 (240e:c::201)  6.427 ms  5.508 ms  6.578 ms
 3  *
    240e:c:1:20e::2 (240e:c:1:20e::2)  6.229 ms  5.737 ms
 4  * * *
 5  240e::1:11:46:5c02 (240e::1:11:46:5c02)  10.729 ms * *
 6  240e::f:1:6601:503 (240e::f:1:6601:503)  13.093 ms *  11.332 ms
 7  240e:0:a::c9:360d (240e:0:a::c9:360d)  15.618 ms
    240e:0:a::c9:3649 (240e:0:a::c9:3649)  16.334 ms *
 8  * * *
 9  *
    zayo.ae10.mpr4.sjc7.us.zip.zayo.com (2001:438:ffff::407e:2f9)  180.002 ms  179.112 ms
10  ae34.mpr1.ewr4.us.zip.zayo.com (2001:438:ffff::407d:1455)  244.026 ms  243.263 ms *
11  2001:438:fffe::24ba (2001:438:fffe::24ba)  246.736 ms *  245.756 ms
12  cs89-cs80.nyinternet.net (2610:1c1::2502)  218.700 ms  218.396 ms  217.715 ms
13  2610:1c1::803 (2610:1c1::803)  228.099 ms  227.280 ms  226.003 ms
14  wfe0.nyi.freebsd.org (2610:1c1:1:606c::50:15)  214.724 ms  216.682 ms *
```

Detailed explanation:

| Number | Node | Description |
| ------ | ---- | ----------- |
| 1 | `*` | The first hop of the local network does not respond |
| 2 | **240e:c::201 (240e:c::201)** | The operator's access gateway |
| 3, 4 | `*` | The preceding backbone nodes do not respond; they may have dropped ICMPv6 |
| 5 | **240e::1:11:46:5c02 (240e::1:11:46:5c02)** | A China Telecom core backbone router, a domestic long-distance aggregation node |
| 6 | **240e::f:1:6601:503 (240e::f:1:6601:503)** | A backbone node before China Telecom's international egress; some probe packets are lost |
| 7 | **240e:0:a::c9:360d (240e:0:a::c9:360d), 240e:0:a::c9:3649 (240e:0:a::c9:3649)** | China Telecom's transcontinental backbone routers to overseas egress |
| 8 | `*` | A non-responding node; it may have dropped ICMPv6 |
| 9 | **zayo.ae10.mpr4.sjc7.us.zip.zayo.com (2001:438:ffff::407e:2f9)** | The entry node of Zayo's San Jose, California, U.S. backbone (Zip Zayo) |
| 10 | **ae34.mpr1.ewr4.us.zip.zayo.com (2001:438:ffff::407d:1455)** | A Zayo U.S. Newark backbone node, responsible for aggregating East Coast traffic |
| 11 | **2001:438:fffe::24ba (2001:438:fffe::24ba)** | The last hop of Zayo's U.S. backbone, close to the NYInternet entry |
| 12 | **cs89-cs80.nyinternet.net (2610:1c1::2502)** | A core router of the U.S. operator NYInternet, connecting to the freebsd.org network |
| 13 | **2610:1c1::803 (2610:1c1::803)** | A NYInternet core backbone node, responsible for distributing traffic to the freebsd.org servers |
| 14 | **wfe0.nyi.freebsd.org (2610:1c1:1:606c::50:15)** | The freebsd.org server terminal node, the target of traceroute6 |
