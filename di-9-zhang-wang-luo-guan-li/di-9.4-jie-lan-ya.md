# 9.4 Bluetooth

Bluetooth is a wireless technology used to create personal networks in the 2.4 GHz license-free band, with a typical range of about 10 meters. Such networks are usually formed on demand by portable devices (such as phones, handheld devices, and laptops). Unlike Wi-Fi, Bluetooth provides a higher level of service protocols, such as FTP-like file servers, file push, voice transmission, and serial-line emulation.

This section introduces the method of using a USB Bluetooth adapter on a FreeBSD system, as well as various Bluetooth protocols and utilities.

## Loading Bluetooth Support

FreeBSD's Bluetooth protocol stack is implemented on the Netgraph framework. A USB Bluetooth adapter needs the `ng_ubt` kernel module loaded. To have it loaded automatically at boot, write the following configuration into **/boot/loader.conf**:

```ini
ng_ubt_load="YES"
```

Implementing Bluetooth functionality depends on several system services working together. Add the following configuration to **/etc/rc.conf** (or use the `service` command to enable it):

```ini
hcsecd_enable="YES"
sdpd_enable="YES"
bthidd_enable="YES"
```

You can also enable and start the relevant services with the following commands:

```sh
# service hcsecd enable  # enable the hcsecd service
# service sdpd enable    # enable the sdpd service
# service bthidd enable  # enable the bthidd service
# service hcsecd start   # start the hcsecd service immediately
# service sdpd start     # start the sdpd service immediately
# service bthidd start   # start the bthidd service immediately
```

Description of the related components:

| Component | Description |
| --------- | ----------- |
| `ng_ubt` | The Netgraph USB Bluetooth driver, providing transport-layer support for USB Bluetooth adapters; the foundational driver of the Bluetooth protocol stack |
| `hcsecd` | Manages the link keys and PIN codes of Bluetooth devices, responsible for the security authentication of Bluetooth devices |
| `sdpd` | The Bluetooth Service Discovery Protocol daemon, responsible for discovering and advertising Bluetooth services |
| `bthidd` | Supports Bluetooth HID (Human Interface Device) devices, such as Bluetooth mice and keyboards |
| `hccontrol` | Through hccontrol(8) you can control the Bluetooth HCI lower-level interface, including querying device status, scanning nearby devices, managing connections, and so on; it is the core tool for Bluetooth debugging |

## Pairing a Bluetooth Mouse

Using a Logitech M337 mouse as an example, you need to long-press the pairing button at the bottom of the mouse until the indicator light blinks quickly, putting it into a discoverable pairing mode.

Run the `bluetooth-config scan` command with root privileges to scan for nearby available Bluetooth devices and complete the device pairing and addition according to the prompts:

```sh
# bluetooth-config scan
Scanning for new Bluetooth devices (Attempt 1 of 5) ... done.
Found 1 new bluetooth device (now scanning for names):
[ 1] 34:88:5d:12:34:56  "Bluetooth Mouse M336/M337/M535" (Logitech-M337)
Select device to pair with [1, or 0 to rescan]: 1

This device provides human interface device services.
Set it up? [yes]:
```

## Appendix: Intel Bluetooth

Intel wireless adapters driven by iwm, iwx, or iwlwifi usually integrate Bluetooth functionality, and the microcode required by the Bluetooth hardware can be loaded by installing the **comms/iwmbt-firmware** firmware package.

- Install with pkg (the binary package manager):

```sh
# pkg install iwmbt-firmware
```

- Install with Ports:

```sh
# cd /usr/ports/comms/iwmbt-firmware/
# make install clean
```

Bluetooth devices are connected through the USB bus; you can use the `usbconfig` tool to view all USB devices (including Bluetooth devices). If the firmware is not loaded automatically at system startup, you can load it manually. For example, if the Bluetooth device is identified as `ugen1.5`, you can execute:

```sh
# iwmbtfw -d ugen1.5 -f /usr/local/share/iwmbt-firmware/
```

> **Note**
>
> FreeBSD's Bluetooth protocol-stack initialization script (**/etc/rc.d/bluetooth**) may lock the device during the system service-startup phase (when the Bluetooth HID daemon tries to open the device). Therefore, you must run `iwmbtfw` to load the firmware before starting the Bluetooth protocol stack; otherwise a complete power-cycle reboot or suspend-resume cycle is required to unlock the device.

## Troubleshooting and Loose Ends

### Automatically Disconnecting After Pairing and Connecting

This problem may be caused by the bthidd service's cached device information being inconsistent with the actual device status. Solution: delete the `bd_addr` line corresponding to the mouse in the **/var/db/bthidd.hids** file (this line contains the device's Bluetooth address, in the format `xx:xx:xx:xx:xx:xx`, such as `34:88:5d:12:34:56`) to clear the old pairing information.

After completing the above, restart the Bluetooth HID daemon service to make the changes take effect:

```sh
# service bthidd restart
```
