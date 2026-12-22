# 8.8 Building FreeBSD Binary Packages (pkg)

This section explains how to build pkg binary packages yourself. The preceding sections all discussed installing ready-made packages from a software source; self-built packages are useful in two scenarios: distributing software you compiled yourself to other machines, and building on FreeBSD and packaging software that upstream provides only for Linux or only as source.

## The Structure of a pkg Package and the Local Database

A pkg package is a compressed tar archive with the extension `.pkg`, compressed with zstd by default (`pkg create` also supports txz, tbz, tgz, and uncompressed tar). You can view its contents directly with `tar`:

```sh
$ tar --zstd -tf hello-1.0.pkg
+COMPACT_MANIFEST
+MANIFEST
/usr/local/bin/hello
```

`+MANIFEST` is the package metadata in JSON format, recording the package name, version, dependencies, installation prefix, and so on; `+COMPACT_MANIFEST` is a condensed form of the same metadata. The remaining entries are the files the package carries, with their paths as the absolute paths after installation.

Note the location of pkg(8)'s local database. It is a single SQLite database file **/var/db/pkg/local.sqlite**; there is no per-package `/var/db/pkg/<package-name>-<version>/+MANIFEST` directory. Therefore, to read the metadata of an installed package, use `pkg query` rather than rummaging through the database directory for files:

```sh
# pkg query -e '%n = nginx' '%n %v %o'
nginx 1.28.0_1,3 www/nginx
```

The second argument of `pkg query` is the format string; `%n`, `%v`, and `%o` denote the package name, version, and origin (the `category/directory` form in Ports) respectively. For the complete list of format specifiers, see pkg-query(8).

> **Tip**
>
> Except for installing and uninstalling packages, which require `root` privileges, all the steps in this section's examples can be done as a regular user.

## Building a pkg Package

The process has three steps: prepare a staging directory whose structure matches the post-installation directory structure, write the metadata, and then call `pkg create`.

The following takes building a package that installs `/usr/local/bin/hello` as an example. First create the staging directory, whose internal structure matches the final post-installation location:

```sh
$ mkdir -p ~/hello-pkg/stage/usr/local/bin
$ mkdir -p ~/hello-pkg/meta
```

Write the file to be packaged:

```sh
$ cat > ~/hello-pkg/stage/usr/local/bin/hello << 'EOF'
#!/bin/sh
echo "hello from a pkg package"
EOF
$ chmod 755 ~/hello-pkg/stage/usr/local/bin/hello
```

Write `+MANIFEST` in the `meta` directory:

```json
{
  "name": "hello",
  "version": "1.0",
  "origin": "misc/hello",
  "comment": "A minimal example package",
  "desc": "A minimal example package used to demonstrate pkg create.",
  "maintainer": "you@example.com",
  "www": "https://example.com/",
  "prefix": "/usr/local",
  "deps": {}
}
```

For the meaning of the fields, see pkg-create(8). `name` and `version` together determine the package's file name; `origin` follows Ports' `category/directory` form; `comment` is a one-line summary, and `desc` is a longer description; `prefix` is the installation prefix, conventionally **/usr/local**.

`pkg create` packages only the files listed in the plist, so you also need to generate a plist. A plist is a list of file paths; a path starting with `/` is treated as an absolute path, otherwise it is treated as relative to `prefix`. Note that symbolic links must be included too: `-type f` matches only regular files, so if the staging directory contains symbolic links, you must also match `-type l`, otherwise those links will not be packaged.

```sh
$ cd ~/hello-pkg
$ find stage \( -type f -o -type l \) | sed 's|^stage||' > meta/files.plist
$ cat meta/files.plist
/usr/local/bin/hello
```

Then run `pkg create`. `-r` specifies the staging directory, `-p` specifies the plist, `-m` specifies the metadata directory, and `-o` specifies the output directory:

```sh
$ pkg create -r stage -p meta/files.plist -m meta -o out
$ ls out
hello-1.0.pkg
```

> **Tip**
>
> If the software was installed through Ports, you can rebuild a binary package directly from the installed package with `pkg create <package-name>`, for example `pkg create nginx`, without preparing a staging directory and metadata again.

