# 9.2 Basic Network Management

This section introduces the basics of network management and troubleshooting techniques.

## Configuring IPv4

### Configuring a Dynamic IPv4 Address

If there is a DHCP server on the network, you can dynamically obtain an IP address via DHCP. FreeBSD uses dhclient(8) as the DHCP client; dhclient(8) can automatically obtain the IP address, subnet mask, and default router.

> **Note**
>
> dhclient(8) does not support DHCPv6 (RFC 3315/RFC 8415); for a dynamic IPv6 address, use rtsold(8) (SLAAC) or a third-party DHCPv6 client (such as `dhcp6c`).

To make an interface use DHCP, run the following command:

```sh
# sysrc ifconfig_em0="DHCP"
```

You can also run dhclient(8) manually:

```sh
# dhclient em0
DHCPREQUEST on em0 to 255.255.255.255 port 67
DHCPACK from 192.168.1.1
bound to 192.168.1.19 -- renewal in 43200 seconds.
```

dhclient(8) can also be started in the background. Running it in the background may affect network-dependent programs, but in most cases it speeds up boot.

To run dhclient(8) in the background, run the following command:

```sh
# sysrc background_dhclient="YES"
```

Then restart the network interface:

```sh
# service netif restart
```

### Configuring a Static IPv4 Address

You can also configure a network interface from the command line with ifconfig(8), but if you do not write these configurations into the **/etc/rc.conf** file at the same time, they will be lost after a reboot.

Set the IP address with the following command:

```sh
# ifconfig em0 inet 192.168.1.150/24
```

To make the change persist after a reboot, run the following command:

```sh
# sysrc ifconfig_em0="inet 192.168.1.150 netmask 255.255.255.0"
```

Set the default route at once:

```sh
# route add default 192.168.1.1
```

Permanently add the default router:

```sh
# sysrc defaultrouter="192.168.1.1"
```

Add the DNS server addresses to the **/etc/resolv.conf** file:

```ini
nameserver 223.5.5.5   # primary DNS server: Alibaba Cloud Public DNS
nameserver 223.6.6.6   # backup DNS server: Alibaba Cloud Public DNS
```

Then restart the network interfaces and routing:

```sh
# service netif restart
# service routing restart
```

You can use ping(8) to test connectivity:

```sh
$ ping -4c2 FreeBSD.org
PING FreeBSD.org (96.47.72.84): 56 data bytes
64 bytes from 96.47.72.84: icmp_seq=0 ttl=51 time=239.916 ms
64 bytes from 96.47.72.84: icmp_seq=1 ttl=51 time=236.443 ms

--- FreeBSD.org ping statistics ---
2 packets transmitted, 2 packets received, 0.0% packet loss
round-trip min/avg/max/stddev = 236.443/238.179/239.916/1.737 ms
```

If ICMP reply packets are received normally, the network is connected.

## Configuring IPv6

IPv6 is the successor protocol to IPv4. IPv6 offers several advantages and new features over IPv4:

- Its 128-bit address space can hold about 3.4×10^38 addresses, solving the IPv4 address-shortage and exhaustion problem.
- Routers store only network-aggregated addresses in the routing table, reducing routing-table entries through address aggregation, which dramatically lowers routers' memory and CPU requirements compared with IPv4.
- Address autoconfiguration (RFC 4862).
- Multicast addresses replacing broadcast addresses.
- Support for IPsec (IP security), but it is not mandatory (RFC 6434 changed the requirement for IPv6 nodes to implement IPsec from MUST to SHOULD, making it recommended rather than required).
- A simplified header structure.
- Support for Mobile IP.
- IPv6-to-IPv4 transition mechanisms.

