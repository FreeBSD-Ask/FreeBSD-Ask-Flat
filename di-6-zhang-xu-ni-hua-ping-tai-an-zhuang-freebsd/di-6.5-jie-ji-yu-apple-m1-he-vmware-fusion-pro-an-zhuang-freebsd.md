# 6.5 Installing FreeBSD Based on Apple M1 and VMware Fusion Pro

In the environment of macOS 15.7.3 and VMware Fusion Professional 26H1 (25388279), FreeBSD 16.0 can be installed and run normally.

> **Note**
>
> macOS 14 is not recommended; it may cause the keyboard to be unable to input because of compatibility problems, which requires special attention.

## Downloading FreeBSD

First, download the FreeBSD image suitable for the Apple M1 architecture. Apple M1 uses the ARM architecture, so download the image with `aarch64` in its name. **Never** download an image of the `amd64` architecture, otherwise the virtual machine will not run properly.

## Configuring the Virtual Machine

After the image is downloaded, begin configuring the virtual machine. Click “Create a custom virtual machine,” then click “Continue”:

![Create a custom virtual machine](../.gitbook/assets/vmware-fusion-1.png)

On the operating-system selection screen, click “Other,” and on the right choose the latest “FreeBSD 15 64-bit Arm” (Fusion currently has only the 15 template, but it applies to 16 as well), then click “Continue”:

![Select the operating system](../.gitbook/assets/vmware-fusion-1-2.png)

Select the virtual disk: check “Create a new virtual disk,” whose capacity can be adjusted later. Then click “Continue”:

![Select the virtual disk](../.gitbook/assets/vmware-fusion-1-3.png)

On the “Finish” page, after previewing the configuration, click “Continue”:

![Finish](../.gitbook/assets/vmware-fusion-1-4.png)

On the “Name the Virtual Machine” page, “Save As” can set the virtual-machine name; here it is set to “FreeBSD 16 64-bit Arm,” and the tag and location can both be customized. Then click “Save”.

![Name the virtual machine](../.gitbook/assets/vmware-fusion-1-5.png)

After the creation is complete, open the virtual-machine settings.

Adjust the number of processors and the memory capacity. The default memory configuration may be insufficient (`4096 MB` is 4 GB); appropriately increase it.

![Number of processors and memory capacity](../.gitbook/assets/vmware-fusion-1-6.png)

After adjusting the virtual-disk capacity, click “Apply”.

![Adjusting the virtual-disk capacity](../.gitbook/assets/vmware-fusion-1-7.png)

Connect the CD/DVD device and check “Connect CD/DVD Drive”.

![CD/DVD device](../.gitbook/assets/vmware-fusion-1-8.png)

Click “Choose a disc or disc image” and select the downloaded FreeBSD image.

![Choose the image](../.gitbook/assets/vmware-fusion-1-9.png)

## Installing the FreeBSD Virtual Machine

![Installation Interface](../.gitbook/assets/vmware-fusion-5.png)

![Installation Interface](../.gitbook/assets/vmware-fusion-6.png)

## Virtual-Machine Enhancement Tools

- Install with pkg:

```sh
# pkg ins open-vm-tools
```

- Install with Ports:

```sh
# cd /usr/ports/emulators/open-vm-tools/
# make install clean
```

No additional configuration is needed.

## Adjusting the Resolution

Writing `efi_max_resolution="1080p"` into the **/boot/loader.conf** file sets the virtual machine's resolution to 1920x1080. See the chapter on virtual consoles and terminals.

## Configuring the Desktop

![Desktop Interface](../.gitbook/assets/vmware-fusion-7.png)