## Declaring Dependencies in a Package

The `deps` field of `+MANIFEST` is used to declare runtime dependencies; its value is an associative array keyed by dependency package name, each item recording its origin and version:

```json
  "deps": {
    "xdg-utils": {
      "origin": "devel/xdg-utils",
      "version": "1.2.1"
    }
  }
```

`deps` must contain every package that the program actually needs at runtime. The basis for judging is which shared libraries it links against and which package provides those libraries—`pkg info -d`, after listing the direct dependencies, goes on to list the required shared libraries and their providers:

```sh
# pkg info -d curl
curl-8.22.0:
	brotli-1.2.0,1
	libidn2-2.3.8
	libnghttp2-1.69.0
	……
	brotli-1.2.0,1 (libbrotlidec.so.1)
	FreeBSD-clibs-15.1 (libc.so.7)
	libnghttp2-1.69.0 (libnghttp2.so.14)
	……
```

The content in parentheses is the shared library's file name, and the package before it is the provider of that library.

If you want to reuse the set of dependencies that an installed package linked against when it was built, you can read this dependency table directly from its metadata:

```sh
# pkg query -e '%n = curl' '%dn %do %dv'
brotli archivers/brotli 1.2.0,1
libidn2 dns/libidn2 2.3.8
libnghttp2 www/libnghttp2 1.69.0
……
```

`%dn`, `%do`, and `%dv` denote the dependency package's name, origin, and version respectively, exactly corresponding to the three fields that `deps` needs. Note that the query result is the dependencies of the queried package itself and does not include the queried package itself; if the program depends on files provided by the queried package itself (for example, linking against a shared library it installs), the package itself must also be written into `deps`.

After changing `deps` in the `+MANIFEST` of `hello` above to declare a dependency, rebuild with `pkg create` and install it to see the effect:

```sh
# pkg info -d hello
hello-1.0:
	xdg-utils-1.2.1
# pkg check -d hello
Checking hello: . done
```

## Install and Uninstall Scripts

Install and uninstall scripts can also be placed in the metadata directory; pkg(8) executes them at the corresponding stage (see pkg-script(5)). The file names and execution timing are as follows:

| File name | Execution timing |
| --------- | ---------------- |
| `+PRE_INSTALL` | Before installing files |
| `+POST_INSTALL` | After installing files |
| `+PRE_DEINSTALL` | Before deleting files |
| `+POST_DEINSTALL` | After deleting files |

The scripts need executable permission. Packages for desktop applications commonly use `+POST_INSTALL` to refresh the desktop database and the icon cache:

```sh
#!/bin/sh
# these two tools may not exist on systems without a desktop environment; neither case should make the installation fail
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database -q /usr/local/share/applications || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -q -t -f /usr/local/share/icons/hicolor || true
fi
```

## Installing, Verifying, and Uninstalling

The built package can be installed directly with `pkg install` and uninstalled with `pkg delete`; both require `root` privileges:

```sh
# pkg install ./out/hello-1.0.pkg
# hello
hello from a pkg package
# pkg delete -y hello
```

If you only want to view the package's contents without installing it, you can read the package file's metadata with `pkg info -F`, or view it directly with `tar`:

```sh
$ pkg info -F out/hello-1.0.pkg
hello-1.0
Name           : hello
Version        : 1.0
Origin         : misc/hello
Prefix         : /usr/local
……
$ tar --zstd -tvf out/hello-1.0.pkg
```

## Building for FreeBSD in GitHub Actions

The hosted runners provided by GitHub have no FreeBSD system, so FreeBSD packages cannot be built directly on them. The vmactions/freebsd-vm Action starts a FreeBSD virtual machine with QEMU on an Ubuntu runner, synchronizes the workspace into it, and executes the specified commands inside it:

```yaml
name: Build FreeBSD package

on: [push]

permissions:
  contents: read

jobs:
  package:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@v6
        with:
          persist-credentials: false

      - name: Build in the FreeBSD virtual machine
        uses: vmactions/freebsd-vm@v1
        with:
          release: '15.1'
          arch: x86_64
          mem: 8192
          cpu: 4
          envs: 'VERSION'
          run: |
            set -eu
            sh ./build-freebsd.sh
        env:
          VERSION: '1.0'

      - uses: actions/upload-artifact@v7
        with:
          name: freebsd-pkg
          path: out/*.pkg
```

Here `release` specifies the virtual machine's FreeBSD version, `envs` lists the environment variables to pass into the virtual machine, and the commands in `run` are executed inside the virtual machine. The virtual machine is started temporarily on each run, so the build script should complete the preparatory work such as installing dependencies (`pkg install`) itself.

Note the credential problem. By default, `actions/checkout` writes the repository credentials into the workspace's `.git` configuration, and the virtual-machine action synchronizes the entire workspace (including `.git`) into the virtual machine; once the build script or the code it invokes is tampered with, the credentials can be read out inside the virtual machine. Therefore the above uses `persist-credentials: false` to disable credential writing, and uses `permissions` to restrict the workflow token to read-only.

## Notes on Porting and Packaging

### Commands in Build Scripts Shadowed by Same-Named Programs

If some directory in the build tree (for example a Node.js project's `node_modules/.bin`) precedes the system directories in `PATH` and contains an executable with the same name as a system command, the script no longer calls the system command. A typical example is the bundler `pkg` in the Node.js ecosystem, which shares its name with FreeBSD's package manager pkg(8). In that case, call the system tool by absolute path:

```sh
# /usr/sbin/pkg query -e '%n = nginx' '%n %v'
```

### Installation Locations of Desktop Entries and Icons

When packaging a desktop application, the desktop entry should be installed at **/usr/local/share/applications/<name>.desktop**, and the icon should be installed at **/usr/local/share/icons/hicolor/<size>x<size>/apps/**, where `<size>` is the icon's pixel side length (such as 48x48, 256x256). If installed outside these two locations, the desktop environment will not recognize them.

### Platform Checks in Upstream Source Code

When building from source, the upstream code may hard-code the platform condition as Linux, for example using `#ifdef __linux__` to delimit a piece of implementation. Such code on FreeBSD goes down another branch, causing compilation failures or abnormal behavior, so FreeBSD must be included in the condition when porting. In addition, if upstream does not publish precompiled FreeBSD artifacts, local native modules need to be compiled from source, and the build environment must have the corresponding compilation toolchain.

## References

- FreeBSD Project. pkg-create -- a utility for creating software package distributions[EB/OL]. [2026-10-18]. <https://man.freebsd.org/cgi/man.cgi?query=pkg-create&sektion=8>. The parameters of `pkg create`, the `+MANIFEST` fields, and the plist format in this article all follow this.
- FreeBSD Project. pkg-query -- query information from the local package database[EB/OL]. [2026-10-18]. <https://man.freebsd.org/cgi/man.cgi?query=pkg-query&sektion=8>. The list of format specifiers for `pkg query`.
- FreeBSD Project. pkg -- package manager[EB/OL]. [2026-10-18]. <https://man.freebsd.org/cgi/man.cgi?query=pkg&sektion=8>. The local package database is located at the SQLite database file /var/db/pkg/local.sqlite.
- FreeBSD Project. pkg-script -- shell scripts that are run by pkg(8)[EB/OL]. [2026-10-18]. <https://man.freebsd.org/cgi/man.cgi?query=pkg-script&sektion=5>. The execution stages of install and uninstall scripts.
- vmactions. freebsd-vm[EB/OL]. [2026-10-18]. <https://github.com/vmactions/freebsd-vm>. Starts a FreeBSD virtual machine in GitHub Actions.

## Exercises

1. Build a package that outputs a message on installation and uninstallation respectively, and use `pkg info -F` to check whether the package contains these scripts.
2. Use `pkg query` to list the complete dependencies of an installed package, and explain the correspondence between its output and the `deps` field in `+MANIFEST`.
3. Build a pkg package for software you compiled yourself, and verify it by installing it with `pkg install` on another FreeBSD machine.