FreeBSD integrates the IPv6 reference implementation of the [KAME](https://www.kame.net/) project and contains all the components needed for IPv6. The KAME project ended in 2006, and its code is now maintained and evolved further by the FreeBSD project.

IPv6 addresses are of three different types:

| Type | Description |
| ---- | ----------- |
| **Unicast** | A packet sent to a unicast address arrives at the interface that belongs to that address |
| **Anycast** | The address is syntactically indistinguishable from a unicast address but points to a set of interfaces; a packet sent to an anycast address arrives at the nearest interface |
| **Multicast** | The address identifies a set of interfaces; a packet sent to a multicast address arrives at all interfaces belonging to the multicast group. IPv4 broadcast addresses (usually xxx.xxx.xxx.255) are represented in IPv6 by multicast addresses |

When reading an IPv6 address, the canonical form is represented as `x:x:x:x:x:x:x:x`, where each `x` represents a 16-bit hexadecimal value. For example, **FEBC:A574:382B:23C1:AA49:4592:4EFE:9982**.

IPv6 addresses often contain consecutive all-zero fields. The `::` (double colon) can replace a run of consecutive all-zero fields in an address. In addition, each hexadecimal value can omit up to three leading zeros. For example, **fe80::1** corresponds to the canonical form **fe80:0000:0000:0000:0000:0000:0000:0001**.

Some IPv6 addresses are reserved:

| IPv6 address | Description | Notes |
| ------------ | ----------- | ----- |
| **::/128** | Unspecified address | Equivalent to **0.0.0.0** in IPv4 |
| **::1/128** | Loopback address | Equivalent to **127.0.0.1** in IPv4 |
| **::ffff:0.0.0.0/96** | IPv4-mapped IPv6 address | The low 32 bits are the IPv4 address |
| **fe80::/10** | Link-local unicast | Equivalent to **169.254.0.0/16** in IPv4 |
| **fc00::/7** | Unique local | Routable only within a cooperative set of sites |
| **ff00::/8** | Multicast | — |
| **2000::/3** | Global unicast | All global unicast addresses are allocated from this pool |
| **2001:db8::/32** | Documentation | Used as the IPv6 address prefix in documentation |

### Configuring a Dynamic IPv6 Address

To dynamically configure an interface's IPv6 address using SLAAC:

```sh
# sysrc ifconfig_em0_ipv6="inet6 accept_rtadv"
# sysrc rtsold_enable="YES"
```

Note that after enabling IPv6 packet forwarding (that is, `ipv6_gateway_enable=YES`), unless you set the `net.inet6.ip6.rfc6204w3` sysctl(8) variable to 1, the system will not configure a SLAAC address.

### Configuring a Static IPv6 Address

To configure a FreeBSD system as an IPv6 client with a static IPv6 address, set the IPv6 address:

```sh
# sysrc ifconfig_em0_ipv6="inet6 2001:db8:4672:6565:2026:5043:2d42:5344 prefixlen 64"
```

To assign a default router:

```sh
# sysrc ipv6_defaultrouter="2001:db8:4672:6565::1"
```

You can use ping(8) to test connectivity:

```sh
$ ping -6c2 FreeBSD.org
PING(56=40+8+8 bytes) 240e:341:228:f400:cfbe:d56:7f75:26e0 --> 2610:1c1:1:606c::50:15
16 bytes from 2610:1c1:1:606c::50:15, icmp_seq=0 hlim=47 time=223.377 ms
16 bytes from 2610:1c1:1:606c::50:15, icmp_seq=1 hlim=47 time=223.348 ms

--- FreeBSD.org ping statistics ---
2 packets transmitted, 2 packets received, 0.0% packet loss
round-trip min/avg/max/stddev = 223.348/223.362/223.377/0.014 ms
```

If ICMP reply packets are received normally, the network is connected.

### References

- Li Q, Jinmei T, Shima K. IPv6 Unveiled: Volume 1, Core Protocol Implementation[M]. Translated by CHEN Juan, ZHAO Zhenping. Beijing: People's Posts and Telecommunications Press, 2009: 846. ISBN: 978-7-115-18950-9 (English reprint ISBN: 978-7-115-19551-7). A detailed explanation of the IPv6 core-protocol implementation, based on analysis of the FreeBSD KAME project code.
- Li Q, Jinmei T, Shima K. IPv6 Unveiled: Volume 2, Advanced Protocol Implementation[M]. Translated by WANG Jiazhen, et al. Beijing: People's Posts and Telecommunications Press, 2009: 869. ISBN: 978-7-115-20891-0 (English reprint ISBN: 978-7-115-19519-7). A detailed explanation of the IPv6 advanced protocols and extension mechanisms, including key technologies such as Mobile IPv6.

## Network Card Aliases

One common use of FreeBSD is virtual site hosting, that is, one server appearing as multiple servers on the network. This is done by assigning multiple network addresses to a single interface.

A network interface can be configured with one primary IP address and any number of secondary IP addresses, which are equally effective in underlying network communication.

> **Tip**
>
> An “alias” address is only a traditional term carried over for early operating systems to ease management; for a physical network card there is no difference. In fact, IPv6 itself supports multiple addresses.

These aliases are usually implemented by adding alias entries to **/etc/rc.conf**, as follows:

```sh
# sysrc ifconfig_em0_alias0="inet xxx.xxx.xxx.xxx netmask xxx.xxx.xxx.xxx"
```

Alias entries must start with `alias0` and use increasing numbers, such as `alias0`, `alias1`, and so on. The configuration process stops at the first missing number.

Calculating the alias subnet mask is very important. For a given interface, there must be an address that correctly represents the network's subnet mask. Any other address belonging to that network must use an all-`1` subnet mask, represented as **255.255.255.255** or **0xffffffff**.

For example, suppose the following situation: the `em0` interface connects to two networks:

- **10.1.1.0**, subnet mask **255.255.255.0**;
- **202.0.75.16**, subnet mask **255.255.255.240**.

We need to configure IP address ranges for the system on the two network segments: **10.1.1.1** to **10.1.1.5**, and **202.0.75.17** to **202.0.75.20**.

Only the first address in a given network range should have the real subnet mask. The other addresses (**10.1.1.2** to **10.1.1.5** and **202.0.75.18** to **202.0.75.20**) must be configured with the subnet mask **255.255.255.255**.

The IP alias structure of the network card em0 is shown in the figure below:

![The IP Alias Structure of Network Card em0](../.gitbook/assets/em0-ip.png)

The following **/etc/rc.conf** entries configure the interface to suit this scenario:

```sh
# sysrc ifconfig_em0="inet 10.1.1.1 netmask 255.255.255.0"
# sysrc ifconfig_em0_alias0="inet 10.1.1.2 netmask 255.255.255.255"
# sysrc ifconfig_em0_alias1="inet 10.1.1.3 netmask 255.255.255.255"
# sysrc ifconfig_em0_alias2="inet 10.1.1.4 netmask 255.255.255.255"
# sysrc ifconfig_em0_alias3="inet 10.1.1.5 netmask 255.255.255.255"
# sysrc ifconfig_em0_alias4="inet 202.0.75.17 netmask 255.255.255.240"
# sysrc ifconfig_em0_alias5="inet 202.0.75.18 netmask 255.255.255.255"
# sysrc ifconfig_em0_alias6="inet 202.0.75.19 netmask 255.255.255.255"
# sysrc ifconfig_em0_alias7="inet 202.0.75.20 netmask 255.255.255.255"
```

A more concise expression uses a space-separated range of IP addresses. The first address uses the specified subnet mask, and the additional addresses use the subnet mask **255.255.255.255**.

```sh
# sysrc ifconfig_em0_aliases="inet 10.1.1.1-5/24 inet 202.0.75.17-20/28"
```

## Hostname

The hostname represents the host's fully qualified domain name (FQDN, Fully Qualified Domain Name) on the network.

Check the current hostname:

```sh
$ hostname
ykla
```

Temporarily change the hostname:

```sh
root@ykla:/home/ykla # hostname f	# temporarily change the hostname from ykla to f
root@f:/home/ykla #
```

Change the hostname and make it persist after a reboot:

```sh
# sysrc hostname="f"
```

## DNS

DNS can be compared to a telephone book, in which IP addresses and hostnames correspond to each other. Unless the **/etc/nsswitch.conf** file specifies otherwise, FreeBSD first checks the addresses in the **/etc/hosts** file, then checks the DNS information in the **/etc/resolv.conf** file.

The related file structure:

```sh
/etc/
├── rc.conf              # system boot configuration file
├── resolv.conf          # DNS resolver configuration file
└── resolvconf.conf      # resolvconf service configuration file
```

### The Local Address hosts File

The **/etc/hosts** file is a simple text database providing mappings from hostnames to IP addresses. Entries for local computers connected via a LAN can be added to this file for simple hostname resolution without setting up a DNS server. In addition, the **/etc/hosts** file can provide local records for Internet domains, reducing queries to external DNS servers.

For example, if there is a local instance of www/gitlab-ce in the local environment, you can add the following line to the **/etc/hosts** file:

```ini
192.168.1.150 git.example.com git
```

### Configuring a DNS Name Server

The way a FreeBSD system accesses the Internet domain name system (DNS) is controlled by resolv.conf(5). The most common entries in the **/etc/resolv.conf** file are:

| Entry | Description |
| ----- | ----------- |
| `nameserver` | The IP address of the name server the resolver should query. Servers are queried in the order listed, up to three |
| `search` | The search list for hostname lookups. Usually determined by the local hostname's domain |
| `domain` | The local domain |

A typical **/etc/resolv.conf** file is as follows:

```ini
search example.com
nameserver 223.5.5.5
nameserver 223.6.6.6
```

The `search` and `domain` options are mutually exclusive; if both are specified, only the last one takes effect. When DHCP is used, dhclient(8) usually rewrites the **/etc/resolv.conf** file with the information received from the DHCP server.

Because the Dynamic Host Configuration Protocol (DHCP) client rewrites /etc/resolv.conf through the resolvconf service when obtaining network configuration, if you manually edit this file, the configuration may be overwritten on a system restart.

If you want to use a manually configured DNS server without wanting the system to automatically overwrite it, you can disable the resolvconf service. Edit the **/etc/resolvconf.conf** file (create it if it does not exist) and write the line `resolvconf=NO`, which disables the system's automatic updating of the DNS configuration file.

### References

- FreeBSD Project. resolvconf[EB/OL]. [2026-03-26]. <https://man.freebsd.org/cgi/man.cgi?query=resolvconf&sektion=8>. The man page, providing complete technical documentation for the resolvconf tool, an important reference for DNS configuration management.
- FreeBSD Forums. **8.8.8.8** or **1.1.1.1** if set in etc resolv conf doesn't stay as an entry in the file after a network restart[EB/OL]. [2026-03-26]. <https://forums.freebsd.org/threads/8-8-8-8-or-1-1-1-1-if-set-in-etc-resolv-conf-doesnt-stay-as-an-entry-in-the-file-after-a-network-restart.85951/>. A real-world case analysis, providing a solution to prevent overwriting the DNS configuration.

## Network Troubleshooting

First check the following basic elements:

- Is the power connection normal?
- Is the router working normally?
- Are broadband fees or network fees paid?
- Is this a regional large-scale network outage?
- Is the computer's time correct?
- Is the network cable connected normally?
- Are the network services correctly configured?
- Is the firewall correctly configured?
- Is the network card supported by FreeBSD?

If the network card works normally but performance is poor, you can refer to tuning(7). Incorrect network settings can cause slow connections; the network configuration should also be checked.

A “No route to host” message means the system cannot route a packet to the target host. This is usually because a default route was not specified or the network cable is not connected. You can use the `route get <target address>` command to view the system's routing decision for a specific target, then check the output of `netstat -rn` to ensure there is a valid route to the host.

The error message `ping: sendto: Permission denied` is usually caused by a firewall misconfiguration. If you load the IPFW firewall module directly without configuring any rules, IPFW's default rule 65535 denies all traffic, even ping(8).

When enabling the firewall through rc.conf:

- The default value of `firewall_type` is `"UNKNOWN"`, in which no allow rules are added and only the default rule 65535 (deny all) takes effect;
- If `firewall_type` is explicitly set to `"open"`, IPFW adds an allow rule at rule 65000, overriding the default deny behavior.

PF and IPFilter allow all traffic by default when they have no rules.

## Viewing the Network Card Rate

To monitor traffic statistics for network interfaces in real time, you can use the `systat` tool's network-interface view. This command displays the received and transmitted traffic data for each network interface at the specified refresh interval:

```sh
# systat -ifstat 2
```

The `-ifstat` parameter specifies displaying network-interface information, and the number 2 indicates a refresh interval of 2 seconds.

## Viewing FreeBSD Download Traffic (bwm-ng)

To view more detailed network traffic statistics, you can install the `bwm-ng` tool, which provides multiple traffic display formats and interactive features:

```sh
# pkg install bwm-ng  # install bwm-ng
# bwm-ng
  bwm-ng v0.6.3 (probing every 0.500s), press 'h' for help
  input: getifaddrs type: rate
  /         iface                   Rx                   Tx                Total
  ==============================================================================
              em0:           2.04 MB/s            6.03 KB/s            2.05 MB/s
              lo0:           0.00  B/s            0.00  B/s            0.00  B/s
        vm-public:           2.04 MB/s            2.05 MB/s            4.09 MB/s
             tap0:           5.49 KB/s            2.04 MB/s            2.04 MB/s
  ------------------------------------------------------------------------------
            total:           4.09 MB/s            4.09 MB/s            8.18 MB/s
```

Press the letter d to switch the traffic display format, and h to view more usage methods.

## Appendix: /etc/rc.conf Network Configuration Examples

> **Note**:
>
> After modifying the **/etc/rc.conf** file, you need to restart the system or run the commands `service netif restart` and `service routing restart` in turn to apply the network changes.

Hostname (must not be empty, otherwise Xorg cannot be used):

```ini
hostname="ykla"
```

### The Dynamic DHCP Method

The dynamic DHCP method: make the network card igc0 use DHCP:

```ini
ifconfig_igc0="DHCP"
```

### The Static IP Method

The static IP method: set the IPv4 of network card igc0 to **192.168.5.77**, subnet mask **255.255.255.0**:

```ini
ifconfig_igc0="inet 192.168.5.77 netmask 255.255.255.0"
```

The default gateway / default route, usually the router's IP address:

```ini
defaultrouter="192.168.5.1"
```

Set an alias IPv4 **192.168.5.12** for the network card igc0, with subnet mask **255.255.255.255** (an all-`1` mask must be used when it is in the same subnet as the primary address), so as to have an additional IPv4 address:

```ini
ifconfig_igc0_alias0="inet 192.168.5.12 netmask 255.255.255.255"
```

> **Note**:
>
> If the alias address is in the same subnet as the primary address, the subnet mask must be set to 255.255.255.255 (0xffffffff); otherwise a duplicate-route error is produced. An alias in a different subnet uses that subnet's normal subnet mask.

Static routes:

```ini
static_routes="static1 static2" # ①
```

① In the **/etc/rc.conf** file, if you need to write multiple configuration items at once, you can only use the format `ABC_XYZ="xxx yyy ccc ddd"`. The following form is **incorrect**:

```ini
ABC_XYZ="xxx" # first line
ABC_XYZ="yyy"
ABC_XYZ="ccc"
ABC_XYZ="ddd"
```

because in this form the later `ABC_XYZ` configuration lines overwrite the earlier ones, so only the last line takes effect.

Example: to access the **192.168.50.0/24** address block (usable host IPs from **192.168.50.1** to **192.168.50.254**), send packets to **192.168.1.1** and have them forwarded:

```ini
route_static1="-net 192.168.50.0/24 192.168.1.1"
```

Example: to access the network **10.88.200.0/24** address block (usable host IPs from **10.88.200.1** to **10.88.200.254**), send packets to 10.10.10.254 and have them forwarded:

```ini
route_static2="-net 10.88.200.0/24 10.10.10.254"
```

## Exercises

1. Configure dual static IP addresses on a FreeBSD system, set different DNS servers respectively, use the `dig` command to verify each DNS server's resolution behavior, and analyze the query order and fault-tolerance mechanism of multiple DNS server entries in **/etc/resolv.conf**.

2. Modify the network interface's MTU (Maximum Transmission Unit) value to 9000 (jumbo frames), use `ping` to test connectivity, record the impact of MTU changes on large-packet transmission, and analyze the applicable scenarios of jumbo frames in local-area and wide-area networks.

3. Disable the `resolvconf` service, manually modify the **/etc/resolv.conf** file and restart the network services, verify whether the configuration persists, and analyze the mechanism by which `resolvconf` dynamically manages the DNS configuration.
