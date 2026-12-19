# 9.6 System Proxy

Proxy technology is a fundamental concept in computer networking; its core principle is to introduce an intermediate node between the client and the target server, which forwards requests and responses on the client's behalf.

## How Proxies Work

The proxy workflow can be summarized as: the client initiates a request → the request is redirected to the proxy server → the proxy server forwards the request to the target server → the target server responds to the proxy server → the proxy server returns the response to the client. In this process, the target server learns the address of the proxy server, not the client's real address.

Proxies fall into three categories by deployment mode:

| Type | Description | Typical use |
| ---- | ----------- | ----------- |
| **Forward Proxy** | The client explicitly configures the proxy address, and the proxy initiates requests to external servers on the client's behalf | Breaking through network access restrictions and caching acceleration |
| **Reverse Proxy** | The proxy receives client requests on behalf of the server, and the client does not know the real server's address | Load balancing, SSL termination, and static-content caching |
| **Transparent Proxy** | The client requires no configuration, and a network device (such as a router) redirects traffic to the proxy | Content filtering and traffic monitoring on enterprise networks |

A comparison of the data flow of the three proxy modes:

```sh
Proxy mode comparison

  Forward Proxy
  Client ──→ Proxy ──→ Target
  (proxy known)  (acts for client)  (sees only proxy IP)

  Reverse Proxy
  Client ──→ Proxy ──→ Real server
  (real server unknown)  (acts for server)  (hidden in the backend)

  Transparent Proxy
  Client ──→ Gateway/router ──→ Proxy ──→ Target
  (unaware)    (traffic redirected)  (transparent interception)
```

Before configuring a system proxy, you need to understand the environment-variable configuration method FreeBSD provides.

## Configuring the HTTP_PROXY Proxy

By setting environment variables such as HTTP_PROXY, HTTPS_PROXY, and ALL_PROXY, you can make most command-line tools forward traffic through the proxy. The configuration methods follow.

### Temporarily Setting It

Temporarily set the proxy environment variable in the current shell session:

```sh
$ export HTTP_PROXY=http://192.168.X.X:7890
```

> **Warning**
>
> The IP address and port number **192.168.X.X:7890** in the example need to be replaced with the actual proxy endpoint.

Cancel the HTTP proxy environment variable that has been set:

```sh
$ unset HTTP_PROXY
```

### Persistent Configuration (The User-Class Method)

Persist the configuration through the user-class method, so that the proxy environment variable takes effect automatically at each login, regardless of the shell type. Edit the **~/.login_conf** file:

```ini
me:\
	:setenv=HTTP_PROXY=http://192.168.X.X:7890,HTTPS_PROXY=http://192.168.X.X:7890:
```

After editing, you need to run the following command to update the login-capability database:

```sh
$ cap_mkdb ~/.login_conf
```

It takes effect after you log in again.

## Configuring a Git Proxy

Git supports setting a proxy through configuration items such as `http.proxy` and `core.gitProxy`.

## Configuring a Proxy for a Browser

### Chrome Command Options

[chromium](https://www.chromium.org/) is the open-source version of Google Chrome and supports many command-line parameters.

The Chromium browser has no separate proxy-configuration interface in the **~/.config** and other directories, but it supports setting a proxy through the `http_proxy`/`https_proxy` environment variables (in a non-GNOME/KDE environment) and startup parameters.

You can specify the proxy server and port in the following format:

```sh
--proxy-server="<IP address>:<port>"
```

Launch Chrome and use the specified local proxy server:

```sh
$ chrome --proxy-server="127.0.0.1:1234"
```

The HTTP protocol is used by default. Specify a SOCKS proxy server and port:

```sh
--proxy-server="socks://<IP address>:<port>"
```

Specify a SOCKS4 proxy server and port:

```sh
--proxy-server="socks4://<IP address>:<port>"
```

To make Chromium launch through the proxy by default in the graphical interface, you can modify the desktop launcher file to achieve a persistent configuration.

Find the desktop file created for Chromium by the desktop environment, usually located in the **~/.local/share/applications/** directory:

Open the Chromium desktop file `chromium-browser.desktop` with an editor, find the `Exec=chrome %U` line, and add the required parameter after it:

```ini
Comment[zh_CN]=Google web browser based on WebKit
Comment=Google web browser based on WebKit
Encoding=UTF-8
Exec=chrome %U
GenericName[zh_CN]=
......
```

Launch Chromium and use the specified proxy server:

```ini
Exec=chrome %U --proxy-server="192.168.2.163:20172"
```

> **Tip**
>
> The **192.168.2.163** and `20172` in the above example are placeholders that must be replaced with actual values.

### Configuring a Proxy for Firefox Separately

In the Firefox browser's settings page, the Network Settings tab provides a graphical proxy-configuration module.

![Firefox Proxy Settings](../.gitbook/assets/firefox-proxy.png)

### References

- Owynn, graudeejs, rjohn, olli@, Sevendogsbsd, kpedersen. chromium proxy settings page doesn't exist[EB/OL]. [2026-03-25]. <https://forums.freebsd.org/threads/chromium-proxy-settings-page-doesnt-exist.31927/>. Provides a practical solution for Chromium proxy configuration under FreeBSD.

## Exercises

1. Modify Chromium's desktop file so that it launches by default using a SOCKS5 proxy, verify whether its DNS queries are forwarded through the proxy, and analyze the impact of the `--proxy-server` parameter on the DNS resolution path.

2. Write a proxy-toggle script for csh and sh respectively; after setting the proxy, use `tcpdump` to verify the actual network-traffic paths of commands such as git and fetch, and analyze the differences in the environment-variable case conventions of different shells and their normative source.

3. Write a shell script for Firefox that automatically switches the proxy by modifying its `prefs.js` configuration file, and compare the differences in user-controllability between the Firefox configuration-file method and the Chromium command-line-parameter method.
