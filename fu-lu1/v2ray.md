# V2Ray

V2Ray is a proxy software program that supports multiple proxy protocols (VMess, Shadowsocks, and so on) and traffic routing. Its routing module can distribute traffic to different outbound proxies according to destination address, port, and other conditions, enabling flexible traffic splitting. On FreeBSD, V2Ray can be installed through pkg(8) or Ports.

Xray-core is a fork of V2Ray that optimizes performance and extends functionality while preserving the core features. The two have basically compatible configurations, and Xray can follow V2Ray's configuration method. Compared with Xray, V2Ray is slower to support some new protocols. Note: the VLESS protocol has been deprecated in V2Ray (the official documentation marks “VLESS is deprecated and may be removed”), and its active development (including enhancements such as XTLS and REALITY) takes place in Xray-core.

## Installing V2Ray

### Installing V2Ray

- Install using pkg:

```sh
# pkg install v2ray
```

- Or install using Ports:

```sh
# cd /usr/ports/net/v2ray/
# make install clean
```

### Installing Xray-core

Install Xray-core using pkg:

```sh
# pkg install xray-core
```

Or install Xray-core using Ports:

```sh
# cd /usr/ports/security/xray-core/
# make install clean
```

## Starting the Proxy Software

After installation, the proxy software must be started. If proxy nodes have already been configured on another platform (such as Windows) using a client like V2RayN, the configuration can be exported as a config.json file and copied to the FreeBSD system.

Start V2Ray with the specified configuration file:

```sh
# v2ray run -c /path/to/config.json
```

Start Xray with the specified configuration file:

```sh
# xray run -c /path/to/config.json
```

At this point the proxy software should have started successfully; this can be verified through the logs or process status.

## Configuring Proxy Parameters

Xray configuration files are basically compatible with V2Ray, but some advanced features are configured differently.

After the proxy software starts, the proxy parameters of the relevant software must be configured. V2Ray/Xray uses an inbound/outbound architecture: inbounds define how the proxy software receives traffic, and outbounds define how it forwards traffic.

Edit the config.json file and locate the corresponding inbounds property. inbounds is an array whose elements are inbound interface configurations, including the listen address, port number, and proxy protocol type. In the software that needs to use the proxy, set the proxy server address and port number to the corresponding values here.

### Configuring a Browser to Use the Proxy (Firefox as the Example)

#### Finding the Port

Open the config.json file and confirm the port number under the inbounds field. In configurations exported from Windows, the SOCKS5 port is usually 10808 and the HTTP port 10809.

For example, one inbound interface has `protocol` set to `http`, `listen` set to **127.0.0.1**, and `port` set to 10809. That is, this inbound interface listens for HTTP proxy requests on port 10809 of the local loopback address.

#### Firefox Settings

- Open Settings → Network Settings → Proxy.
- Select “Manual proxy configuration.”
- For the HTTP proxy: set the address to **127.0.0.1** and the port to 10809.
- For the SOCKS proxy: enter **127.0.0.1** as the SOCKS host and 10808 as the port.

> **Important**
>
> Check “Proxy DNS when using SOCKS v5” at the bottom, so that domain name resolution requests are also forwarded through the proxy server to bypass DNS poisoning.

### Configuring Terminal Command-Line Programs

Most terminal commands read the environment variables `HTTP_PROXY`, `HTTPS_PROXY`, and `ALL_PROXY` and automatically use the corresponding proxy according to their values.

The commands below work in sh, Bash, and Zsh (a temporary setting that takes effect only in the current session):

```sh
$ export HTTP_PROXY="http://127.0.0.1:10809" # set the HTTP proxy
$ export HTTPS_PROXY="http://127.0.0.1:10809" # set the HTTPS proxy
$ export ALL_PROXY="socks5://127.0.0.1:10808" # set the SOCKS5 proxy
```

For persistent configuration, use the per-user method.

After configuration, visit a web page in Firefox and watch the V2Ray log to confirm that browser traffic is forwarded through the proxy. Command-line programs in the terminal also access the network through the proxy, but some commands support environment variables differently; consult the specific software's proxy configuration method as needed.

## Splitting Proxy Traffic

Some addresses do not need to be accessed through the proxy server, such as domestic websites or local network resources; these need split handling.

