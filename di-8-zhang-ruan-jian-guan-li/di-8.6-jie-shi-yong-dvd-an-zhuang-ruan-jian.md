# 8.6 Installing Software from DVD

## Mounting the DVD

Before installing software from a DVD, you first need to mount the DVD on the system. There are two mounting methods, suitable for a local ISO file and a physical DVD device respectively.

To mount an existing file-system image, use `mdconfig` to give the ISO file the specified name and a free unit number. Then reference that unit number to mount it at an existing mount point. After mounting, the files in the ISO file appear at the mount point.

```sh
DVD software-installation flow

  ISO file
      │
      │ mdconfig
      ▼
  /dev/md0
      │
      │ mount -t cd9660
      ▼
  /dist (mount point)
      │
      │ pkg install
      ▼
  software installation complete (offline)
```

This example attaches **FreeBSD-14.2-RELEASE-amd64-dvd1.iso** to the memory device **/dev/md0**, then mounts that memory device at **/dist**:

### Mounting a Local ISO Directly

```sh
# mdconfig -f /home/ykla/FreeBSD-14.2-RELEASE-amd64-dvd1.iso  # replace with the actual ISO path; use pwd to view the current path
md0
# mkdir -p /dist  # create the mount path; it must be this path
# mount -t cd9660 /dev/md0 /dist # the ISO cannot be mounted directly; it reports block device required
```

Note that `-t cd9660` specifies the ISO 9660 file system when mounting.

### Using the DVD Device Directly (Such as an ISO Image Mounted Directly Through a Virtual Machine)

Observe the mounting status of the ISO image:

```sh
# gpart show  # display the partition-table information of all disks in the system

……(useless disks omitted)……

=>      9  2356635  cd0  MBR  (4.5G)
        9  2356635       - free -  (4.5G)
```

As can be seen, `cd0` exists and its size matches expectations.

```sh
# mkdir -p /dist # create the mount point
# mount -t cd9660 /dev/cd0 /dist # mount the ISO
# ls /dist/ # view the mounting status
.cshrc		bin		lib		net		root		var
.profile	boot		libexec		packages	sbin
.rr_moved	dev		media		proc		tmp
COPYRIGHT	etc		mnt		rescue		usr
```

### Troubleshooting and Loose Ends

Because the path in `packages/repos/FreeBSD_install_cdrom.conf` is a fixed value and cannot be modified, if you change the **/dist** directory to another path, the environment-variable method does not work.

## Installing DVD Software Directly with Environment Variables

Make pkg use the specified software-repository path to install Xorg:

```sh
# env REPOS_DIR=/dist/packages/repos pkg install xorg
Updating FreeBSD_install_cdrom repository catalogue...
FreeBSD_install_cdrom repository is up to date.
All repositories are up to date.
Checking integrity... done (0 conflicting)
The following 1 package(s) will be affected (of 0 checked):

New packages to be INSTALLED:
	xorg: 7.7_3

Number of packages to be installed: 1

Proceed with this action? [y/N]:
```

To list the available software on the DVD:

```sh
# env REPOS_DIR=/dist/packages/repos pkg rquery "%n"
```

## Changing the Software Source to the DVD

### Creating the DVD Software Source

Copy `FreeBSD_install_cdrom.conf` into the **/etc/pkg/** directory:

```sh
# cp /dist/packages/repos/FreeBSD_install_cdrom.conf /etc/pkg/
```

### Test Installation

Install the Xorg graphics system:

```sh
# pkg install xorg
Updating FreeBSD_install_cdrom repository catalogue...
FreeBSD_install_cdrom repository is up to date.
All repositories are up to date.
Checking integrity... done (0 conflicting)
The following 1 package(s) will be affected (of 0 checked):

New packages to be INSTALLED:
	xorg: 7.7_3

Number of packages to be installed: 1

Proceed with this action? [y/N]:
```

## Ejecting the DVD and Releasing Resources

When the memory disk is no longer needed, its resources should be released back to the system. First unmount the file system, then use `mdconfig` to detach the disk from the system and release its resources. Continuing this example:

```sh
# umount /dist
# mdconfig -d -u 0
```

To determine whether any memory disks are still attached to the system, enter the `mdconfig -l` command.

## References

- FreeBSD Project. HOWTO: Install binary package without internet access[EB/OL]. [2026-03-25]. <https://forums.freebsd.org/threads/howto-install-binary-package-without-internet-acces.60723/>. The method for installing binary packages from a DVD in a networkless environment.
- FreeBSD Project. pkg(8) -- package manager[EB/OL]. [2026-04-17]. <https://man.freebsd.org/cgi/man.cgi?query=pkg&sektion=8>. The FreeBSD package-manager manual page.

## Exercises

1. Read the source code of `bsdconfig`, locate the cause of the `No pkg(8) database found!` error, and try to fix it so that it can use the DVD normally to install software.

2. Analyze the design in which the path is hard-coded to **/dist** in the DVD installation method, and refactor this mechanism to support a custom path.

3. Modify pkg's repository-configuration mechanism so that it supports using any directory on the local file system as a software source, and verify its usability in an offline environment.
