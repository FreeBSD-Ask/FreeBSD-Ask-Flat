# Mihomo

Mihomo is a derivative of the Clash series and is included in the FreeBSD Ports tree (net/mihomo). This section gives the installation and basic configuration steps.

## Installing Mihomo

Install using pkg:

```sh
# pkg install mihomo
```

Or install using Ports:

```sh
# cd /usr/ports/net/mihomo/
# make install clean
```

## Mihomo File Structure

The file structure of Mihomo is as follows:

```sh
/usr/
├── ports/
│   └── net/
│       └── mihomo/ # Mihomo Ports directory
├── local/
│   ├── bin/
│   │   └── mihomo # Mihomo executable
│   └── etc/
│       └── rc.d/
│           └── mihomo # Mihomo RC service script
└── etc/
    └── rc.conf # system service configuration file
```

Mihomo can also run the Linux version through FreeBSD's Linux binary compatibility layer, but using the native FreeBSD version (net/mihomo) is recommended first; the compatibility layer is only a fallback.

## RC Script

A merge request has been submitted to the Ports maintainers ([Bug 291295 - net/mihomo: Add rc.conf and some Post-installation](https://bugs.freebsd.org/bugzilla/show_bug.cgi?id=291295)) to add system service management support for Mihomo; at the time of writing there has been no response. Before the official integration is complete, the custom RC script provided below can be used for service management.

### Custom RC Script

To make it easier to manage the Mihomo service, the following script can be used. Save the script as mihomo, place it in **/usr/local/etc/rc.d/**, then grant execute permission with the root account: `chmod +x /usr/local/etc/rc.d/mihomo`.

```sh
#!/bin/sh

. /etc/rc.subr   # include the rc.d script framework, the standard prerequisite for FreeBSD service scripts

name="mihomo"    # define the service name, used to identify and manage the service
desc="mihomo server"    # service description
rcvar="mihomo_enable"    # service switch variable, controlling whether the service starts at boot

: ${mihomo_datadir:="/var/run/mihomo"}
: ${mihomo_user:="root"}    # default user; if another user is used, ensure that the mihomo_datadir directory, $pidfile, and log files are writable
: ${mihomo_extra_flags:=""}	# extra arguments for mihomo, used to pass custom startup options

procname="/usr/local/bin/mihomo"    # used together with pidfile to detect the service process
pidfile="${mihomo_datadir}/mihomo.pid"    # stores the process identifier (Process ID, PID) of the main process, used together with procname to detect the service process
logfile="${mihomo_datadir}/mihomo.log"
start_cmd="mihomo_start"    # sets the start command to call the mihomo_start function; stop and other commands are implemented by the rc.d framework by default
extra_commands="init reconfig regeoip"    # registers extra custom commands, extending the standard command set of the rc.d framework
reconfig_cmd="mihomo_reconfig"    # specifies that the reconfig command calls the mihomo_reconfig function, used to download the config.yaml file
regeoip_cmd="mihomo_regeoip"    # specifies that the regeoip command calls the mihomo_regeoip function, used to download the geoip.dat file; mihomo_extra_flags="-m" can be used to specify that this file is used
init_cmd="mihomo_init"    # specifies that the init command calls the mihomo_init function; creates the data directory and sets its owner to avoid read/write permission issues when running as an ordinary user

mihomo_start()
{    # start mihomo with daemon; the -p option makes daemon manage the pidfile automatically and clean up when the process exits
	daemon -u ${mihomo_user} -p "$pidfile" -o "${logfile}" $procname -d "${mihomo_datadir}" -f "${mihomo_datadir}/config.yaml" ${mihomo_extra_flags}
}
mihomo_reconfig()
{
	startmsg "begin to refresh config.yaml"
	startmsg "config.yaml : ${mihomo_config}"
	if ( fetch -o ${mihomo_datadir}/config.yaml.new "${mihomo_config}" );then
		mv ${mihomo_datadir}/config.yaml.new ${mihomo_datadir}/config.yaml    # a successful download overwrites the existing configuration; a failed download keeps it
        startmsg "rename config.yaml.new to config.yaml"
	else
		err "fetch config.yaml failed! check ${mihomo_config}!"
	fi
}
mihomo_regeoip()
{
	startmsg "begin to refresh geoip.dat"
	startmsg "geoip.dat : ${mihomo_geoip}"
	if ( fetch -o ${mihomo_datadir}/geoip.new "${mihomo_geoip}" );then
		mv ${mihomo_datadir}/geoip.new ${mihomo_datadir}/geoip.dat
        startmsg "rename geoip.new to geoip.dat"
	else
		err "fetch geoip.dat failed! check ${mihomo_geoip}"
	fi
}
mihomo_init()
{
	startmsg "begin init"
	install -d -m 0700 -o ${mihomo_user} ${mihomo_datadir}
    startmsg "all data is in ${mihomo_datadir}"
    startmsg "remember reconfig/regeoip before start"
}

load_rc_config $name
run_rc_command "$1"
```

### Available Parameters and Options

The RC script provides several command-line arguments and configuration options; the common ones are listed below. These commands write the configuration directly to the **/etc/rc.conf** file; if the configuration is wrong, edit the corresponding line directly.

- Enable the Mihomo service and set it to start at boot:

```sh
service mihomo enable
```

- Start the Mihomo service process:

```sh
service mihomo start
```

- Stop the Mihomo service process:

```sh
service mihomo stop
```

- View the running status of the Mihomo service:

```sh
service mihomo status
```

- Specify the subscription URL (the example address is for demonstration only and must be replaced with a valid link):

```sh
sysrc mihomo_config="https://xxxx.yyy"
```

- GeoIP data enables traffic splitting or rule matching based on the geographic attribution of IP addresses:

```sh
sysrc mihomo_geoip="https://github.com/MetaCubeX/meta-rules-dat/releases/download/latest/geoip.dat" # optional, but recommended
```

- Specify extra arguments for Mihomo:

```sh
sysrc mihomo_extra_flags="-m" # optional, but recommended
```

- `-m`: enables geodata mode, making Mihomo match rules using geoip.dat and geosite.dat files (DAT format) rather than the default MMDB format (Country.mmdb).

- Specify the user identity for running the Mihomo service:

```sh
sysrc mihomo_user="mihomo"  # the default user is root
```

- Specify the data directory for Mihomo:

```sh
sysrc mihomo_datadir="/var/run/mihomo"
```

The relevant file structure:

```sh
/var/
└── run/
    └── mihomo/ # Mihomo data directory
        ├── mihomo.pid # process identifier (Process ID, PID) file
        ├── mihomo.log # log file
        ├── config.yaml # configuration file
        └── geoip.dat # GeoIP data file
```

- Initialize the Mihomo data directory and prepare the service runtime environment:

```sh
service mihomo init
```

- Update the subscription configuration. Run this before `start` to ensure the configuration file is up to date:

```sh
service mihomo reconfig
```

- Update the GeoIP geolocation database:

```sh
service mihomo regeoip # recommended on first enable; IP geolocation data changes slowly and need not be updated frequently
```

### Minimal RC Example

The simplest configuration example follows; modify it as needed after understanding its meaning and write it to **/etc/rc.conf**:

```ini
mihomo_config="https://xxx.yyy" # actual subscription URL, to be replaced with a valid link
mihomo_geoip="https://github.com/MetaCubeX/meta-rules-dat/releases/download/latest/geoip.dat" # GeoIP data
mihomo_enable="YES" # enable at boot / service entry
```

### Unfinished Matters

The following questions remain to be investigated:

- How to implement splitting among the three modes “direct,” “proxy,” and “global”?

- How to implement a TUN virtual network card proxy? TUN mode can intercept network traffic at a lower layer.

- How to test node speed according to a subscription link?

- How to specify a particular node in a proxy group in the subscription link (for example, using only a proxy node located in the United States)? This involves fine-grained selection of proxy nodes.

## Clash for FreeBSD

### Environment Preparation

The default login shell on FreeBSD is sh rather than bash; switch to `bash` before running the following commands:

```shell
$ bash
```

Using a `root` account is recommended.

```shell
# pkg update
# pkg install -y bash curl gtar gzip
```

Notes:

- The scripts currently run through `bash`.
- The `freebsd-rc` backend depends on `service` and **/usr/local/etc/rc.d**.
- TUN mode additionally depends on `tun2socks` (the install script attempts to install it automatically).

### Installation and Initialization

```shell
$ git clone --branch master --depth 1 https://github.com/wenyinos/clash-freebsd.git
$ cd clash-freebsd
$ export KERNEL_TYPE=mihomo
# bash install.sh
```

First configuration:

```shell
$ clashctl add <subscription URL> <name>
$ clashctl use
$ clashctl select
$ clashctl select <policy group> <node>
$ clashon
$ clashctl status
```

Notes:

- `clashctl select` switches nodes interactively.
- `clashctl select <policy group> <node>` switches non-interactively, for example `clashctl select PROXY DIRECT`.
- Either of the two node-switching methods can be chosen; the one executed later overwrites the earlier choice.

### FreeBSD Service Management (rc.d)

The default system installation uses the `freebsd-rc` backend; the service name is `clash_freebsd`.

```shell
# service clash_freebsd status
# service clash_freebsd start
# service clash_freebsd stop
# service clash_freebsd restart
```

Manage whether the kernel service starts at boot:

```shell
# clashctl autostart on
# clashctl autostart status
# clashctl autostart off
```

Notes:

- `clashctl autostart on` only controls whether the rc.d service starts with the system.
- The `service` and `autostart` commands need root privileges (use root).
- Even when autostart is off, `clashctl on` / `clashctl off` can still start and stop the service manually.
- FreeBSD autostart configuration file: **/etc/rc.conf.d/clash_freebsd**.

### Tun and Routing Diagnostics (FreeBSD)

The upstream mihomo kernel does not include a TUN implementation on FreeBSD (sing-tun supports only Linux/Windows/macOS); this project provides a TUN backend through `tun2socks`, leaving the mihomo kernel unchanged.

```shell
# pkg install -y tun2socks
# clashctl tun on
# clashctl tun off
# clashctl tun status
# clashctl tun doctor
$ route -n get default
$ netstat -rn -f inet
```

Notes:

- `tun2socks` creates a **/dev/tun\*** device (default **/dev/tun0**) and forwards traffic through mihomo's SOCKS port (**127.0.0.1:7890**).
- `tun on/off` needs root privileges; `tun status/doctor` can be run by an ordinary user.
- After enabling, the default route switches to **tun0**, and direct routes are added automatically for the current SSH peer, private networks (**10/8**, **172.16/12**, **192.168/16**), and the proxy server IP, avoiding SSH disconnection and traffic loops.
- UDP requires a node that supports UDP; using a UDP-capable node for DNS is recommended.
- After disabling, the original default route is restored automatically and the TUN device is destroyed.

When Tun is not working, check these first:

- `tun on/off` needs root privileges
- `ls -l /dev/tun*`
- `kldstat -m if_tun`
- whether the default route has been taken over by the tun interface

### Common Troubleshooting Commands

```shell
$ clashctl doctor
$ clashctl logs
$ clashctl logs mihomo
$ clashctl config regen
```

### Uninstallation

```shell
# bash uninstall.sh
```

Completely clean up runtime data:

```shell
# bash uninstall.sh --purge-runtime
```

### References

- wenyinos. 一个更完整、更优雅的 FreeBSD Clash / Mihomo 运行平台[EB/OL]. [2026-04-26]. <https://github.com/wenyinos/clash-freebsd>. Provides a complete deployment solution for the Clash proxy on FreeBSD, supporting subscription link management.

### Unfinished Matters

Decouple from Bash and support the default sh, to better fit the FreeBSD default environment.