Open the config.json file and locate the routing property. Its rules sub-property configures traffic splitting rules; each rule usually contains match conditions such as ip or domain. When an IP or domain matches a rule, V2Ray forwards the traffic to the corresponding outbound configuration according to outboundTag (for example, proxy means proxying, direct means direct connection, and block means blocking). Configure the domains or IPs that need splitting in the corresponding rules; for details, refer to the [V2Ray official documentation](https://www.v2fly.org/). Configuration files exported from a V2Ray client usually already contain default splitting rules.

V2Ray also provides two preset resource files, geosite.dat and geoip.dat: geosite.dat stores domain information by category, and geoip.dat stores IP address information by category. The resource file path can be specified by setting the environment variable `V2RAY_LOCATION_ASSET`; V2Ray automatically looks for geosite.dat and geoip.dat files under that path. For Xray, the `XRAY_LOCATION_ASSET` environment variable specifies the resource file path. Note: if using Xray, be sure to set the `XRAY_LOCATION_ASSET` environment variable correctly; otherwise the resource files may fail to load.

For example, a direct rule can be configured so that the cn domains in geosite go direct:

```json
      {
        "domain": [
          "geosite:cn"
        ],
        "outboundTag": "direct",
        "type": "field"
      },
```

The cn domain direct rules provided by the V2Ray community can be extended according to actual needs. Community-maintained geosite and geoip files can also be found on GitHub (such as [Loyalsoldier/v2ray-rules-dat](https://github.com/Loyalsoldier/v2ray-rules-dat)), which usually explain the “whitelist mode” and “blacklist mode” configurations in some detail.

## Troubleshooting and Unfinished Matters

### Xray Resource Files Fail to Load (geosite.dat/geoip.dat)

The relevant directory structure:

```sh
/usr/local/
├── bin/
│   ├── v2ray # V2Ray executable
│   └── xray # Xray executable
├── etc/
│   └── xray-core/
│       └── config.json # Xray configuration file
└── share/
    └── xray-core/
        ├── geosite.dat # domain category resource file
        └── geoip.dat # IP address category resource file
```

When using Xray, resource files may fail to load. On FreeBSD, the xray-core pkg installs resource files under **/usr/local/share/xray-core/**, but the program looks for them by default in the executable's directory, **/usr/local/bin/**. If startup reports the error `open /usr/local/bin/geosite.dat: no such file or directory`, one of the following two solutions can be used:

#### Temporary Terminal Run or Per-User Configuration

**Temporary run**

Specify the resource path through an environment variable; this works for a single run or a test scenario:

```sh
# env XRAY_LOCATION_ASSET=/usr/local/share/xray-core/ xray run -c /path/to/config.json
```

> **Tip**
>
> To run in the background, add an `&` at the end of the command. However, this does not detach the process from the current terminal session; to keep the process running after the terminal is closed, use `nohup` or `disown`.

**Persistent configuration**

Persist the configuration through the per-user method so that the environment variable takes effect automatically at every login, regardless of shell type. Edit the **~/.login_conf** file:

```ini
me:\
	:setenv=XRAY_LOCATION_ASSET=/usr/local/share/xray-core/:
```

After editing, run the following command to update the login capabilities database:

```sh
$ cap_mkdb ~/.login_conf
```

After configuration, log in again for the change to take effect. For system service operation (such as rc.conf), no such configuration is needed because system services inject environment variables through sysrc.

Create symbolic links so that Xray can find the resource files no matter where it is started:

```sh
# ln -s /usr/local/share/xray-core/geosite.dat /usr/local/bin/geosite.dat
# ln -s /usr/local/share/xray-core/geoip.dat /usr/local/bin/geoip.dat
```

#### System Service Operation

**Place the configuration file:**

First, move the configuration to the system default directory and fix the permissions:

```sh
# cp /path/to/config.json /usr/local/etc/xray-core/config.json
# chown -R v2ray:v2ray /usr/local/etc/xray-core/      # recursively change ownership of /usr/local/etc/xray-core/ (and files such as config.json) to the v2ray user and group.
```

- FreeBSD's `security/xray-core` does not create a separate `xray` user/group; it reuses `v2ray:v2ray` from `net/v2ray`, to maintain consistency in user permission management.

If other `.json` sample files exist in the **/usr/local/etc/xray-core/** directory, remove them, because Xray may scan all JSON files in the directory and this could cause configuration conflicts.

**Configure the rc.conf file:**

Run the following commands to enable the service and inject the environment variable:

```sh
# sysrc xray_enable="YES"
# sysrc xray_config="/usr/local/etc/xray-core"      # point to the xray-core proxy configuration directory, generated automatically when xray-core is installed
# sysrc xray_env="XRAY_LOCATION_ASSET=/usr/local/share/xray-core"      # points to the xray-core resource file directory
```

**Service management:**

- Start: `service xray start`
- Stop: `service xray stop`
- Re-enable autostart: use `service xray enable`
