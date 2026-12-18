# 1.1 What Is UNIX?

FreeBSD derives from BSD, the version of UNIX® developed at the University of California, Berkeley.

## What Is UNIX?

The meaning of UNIX has evolved from a concrete technical implementation into a cultural symbol. The UNIX system originated at Bell Laboratories of the American Telephone & Telegraph Company (AT&T).

From the late 1960s to the early 1970s, UNIX was first written in assembly language and later largely rewritten in C.

After the 1980s, UNIX gradually became a **[standard specification](https://www.opengroup.org/openbrand/register/xym0.htm)**.

In the contemporary context, UNIX means not only a legal **[trademark](https://www.opengroup.org/openbrand/register/index2.html)** but also a **philosophy** and a set of **software-engineering principles**.

![The UNIX trinity](../.gitbook/assets/unix-mermaid.png)

According to the current UNIX trademark holder, The Open Group, on its [UNIX® Certification](https://www.opengroup.org/openbrand/register/) page: “Only systems that are fully compliant and certified according to the Single UNIX Specification are qualified to use the UNIX® trademark.”

---

The UNIX trademark registration information from the United States Patent and Trademark Office is as follows:

![The legal trademark](../.gitbook/assets/unix-trademark-uspto.png)

---

The UNIX operating-system certification lookup page is [The Open Group official register of UNIX Certified Products](https://www.opengroup.org/openbrand/register).

![UNIX certification lookup](../.gitbook/assets/unix-certification-query.png)

According to The Open Group's requirements, certifying a UNIX system requires meeting the following two core conditions:

1. Technical-standard requirements: conformance to the [Single UNIX Specification](https://www.opengroup.org/openbrand/register/xym0.htm) (SUS), which defines the interfaces, commands, utilities, and library functions that a UNIX system must implement, ensuring interoperability among different UNIX operating systems.
2. Legal and fee requirements: payment of the applicable [certification fees](https://www.opengroup.org/openbrand/Brandfees.htm).

Currently certified UNIX operating systems include Apple's macOS. From a trademark perspective, macOS is a standards-compliant UNIX operating system. ~~Therefore, those who wish to install UNIX may consider macOS.~~

On the surface, this is a contest between the mobile platforms Android and iOS; in substance, it is a contest between Linux and BSD. ~~It may also be a contest between the cathedral and the bazaar.~~

## The Traditional UNIX Philosophy (Centered on *The Art of UNIX Programming*)

The UNIX philosophy is a set of design principles that gradually took shape through the long-term development practice of the UNIX operating system, shaped jointly by early core developers such as Ken Thompson and Dennis Ritchie. Its core tenets can be summarized as the following principles:

| Principle | Description |
| --------- | ----------- |
| **Small is beautiful** | Programs should be designed to be concise and compact, with a single, clearly defined function, so that they are easy to understand and maintain. |
| **One program does one thing** | Each tool focuses on a single function; complex tasks are accomplished by combining several tools. |
| **Prototype first** | Build a working prototype quickly, then refine it incrementally, avoiding over-engineering. |
| **Portability over efficiency** | Prioritize ensuring that code runs on different platforms; performance optimization comes second. |
| **Avoid unnecessary binary formats or complex representations** | Use simple text formats that are easy for humans to read and process. |
| **Silence is golden** | Programs should not produce redundant output during normal execution; only provide prompts on errors. A successful operation produces no output, nor does it display progress. |
| **Avoid exclusive user interfaces** | Provide a command-line interface to ensure that automation can be achieved through scripting. |

These principles complemented one another in the software design of that era, helping developers build simple, efficient, and maintainable systems. FreeBSD's development practice is deeply influenced by the UNIX philosophy. Its goals of advanced networking, performance, security, and compatibility are consistent with the UNIX-philosophy principles of “portability over efficiency” and “small is beautiful.”

FreeBSD's manual-page system is a typical embodiment of the UNIX philosophy: every command, system call, and configuration file has its own manual page, concise and to the point, so that users can consult it at any time with the man command.

> **Discussion Questions**
>
>> 1. The UNIX philosophy in a nutshell: the great Way is simple. “Keep it simple, stupid.”
>
>> 2. Brooks F P Jr. The Mythical Man-Month[M]. UMLChina, trans. Commemorative edition. Beijing: Tsinghua University Press, 2023. ISBN: 978-7-302-63538-3
>
> After reading the above text and reference, how should one understand the limitations of the UNIX philosophy and the historical context behind it?

> **Discussion Questions**
>
>> Those who do not understand UNIX are condemned to reinvent it, poorly.
>>
>
> Henry Spencer was not explicitly criticizing any particular operating system. Which mainstream operating system does this judgment apply to best today, and why?

## A History of UNIX

The birth of UNIX had a specific historical background, which must be traced back to its predecessor, Multics.

### The Multics Project

Multics was an important project that profoundly influenced UNIX. In 1961, the Massachusetts Institute of Technology (MIT) demonstrated the **Compatible Time-Sharing System** (CTSS), one of the most innovative operating systems of its time. On that basis, researchers decided in 1964 to design a more advanced version: the **Multiplexed** Information and Computing Service (Multics) system.

Multics aimed to create powerful new software and new hardware comparable to the IBM 7094 but richer in function. In August 1964, General Electric (GE) was selected as the hardware supplier and signed the contract; in November of the same year, Bell Laboratories joined the project, forming a three-party collaboration. General Electric was responsible for designing and producing a computer with new hardware features to better support time-sharing and multi-user operation; Bell Laboratories had developed its own operating system early in the history of computing and brought relevant experience.

Multics development eventually ran into difficulty. The system was designed with a large number of programs and features and frequently introduced mutually contradictory components, making it overly complex. In 1969, Bell Laboratories concluded that Multics, as an information-processing tool, could no longer provide computing services to the laboratory and that its design cost was too high. In April of that year, Bell Laboratories withdrew from the Multics project, leaving only MIT and General Electric to continue development.

### The Birth of UNICS

The UNIX system was originally named UNICS, and its birth grew out of a game project. After Bell Laboratories withdrew from Multics development, a project member, Kenneth Lane Thompson, found an idle Digital Equipment Corporation (DEC) PDP-7 computer in the laboratory. The machine had limited performance—only 8K words (about 18 KB) of memory—but relatively capable graphics display. Thompson had previously written the game Space Travel on Multics and then rewrote it in Fortran to run on the GECOS operating system of a GE 635 computer. Because running costs were high and the display was poor, Thompson and Ritchie ported the game to the PDP-7. The PDP-7 had a large single-platter disk drive, and Thompson wrote a disk-scheduling algorithm to maximize disk throughput.

> **Tip**
>
> Space Travel has been ported and can now be played in a web browser ([Space Travel](https://akr.am/st/)); the source code of the port is at [C port of Ken Thompson's Space Travel](https://github.com/mohd-akram/st).
>
> ~~Although the controls are simple, I still could not work out how to play it.~~

To verify the algorithm, data had to be written to the disk, so Thompson wrote a program that wrote data in batches.

At a pace of one program per week, he completed three pieces of work in succession: an editor for writing code, an assembler that converted code into PDP-7 executable machine language, and “the outer layer of the kernel, that is, the operating system.” In this way an operating system was initially constructed.

After Thompson completed the initial development of the new operating system on the PDP-7, he discussed it with several colleagues; the system still had no formal name. It was not until 1970 that Brian Kernighan suggested calling it **UNICS** (**Uniplexed** Information and Computing Service), a play on **Multics** (**Multiplexed** Information and Computing Service). The name later evolved into **UNIX**.

The key milestones in this evolution from Multics to UNIX can be summarized as follows:

```text
1961 │  MIT demonstrates CTSS (Compatible Time-Sharing System)
     │
1964 │  August    General Electric signs the contract to supply hardware
     │  November  Bell Laboratories joins, forming a three-party collaboration
     │
1969 │  April     Bell Laboratories withdraws from the Multics project
     │
1970 │  Kernighan suggests the name UNICS (later UNIX)
```

## References

- Raymond E S. The Art of UNIX Programming[M]. Jiang Hong, He Yuan, Cai Xiaojun, trans. Beijing: Publishing House of Electronics Industry, 2012. ISBN: 978-7-121-17665-4. Explains the UNIX philosophy and the principles of software-engineering practice.
- Gancarz M. Linux and the Unix Philosophy[M]. Qi Ben, trans. Beijing: Posts & Telecom Press, 2012. ISBN: 978-7-115-26692-7. (Out of print.) Distills the core ideas and practices of UNIX system design.
- The Open Group. The Open Group Standards Process[EB/OL]. [2026-03-25]. <https://www.opengroup.org/standardsprocess/certification.html>. Defines the UNIX certification process and the technical-standards framework.
- National Academy of Engineering. Dr. Fernando J. Corbato[EB/OL]. [2026-04-16]. <https://www.nae.edu/29551/Dr-Fernando-J-Corbato>. Corbato led the development of CTSS; according to this article, CTSS was first demonstrated on an IBM 709 in November 1961.
- Ritchie D M. The Development of the C Language[EB/OL]. [2026-04-16]. <https://www.bell-labs.com/usr/dmr/www/chist.html>. Ritchie recalls the development of the C language and early UNIX, mentioning that the PDP-7 had 8K 18-bit words of memory.
- Tom Van Vleck. The Multicians web site[EB/OL]. (2026-04-08)[2026-04-17]. <https://multicians.org/chrono.html>. A chronology of Multics; records that GE signed the contract in August 1964 and that Bell Laboratories joined in November 1964.
- Computer History Museum. Atlas computer[EB/OL]. [2026-04-17]. <https://www.computerhistory.org/timeline/1962/>. Records that the Atlas computer first went into operation in 1962 and introduced the concept of virtual memory.
- Ritchie D M. The Evolution of the Unix Time-sharing System[EB/OL]. (1984)[2026-04-18]. <https://www.read.seas.harvard.edu/~kohler/class/aosref/ritchie84evolution.pdf>. Ritchie describes in detail the evolution of Unix from the PDP-7 to the PDP-11, recording that Space Travel was first written on Multics, then rewritten in Fortran to run on GECOS/GE 635, and finally ported to the PDP-7.
- Van Vleck T. Multics: Bell Labs withdrawal[EB/OL]. [2026-04-18]. <https://www.multicians.org/general.html>. Records that Bell Laboratories withdrew from the Multics project in April 1969.
- Kernighan B W. UNIX: A History and a Memoir[M]. Han Lei, trans. Beijing: Posts & Telecom Press, 2021: 31-42. ISBN: 978-7-115-55717-9. Section 2.3 records that Thompson wrote a disk-scheduling algorithm to maximize PDP-7 disk throughput and, at a pace of one program per week, wrote the editor, the assembler, and the kernel.
- SPENCER H. space news from Sept 28 AW&ST[EB/OL]. sci.space.shuttle, Google Groups, (1987-11-15)[2026-04-17]. <https://groups.google.com/g/sci.space.shuttle/c/L8-Upf8gZoY/m/NN6ngTI0K0QJ>. Source of Henry Spencer's remark.

## Exercises

1. Install QEMU on FreeBSD and run FreeBSD 1.0; record the notable differences from contemporary FreeBSD during boot.
2. Play Thompson's original Space Travel in a web browser and summarize how to play it.
3. List the differences between the SUS specification and the Windows operating system in design philosophy and implementation.
