# Glossary

This glossary collects the technical terms used in this book, arranged in the order of their first appearance in the main text. The second column keeps the original Chinese term for reference.

| Term | Chinese | Description |
| ---- | ------- | ----------- |
| Operating System | 操作系统 | System software that manages computer hardware and software resources, provides common services to programs, and acts as the interface between users and the hardware |
| Time-Sharing System | 分时系统 | An operating system that lets several users share one computer at once by dividing CPU time into slices served in rotation |
| Kernel | 内核 | The resident core of an operating system; it manages processes, memory, device drivers, files, and networking |
| Microkernel | 微内核 | A kernel architecture that runs only the most basic services in kernel mode, implementing the rest as user-mode processes |
| Monolithic Kernel | 宏内核 | A kernel architecture that runs process management, memory management, file systems, and device drivers in kernel space. Also called a monolithic kernel |
| UNIX Philosophy | UNIX 哲学 | A software-engineering methodology derived from UNIX development practice, emphasizing small, precise tools, one task per program, prototyping first, and portability over efficiency |
| Portability | 可移植性 | How easily software moves between hardware platforms or operating-system environments and still runs correctly |
| Free Software | 自由软件 | Software that grants users the freedom to run, copy, distribute, study, modify, and improve it |
| copyleft | 著佐权 | A licensing approach, similar to GPL terms, that constrains derivative works, for example by requiring source code to be published |
| Open Source Software | 开源软件 | Software whose source code is public and that users may freely use, modify, and distribute |
| Proprietary Software | 专有软件 | Non-free software, also called private software. Users may not freely use, modify, or distribute it; most commercial software falls into this category |
| License | 许可证 | A legal agreement authorizing others to use, modify, or distribute software |
| GNU | / | GNU's Not Unix, an operating-system project initiated by the Free Software Foundation |
| GPL | / | GNU General Public License, a strong copyleft license |
| BSD License | / | A permissive open source license that allows commercial use and closed-source derivatives |
| BSD | 伯克利软件发行版 | Berkeley Software Distribution, an operating-system distribution improved and extended from AT&T UNIX by the University of California, Berkeley, later developed by the Computer Systems Research Group (CSRG); an important branch in the technical evolution of UNIX |
| UNIX-like | 类 UNIX | Operating systems that behave like UNIX but are not necessarily certified under the SUS |
| Distribution | 发行版 | A complete operating system packaged and released around a kernel and its accompanying software |
| Kernel Module | 内核模块 | A code segment that can be loaded into or unloaded from the kernel at runtime, extending kernel functionality without recompiling the kernel |
| Base System | 基本系统 | The combination of the kernel and userland (called world in FreeBSD), that is, every component from the src source tree |
| Userland | 用户空间 | The runtime environment outside the kernel, where applications execute |
| ABI | 应用程序二进制接口 | Application Binary Interface, the binary interface standard between applications and the operating system |
| RELEASE | 稳定版 | An official release suitable for production environments |
| STABLE | / | FreeBSD's fixed development branch, which guarantees ABI stability while remaining under development |
| CURRENT | / | FreeBSD's main development branch, comparable to the head or main branch of a typical project; it carries the latest changes but may be unstable |
| MFC | 合并自 CURRENT | Merge From CURRENT, the FreeBSD development process of merging changes from the CURRENT branch into stable branches |
| Jail | / | An operating-system-level isolation technology built on chroot that achieves lightweight virtualization through isolation of the file system, processes, network, and users; one of the earliest important practices of modern container technology |
| ZFS | / | Originally an abbreviation for Zettabyte File System, no longer officially treated as an acronym. An advanced storage system combining a file system and a logical volume manager, using a copy-on-write transaction model with strong data-integrity protection, efficient compression, and a scalable storage architecture |
| OpenZFS | / | The open-source community version of ZFS, which unifies open-source ZFS development |
| bhyve | / | BSD Hypervisor, the hypervisor built into FreeBSD |
| DTrace | / | Dynamic Tracing, a dynamic tracing framework originally developed by Sun Microsystems and first released with Solaris 10; it can debug kernel and application problems in production systems in real time |
| Capsicum | / | A lightweight operating-system capability and sandbox framework for application sandboxing |
| PF | 包过滤器 | Packet Filter, firewall software originating in OpenBSD, offered as an optional firewall in FreeBSD, supporting features such as ALTQ traffic shaping |
| Netgraph | / | FreeBSD's network-graph framework, providing a graph-based abstraction and programmable interconnection of kernel-level network nodes |
| GEOM | / | FreeBSD's disk I/O request-transformation framework, providing disk partitioning, encryption, mirroring, and more |
| UFS | Unix 文件系统 | Unix File System, FreeBSD's traditional file system |
| Port | / | A single piece of software source code in FreeBSD, containing the configuration files and scripts needed to build and install that software |
| Ports | / | FreeBSD's package-management system, the collection of all Ports used to build and install software from source |
| Ports Collection | / | The complete Ports system: category directories, build tools, and dependency management |
| pkg | / | FreeBSD's binary package manager, used to install, update, and manage precompiled packages; formerly called pkgng |
| PkgBase | / | FreeBSD's base-system package-management scheme, which uses the pkg package manager to update userland and the kernel; provided as a Technology Preview from FreeBSD 15.0 |
| freebsd-update | / | The FreeBSD base-system update tool, used to fetch security updates and upgrade the system version |
| Poudriere | / | A FreeBSD tool that tests Ports in a jail environment and builds FreeBSD package images |
| Secure Boot | 安全启动 | Secure Boot, a UEFI-firmware-based security mechanism that verifies the integrity of boot loaders and the operating-system kernel through digital signatures |
| Linuxism | / | The phenomenon of software depending excessively on Linux-specific features, making it hard to port to other UNIX-like systems |
| POLA | 最小惊讶原则 | Principle of Least Astonishment, a design principle stating that a design must match users' habits, expectations, and cognitive abilities |
| UNIX | / | Originally developed at AT&T Bell Laboratories; now a standard specification and a legal trademark |
| Single UNIX Specification | 单一 UNIX 规范 | SUS, the standard specification for the UNIX operating system |
| CDDL | 通用开发与发行许可 | Common Development and Distribution License, an open source license created by Sun Microsystems for OpenSolaris; adopted by projects such as ZFS, it allows commercial use and modification |
| TCP/IP | 传输控制协议/网际协议 | Transmission Control Protocol/Internet Protocol, the foundational protocol suite of the Internet |
| Checksum | 校验和 | Checksum, a fixed-length value computed from a data sequence by a specific algorithm, used to detect errors during transmission or storage |
| Hash Function | 哈希函数 | Hash Function, also called a digest function, maps data of arbitrary length to a fixed-length value; used for data-integrity checks and digital signatures |
| Kernel Panic | 内核错误 | Kernel Panic, the operating system's self-protection response to an unrecoverable fatal error in the kernel; the system halts and displays an error message |
| Distribution Set | 分发文件 | Distribution Set, the compressed bundles that make up FreeBSD installation media, grouped by function, such as base, kernel, src, and lib32 |
| Regulatory Domain | 无线管制域 | Regulatory Domain, the legal region that defines the frequencies and power parameters for wireless devices |
| UEFI | 统一可扩展固件接口 | Unified Extensible Firmware Interface, the modern firmware-interface standard for computers |
| BIOS | 基本输入输出系统 | Basic Input/Output System, the traditional firmware-interface standard for computers |
| GPT | 全局唯一标识分区表 | GUID Partition Table, a disk-partitioning standard |
| MBR | 主引导记录 | Master Boot Record, the traditional disk-partitioning standard |
| Boot Loader | 引导加载程序 | Boot loader, the program executed at computer startup that initializes hardware devices and loads the operating-system kernel into memory |
| Partition | 分区 | The act of dividing a physical disk into several logical storage areas |
| Swap | 交换 | Swap, the mechanism by which the operating system writes pages not currently used in memory to disk swap space to free physical memory |
| Mount | 挂载 | Mount, the act of associating a file system with a directory in the directory tree so that its contents become accessible |
| DHCP | 动态主机配置协议 | Dynamic Host Configuration Protocol, the protocol that automatically assigns network configuration such as IP addresses to hosts |
| SSH | 安全外壳协议 | Secure Shell, the protocol used for secure remote login |
| DNS | 域名系统 | Domain Name System, the distributed naming system that maps domain names to IP addresses |
| Virtualization | 虚拟化 | The technology of abstracting a computer's physical resources into logical resources so that multiple operating systems or applications run independently on the same physical hardware |
| Virtual Machine | 虚拟机 | A complete computer system emulated through virtualization technology |
| VirtIO | / | A virtualization I/O framework that provides standardized, high-performance I/O interfaces for virtual machines |
| Serial Console | 串口控制台 | Serial Console, an interface for system administration and debugging through a serial port |
| chroot | / | Change Root, the operation of changing the root directory of a process and its children to another location in the file system |
| TTY | / | Teletypewriter, originally a teletype terminal device, extended to text terminal devices |
| Virtual Console | 虚拟控制台 | Virtual Console, multiple independent logical terminals simulated on a physical terminal |
| Shell | / | The program that provides the user interface in an operating system, the interface through which users interact with the kernel and commands are interpreted and executed |
| Command Interpreter | 命令解释器 | Command Interpreter, the program that receives commands typed by the user and translates them into executable instructions for the operating system |
| Environment Variable | 环境变量 | Environment Variable, a named value pair that stores the system runtime environment and user configuration, readable and usable by processes |
| POSIX | / | Portable Operating System Interface, an operating-system standard developed by IEEE and The Open Group |
| Process | 进程 | Process, a single execution of a program on a computer; the basic unit of resource allocation and scheduling for an operating system |
| Daemon | 守护进程 | Daemon, a background system process not attached to any controlling terminal, usually listening for network requests or performing maintenance tasks |
| Signal | 信号 | Signal, a software-interrupt mechanism in an operating system used to notify a process that an event has occurred |
| File System | 文件系统 | File System, the software mechanism in an operating system that manages and stores file information |
| Symbolic Link | 符号链接 | Symbolic Link, a special file whose content is the pathname of another file or directory. Also called a soft link |
| Hard Link | 硬链接 | Hard Link, multiple directory entries in a file system that point to the same inode and share the same data blocks with the original file |
| Privilege Escalation | 权限提升 | Privilege Escalation, the act of obtaining higher privileges beyond the authorized scope |
| SUID | 设置用户 ID | Set User ID, a file-permission bit that makes a user temporarily gain the privileges of the file owner while executing the file |
| SGID | 设置组 ID | Set Group ID, a file-permission bit that makes a user temporarily gain the privileges of the file group while executing the file |
| Device File | 设备文件 | Device File, a special file in an operating system that represents a hardware or virtual device |
| procfs | / | Process File System, which presents kernel process information as a file system (not mounted by default in FreeBSD; mount_procfs(8) is required) |
| devfs | / | Device File System, the device file system that manages device nodes under /dev automatically |
| fdescfs | / | File Descriptor File System, a file-descriptor file system that provides file-system access to process file descriptors |
| Pseudo-Terminal | 伪终端 | Pseudo-Terminal, a terminal device simulated in software, used for remote login and terminal emulation in window systems |
| PAM | 可插拔认证模块 | Pluggable Authentication Modules, a flexible system-authentication framework originally developed by Sun Microsystems in 1995 |
| Kerberos | / | A network-authentication protocol that achieves secure authentication through a key distribution center (KDC) and ticket mechanism |
| NIS | 网络信息服务 | Network Information Service, a system developed by Sun Microsystems for centralized management of user and host information on a network, formerly called Yellow Pages (YP) |
| NTP | 网络时间协议 | Network Time Protocol, the protocol used to synchronize the clocks of nodes in a computer network |
| syslog | / | The system-log protocol and tools used to record system messages and events |
| OpenBSM | / | Open Basic Security Module, FreeBSD's security-audit system |
| Audit | 审计 | Audit, the process of recording, examining, and analyzing security-related events in a system |
| inetd | 互联网超级服务器 | Internet Super Server, the daemon that manages several network services in a unified way |
| IPFW | / | ipfirewall, FreeBSD's built-in firewall system, which uses first-match rules |
| IPF | / | IPFilter, a firewall software offered as an optional firewall component in FreeBSD |
| ALTQ | 交替队列 | Alternate Queuing, a traffic-shaping framework developed by Kenjiro Cho, first released in March 1997, later folded into the KAME project and integrated with the PF firewall; it provides queue management and traffic shaping |
| Binary Package | 二进制包 | Binary Package, precompiled software that can be installed directly without building from source |
| Mirror Site | 镜像站 | Mirror Site, a server that synchronizes copies official software repositories or distribution files to provide faster local downloads |
| Source Code | 源代码 | Source Code, the original text of a computer program written by programmers, which must be compiled or interpreted before it can run |
| Dependency | 依赖 | Dependency, a reference relationship between pieces of software; one piece of software needs another to run correctly |
| Boot Environment | 启动环境 | Boot Environment, a bootable file-system snapshot on ZFS that supports rolling back the system version |
| Dataset | 数据集 | Dataset, the management unit in ZFS, comparable to an independent partition in a traditional file system |
| Storage Pool | 存储池 | Storage Pool / zpool, the storage space in ZFS composed of one or more virtual devices |
| Snapshot | 快照 | Snapshot, a read-only copy of a file system or storage system at a specific point in time |
| Copy-on-Write | 写时复制 | Copy-on-Write (COW), an optimization strategy that copies data before modifying it, ensuring data consistency |
| etcupdate | / | A FreeBSD tool that merges configuration-file changes after a system upgrade |
| buildworld | / | One of the FreeBSD source-build processes: compiling the complete userland |
| buildkernel | / | One of the FreeBSD source-build processes: compiling the kernel |
| installworld | / | One of the FreeBSD source-build processes: installing the compiled userland |
| releng | / | Release Engineering, FreeBSD's release-engineering branch |
| Linux Compatibility Layer | Linux 兼容层 | A FreeBSD feature that runs Linux binaries on FreeBSD, providing application compatibility |
| Linuxulator | / | The Linux system-call translation layer in the FreeBSD kernel that implements Linux binary compatibility |
| RISC-V | / | An open instruction-set architecture based on the RISC principles, initiated by the University of California, Berkeley in 2010; FreeBSD supports hardware platforms on the RISC-V architecture |
| kqueue | / | FreeBSD's event-notification interface, providing more efficient and scalable event notification than select/poll |
| TrustedBSD | / | A FreeBSD security-extension project based on the POSIX.1e draft |
| W^X | 写或执行互斥 | Write XOR Execute, a security policy under which a memory page may not hold write and execute permissions at the same time |
| PIE | 位置无关可执行程序 | Position Independent Executable, a security-mitigation technique under which an executable can be loaded at any address |
| ASLR | 地址空间布局随机化 | Address Space Layout Randomization, a security-mitigation technique that increases the difficulty of attack by randomizing a process's memory layout |
| DAC | 自主访问控制 | Discretionary Access Control, the standard Unix security model in which the owner of a resource decides access rights |
| ACL | 访问控制列表 | Access Control List, an object-centered access-control mechanism that provides finer-grained control than traditional Unix permissions |
| CHERI | / | Capability Hardware Enhanced RISC Instructions, a CPU-architecture extension developed by the University of Cambridge and SRI International; like Capsicum it was led by Robert N.M. Watson, and CHERI was conceptually inspired by Capsicum, but the two are independent projects rather than derivatives |
| Container | 容器 | Container, a lightweight operating-system-level virtualization technology that isolates processes and controls resources through isolation mechanisms and resource limits |
| NAT | 网络地址转换 | Network Address Translation, the technique of translating addresses in IP packet headers from one address to another |
| Proxy Server | 代理服务器 | Proxy Server, a server that acts as an intermediary between clients and servers, forwarding requests and responses |
| Firewall | 防火墙 | Firewall, a system that enforces access-control policies between networks, protecting network security by allowing or denying packet transmission |
| ICMP | 互联网控制报文协议 | Internet Control Message Protocol, the protocol used to send control messages and error reports in IP networks |
| UDP | 用户数据报协议 | User Datagram Protocol, a connectionless transport-layer protocol |
| TCP | 传输控制协议 | Transmission Control Protocol, a connection-oriented, reliable transport-layer protocol |
| HTTP | 超文本传输协议 | HyperText Transfer Protocol, an application-layer protocol that is the foundation of World Wide Web data communication |
| HTTPS | 超文本传输安全协议 | HyperText Transfer Protocol Secure, a protocol based on HTTP that adds TLS encryption |
| Congestion Control | 拥塞控制 | Congestion Control, the mechanism that prevents network congestion by limiting the amount of data injected into the network |
| Wayland | / | A display-server protocol designed to replace X11 |
| Display Server | 显示服务器 | Display Server, the core service program in a graphical system that manages screen output and input devices |
| Display Manager | 显示管理器 | Display Manager, the program in a graphical system that provides the user login screen and manages session startup, such as GDM, SDDM, and LightDM |
| Compositor | 合成器 | Compositor, the component in a graphical system that combines the rendering results of multiple windows into the final screen image |
| X11 | X 窗口系统 | X Window System, a windowing system for graphical user interfaces |
| CDE | 通用桌面环境 | Common Desktop Environment, a classic UNIX desktop environment |
| Driver | 驱动程序 | Driver, the interface software between an operating system and hardware devices, translating operating-system requests into hardware-executable operations |
| Artificial Intelligence | 人工智能 | Artificial Intelligence, the discipline and technology field that studies how computers can simulate human intelligent behavior |
| OpenBSD | / | A security-focused BSD operating system founded by Theo de Raadt in 1995 as a fork of NetBSD |
| NetBSD | / | A portability-focused BSD operating system founded in 1993 |
| DragonFly BSD | / | A BSD operating system forked by Matthew Dillon from FreeBSD 4.8 in 2003 |
| LLVM | / | LLVM is not an abbreviation (it once stood for Low Level Virtual Machine and is no longer officially treated as one); it refers to a family of modular, reusable compiler and toolchain projects (see LLVM Project. LLVM FAQ[EB/OL]. [2026-04-16]. <https://llvm.org/>. That page is the LLVM official overview page) |
| Compiler | 编译程序 | Compiler, also called a compiler, a program that translates source code in a high-level programming language into machine code or intermediate code |
| Interpreter | 解释程序 | Interpreter, also called an interpreter, a program that reads and executes source code in a high-level programming language line by line |
| Clang | / | The C/C++ front end and tool infrastructure of the LLVM project |
| NFS | 网络文件系统 | Network File System, a distributed file-system protocol |
| SMB | 服务器消息块 | Server Message Block, a protocol used for file sharing |
| Cross-compilation | 交叉编译 | Cross-compilation, the compilation process that produces code executable on another platform from within one platform |
| Device Tree | 设备树 | Device Tree, a data structure that describes hardware-device information, used for hardware discovery in embedded systems |
| Single-Board Computer | 单板计算机 | Single-Board Computer, a complete computer integrated onto a single circuit board |
| Firmware | 固件 | Firmware, software embedded in a hardware device that controls its basic operation |
| Runlevel | 运行级别 | Runlevel, a level that defines the system operating state in SysVinit systems |
| URL Rewriting | 伪静态 | URL Rewriting, the technique that maps dynamic URLs to static URLs through server-side rules |
| Reverse Proxy | 反向代理 | Reverse Proxy, a proxy server that receives client requests, forwards them to backend servers, and returns the responses to clients |
| Time Series Database | 时序数据库 | Time Series Database, a database specialized in storing and querying time-series data |
| ORDBMS | 对象关系型数据库管理系统 | Object-Relational Database Management System, a relational database that supports features such as objects, classes, and inheritance |
| NoSQL | / | Not Only SQL, database management systems that do not strictly follow the relational model |
| Document-oriented Database | 文档型数据库 | Document-oriented Database, a database that stores and retrieves data in document units |
| SCRAM-SHA-256 | / | Salted Challenge Response Authentication Mechanism, an authentication mechanism based on SHA-256 |
| ACID | / | Atomicity, Consistency, Isolation, Durability, the four basic properties of database transactions |
| SSL/TLS | 安全套接层/传输层安全 | Secure Sockets Layer / Transport Layer Security, the protocols that provide secure communication and data integrity over a network |
| FastCGI | / | Fast Common Gateway Interface, an improved CGI protocol that handles requests through persistent processes to improve performance |
| JIT Compiler | 即时编译程序 | Just-In-Time Compiler, a compiler that compiles bytecode into machine code at program runtime |
| Java Servlet | / | A server-side component on the Java platform that handles HTTP requests |
| SPICE | / | Simple Protocol for Independent Computing Environments, a remote-display protocol |
| VNC | 虚拟网络计算 | Virtual Network Computing, a remote-desktop protocol |
| RDP | 远程桌面协议 | Remote Desktop Protocol, a remote-desktop protocol developed by Microsoft |
| FUSE | 用户空间文件系统 | Filesystem in Userspace, a framework that lets unprivileged users create file systems in user space |
| autofs | / | Automatic File System, a framework for automatically mounting file systems |
| fsck | / | File System Consistency Check, a file-system consistency check and repair tool |
| GELI | / | FreeBSD's disk-encryption framework |
| sysctl | / | System Control, the interface for reading and setting FreeBSD kernel runtime parameters |
| securelevel | / | Security Level, FreeBSD's kernel security-level mechanism; the higher the level, the stricter the restrictions |
| rctl | / | Resource Control, FreeBSD's resource-control tool |
| mac_bsdextended | / | FreeBSD's Mandatory Access Control (MAC) policy module, which provides firewall-like access control for the file system |
| devd | / | Device Daemon, FreeBSD's device-state daemon, which responds to hardware events |
| powerd | / | Power Daemon, FreeBSD's power-management daemon |
| cron | / | The Unix timed-task daemon, which runs tasks automatically at scheduled times |
| DMA | / | ① Direct Memory Access, direct memory access, a technique that lets devices read and write system memory directly; ② DragonFly Mail Agent, folded into the FreeBSD base system in 2014 and the default local mail transfer agent from 14.0 (replacing Sendmail); Sendmail was the default MTA in FreeBSD 13 and earlier |
| mtree | / | FreeBSD's directory-tree specification and verification tool |
| authpf | / | Authenticating Gateway User Shell, the authentication gateway shell for the PF firewall |
| Unbound | / | A validating recursive DNS server |
| Kyua | / | The automated test framework used by the FreeBSD base system to run regression tests; originally developed for NetBSD and later adopted into the FreeBSD base system |
| RAM Disk | 内存盘 | RAM Disk, a technique that simulates a disk device in memory, where data is stored in memory and lost on power off; FreeBSD provides RAM disks through mdconfig and the md(4) driver. mfsBSD is a minimal FreeBSD distribution that runs from a RAM disk |
| GRUB | / | Grand Unified Bootloader, a general-purpose multi-system boot loader |
| init | / | The initialization process with PID 1 in Unix systems, responsible for initialization work after the system starts |
| Debugger | 调试器 | Debugger, a tool used to detect and locate program errors |
| Version Control | 版本控制 | Version Control, the systems and methods used to manage the change history of files or code |
| Patch | 补丁 | Patch, corrective code provided for problems or defects found in software |
| Network Protocol | 网络协议 | Network Protocol, a set of rules, standards, or agreements established for data exchange in a computer network |
| Port | / | Port, a logical identifier used to distinguish different applications or services in network communication, ranging from 0 to 65535 |
| Socket | 套接字 | Socket, an endpoint of network communication, composed of an IP address and a port number; the interface between applications and the network |
| Pipe | 管道 | Pipe, an inter-process communication mechanism that connects one process's output directly to another process's input |
| Interrupt | 中断 | Interrupt, the process by which the CPU responds to an event in the system, suspending the current program to execute the interrupt handler |
| Thread | 线程 | Thread, an execution unit within a process that shares the process's resources while having an independent flow of execution |
| Virtual Memory | 虚拟存储器 | Virtual Memory, also called virtual memory, a memory-management technology that combines physical memory with disk space to give processes a contiguous address space |
| Cache | 高速缓存 | Cache, a fast memory located between the CPU and main memory, used to reduce memory-access latency |
| Solid State Drive | 固态硬盘 | Solid State Drive, a storage device that uses flash-memory chips and has no moving mechanical parts |
| Graphics Processing Unit | 图形处理器 | Graphics Processing Unit, a processor specialized in graphics rendering and parallel computing |
| Router | 路由器 | Router, a device that forwards packets between networks, choosing the best transmission path according to the routing table |
| Virtual Private Network | 虚拟专用网络 | Virtual Private Network, a technique that establishes an encrypted channel over a public network for secure remote network access |
| Bandwidth | 带宽 | Bandwidth, the maximum amount of data a communication channel can transmit per unit of time |
| Throughput | 吞吐量 | Throughput, the amount of data a system actually processes or transmits per unit of time |
| Digital Signature | 数字签名 | Digital Signature, a signature produced by encrypting a message digest with a private key, used to verify message integrity and the sender's identity |
| Digital Certificate | 数字证书 | Digital Certificate, an electronic document issued by a certificate authority that binds a public key to an entity |
| Symmetric Encryption | 对称加密 | Symmetric Encryption, an encryption method in which the same key is used for encryption and decryption |
| Asymmetric Encryption | 非对称加密 | Asymmetric Encryption, an encryption method that uses a public/private key pair for encryption and decryption |
