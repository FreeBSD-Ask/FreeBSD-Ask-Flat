# 3.4 An Overview of OpenBSD

OpenBSD is an important member of the BSD family. Since its birth in 1995, it has always taken “security first” as its design philosophy, and its development is closely tied to the free-software movement, network security, and software-engineering methodology.

## Quotations

### Theo de Raadt (founder of OpenBSD)

> The Linux crowd did what they did because they hate Microsoft. We do what we do because we love Unix.

> This stuff is garbage (referring to Linux). Everyone keeps using it without realizing how big a problem it really is. Those who work on Linux don't bother to stop and fix it properly; they just keep using it and piling more features on top of it. No one is willing to say, “This thing is really garbage; we have to start over and reinvent the wheel.”

> I occasionally browse the DragonFly BSD code to see if there is anything OpenBSD can use, but so far I have not found anything.

> Our biggest problem is that people slap the GPL on our code and exclude us the same way (here, redistributing BSD code under the GPL, after which that code can no longer be merged back into the original BSD project). … We have many companies that do contribute code. But once code is GPL-ified, we can no longer get it back.

### Linus Torvalds (founder of Linux)

> I think the OpenBSD crowd is like a group of masturbating monkeys, going on about how much they “focus on security” and hyping it up constantly.

## An Official Introduction to OpenBSD

OpenBSD is a fully featured, multi-platform, UNIX-like operating system based on Networking Release 2 (Net/2) and 4.4BSD-Lite from Berkeley. Although the BSD family includes several operating systems, OpenBSD stands out by prioritizing “security” and “correctness.” The OpenBSD team works to achieve a “secure by default” state, which means OpenBSD users can be confident that a newly installed system will not easily be compromised. Through an aggressive security strategy, OpenBSD achieves this.

Security vulnerabilities are essentially errors in design or implementation. The OpenBSD team focuses on writing new code correctly and on finding and fixing existing design flaws and implementation bugs, so the OpenBSD system is not only more secure but also more stable. The source code of all key system components has been checked to prevent problems such as remote access, local access, denial of service, data destruction, and information gathering.

In addition to fixing bugs, OpenBSD integrates strong cryptography into the base system. The OpenBSD system provides a full-featured IPsec implementation and supports common protocols such as SSL and SSH. It also builds in network filtering and monitoring tools, such as packet filtering, NAT, and bridging, as well as several routing services, such as BGP and OSPF. To meet high-performance needs, the system even includes support for hardware cryptography. Although security is usually thought to be in tension with usability, OpenBSD offers as many security options as possible so that users can enjoy secure computing without feeling a burden.

Because OpenBSD originates in Canada, its cryptographic components (such as OpenSSH and IPsec) can be exported to the rest of the world without restriction.

> **Note**
>
> (If OpenBSD were to enter the United States, it could not be re-exported from the United States. Therefore, if you are located outside Canada and the United States, do not obtain the release from a mirror server located in the United States.)

## An Introduction to OpenBSD

OpenBSD is also a UNIX-like computer operating system born in 1995. It was forked from NetBSD by Theo de Raadt, a Canadian programmer born in South Africa (who was also one of NetBSD's founders). According to the surviving [NetBSD mailing list](https://mail-index.netbsd.org/netbsd-users/1994/12/23/0000.html), he was removed from the core team for improper speech and attacking others.

> On December 20 (referring to 1994), the only remaining core members of the NetBSD project asked Theo de Raadt to step down. This was an extremely difficult decision, the reason being Theo's long-standing discourteous and abusive behavior toward NetBSD users and developers. We believe that a representative of the NetBSD project should not behave this way, and that such behavior has, on the whole, harmed NetBSD.
>
> This decision was also difficult because Theo had long contributed positively to NetBSD. He was the main maintainer of NetBSD SPARC support and wrote a great deal of code, an uncountable amount. We are of course willing to accept, and indeed hope to see, Theo continue to contribute to NetBSD in the future, but we believe he is no longer fit to serve as NetBSD's “official” representative.

OpenBSD publishes a new version every six months.

OpenBSD is widely regarded as the most secure operating system in the world. OpenBSD's slogan is “Only two remote holes in the default install, in a heck of a long time!”

OpenBSD uses the LLVM/Clang project's build system, and its default shell is ksh (based on pdksh, not David Korn's original ksh88/ksh93). OpenBSD's mascot is a pufferfish: Puffy.

Compared with other BSD systems, OpenBSD's design leans more toward security (for example, it removed the Linux compatibility layer, replaced sudo with doas, and [restricts hyperthreading](https://marc.info/?l=openbsd-tech&m=153504937925732&w=2) by default). Its user experience is a matter of opinion; overall, performance is relatively conservative (for example, the package manager runs slowly), and as one consequence of this, there is somewhat less software, far behind FreeBSD and even a little behind NetBSD. However, OpenBSD maintains amd64/i386, arm64/armv7, and riscv64 architectures and many others with very few people and resources, so it is a genuinely general-purpose operating system. To broaden its desktop user base, it also packages desktop environments such as GNOME, MATE, and Xfce, as well as a large amount of software such as Blender, Firefox, Krita, and LibreOffice. In the future, OpenBSD is expected to optimize performance and expand its use cases while preserving its security features.

In the Chinese-speaking internet, OpenBSD is known to many people, largely because of a news story that provokes endless reflection: in 2014, [the OpenBSD project faced the risk of being shut down for failing to pay its electricity bill](https://marc.info/?l=openbsd-misc&m=138972987203440&w=2), yet the software developed by OpenBSD is used by nearly everyone on the internet at every moment—OpenSSH is a subproject of OpenBSD, which is also very common; the whole open-source ecosystem rests on a small number of projects, possibly maintained by fewer than ten people, who often do not receive the recognition they deserve yet carry out their open-source mission. The crisis was ultimately resolved by a 20,000-dollar donation from the Romanian Bitcoin entrepreneur Mircea Popescu. After that, several companies and individuals, including China's [Smartisan](https://undeadly.org/cgi?action=article&sid=20161123193708), also donated to the OpenBSD Foundation.

Many people have a deep misunderstanding of OpenBSD, thinking that a lack of funds or manpower has slowed its development, or that it only cares about security and neglects other aspects. But that is not the case. OpenBSD modernized its drivers (its DRM is synced to Linux 6.12.50, and it supports Wi-Fi 6/6E adapters such as the Intel AX200/AX210 with the [iwx driver](https://man.openbsd.org/iwx.4)—but note that this driver currently runs only in 802.11ac mode and has not implemented the 802.11ax protocol features), and it also supports [UFS](https://man.openbsd.org/ufshci.4) (Universal Flash Storage). This shows that funds and manpower matter, but they are not the decisive factor. The world is made up either of a vast amateur troupe or of academic elites, which is always a question worth pondering.

OpenBSD's package-management policy is rather strict, and outdated packages are removed. For example, users can barely find a usable display manager (GDM aside).

OpenBSD's support for NVIDIA graphics is limited to the `nv` driver in Xorg, whose 2D acceleration is roughly at the level of the GT200 series around 2009. The Xorg driver set shipped by OpenBSD (Xenocara) does not include `nouveau`, so newer NVIDIA graphics cards can only run in VESA framebuffer mode, without hardware acceleration.

### File Systems

**FFS (the Berkeley Fast File System)** is a high-performance UNIX file system, first introduced in 4.2BSD in 1983, which improves file I/O performance by optimizing the data-block layout and the inode design.

OpenBSD's default file system, FFS, is in the same lineage as FreeBSD's UFS in implementation. They keep mount options consistent.

### References

- nv - NVIDIA video driver[EB/OL]. [2026-03-26]. <https://man.openbsd.org/nv.4>. The specific hardware-support list for the `nv` driver.
- OpenBSD. Xenocara: X.Org drivers[EB/OL]. [2026-11-28]. <https://cvsweb.openbsd.org/xenocara/driver/>. The official Xorg driver set, in which the only NVIDIA driver is `xf86-video-nv`, with no `nouveau`.
- FreeBSD Project. ffs -- Berkeley fast file system[EB/OL]. [2026-04-02]. <https://man.freebsd.org/cgi/man.cgi?query=ffs&sektion=7>. A detailed introduction to the technical specifications and implementation principles of the FFS file system, providing a reference for file-system design.
- Leffler S J. Changes to the Kernel in 4.2BSD[R]. University of California, Berkeley, 1983-07-25. Records the kernel changes in 4.2BSD, in which FFS was first introduced. The formal release of 4.2BSD was in August 1983; see MCKUSICK M K. Twenty Years of Berkeley Unix[M]//SALUS P H, ed. Open Sources: Voices from the Open Source Revolution. Sebastopol: O'Reilly, 1999.
- The Register. Romanian Bitcoin baron stumps up $20k to keep OpenBSD's lights on[EB/OL]. (2014-01-20)[2026-04-17]. <https://www.theregister.com/2014/01/20/openbsd_bailed_out/>. Records that the 2014 electricity-bill crisis was resolved by a 20,000-dollar donation from Mircea Popescu.
- OpenBSD Project. iwx(4) Device Drivers Manual[EB/OL]. [2026-04-16]. <https://man.openbsd.org/iwx>. The OpenBSD iwx driver manual page, which notes that the driver does not support 802.11ax features.
- OpenBSD Project. OpenBSD 7.8 Release[EB/OL]. (2025-10-22)[2026-04-16]. <https://www.openbsd.org/78.html>. The OpenBSD 7.8 release notes, in which the DRM is synced to Linux 6.12.50.
- OpenBSD Project. OpenBSD FAQ - Introduction to OpenBSD[EB/OL]. [2026-04-17]. <https://www.openbsd.org/faq/faq1.html>. The official OpenBSD FAQ, which records that the default shell is ksh (based on pdksh).

## Opportunities and Challenges

### Community and Collaboration

After talking with several OpenBSD maintainers and community members, I found that some maintainers are rather stubborn in technical discussions. For example, a user reported that KDE 5 failed to start and produced a black screen; after months of troubleshooting, the problem turned out to actually lie in the virtual-machine environment, and it was triggered only when UEFI was enabled.

Another problem concerns the handling of EFI partitions. The partition layout that the OpenBSD installer creates by default may not be reasonable in some scenarios, especially when there is only 100 GB of disk space and careful planning is needed. The default partition layout divides space rather finely, so in practice, for example, running `pkg_add gnome` requires reserving enough space. In earlier versions, the system did not allow users to customize the EFI partition during installation: even if a user created an EFI partition themselves, the system could not recognize it. Users first had to let the installer create the default EFI partition, then manually delete the other partitions, leaving only the EFI, before they could continue with the custom partition setup. Only in version 7.6 was this aspect improved.

The OpenBSD installer also has some room for improvement in network handling and error recovery. For example, drivers must be downloaded online during installation, but the error-handling mechanism when a download fails could be more complete; if a user tries to interrupt with Ctrl+C, the system may simply crash, forcing the user to start the installation over; in a networkless state, the installer may also stall at some step and be unable to continue.

The above problems have been reported to the relevant developers. In the discussion related to the KDE 5 porting, technical exploration also took place.

### Development Style and Collaboration Process

OpenBSD still uses a traditional development style to this day, collaborating mainly through mailing lists. The project does not accept Pull Requests (PRs) on GitHub. The whole project still uses CVS (Concurrent Versions System) for version control, and CVS's support for HTTP proxies is limited. For many modern developers, SVN (Subversion) may already be unfamiliar, let alone the older CVS workflow. This development style poses a certain difficulty for new developers.

OpenBSD's source code largely lacks detailed comments and explanatory documents, making it hard for beginners to understand and learn directly.

OpenBSD's bug reports lack a unified tracking and reporting platform; feedback is mainly submitted through mailing lists, so information is easily lost.

OpenBSD's release announcements have room for improvement in structure and readability; the content is presented rather tersely and is hard to read directly. There is a lack of a wiki or similar platform to track the development progress of specific subprojects.

### Unstable ABI

**ABI (Application Binary Interface)** defines the interaction conventions between compiled binary code and the operating-system kernel, including system-call conventions, data-structure layouts, and function-call mechanisms. ABI stability is a key factor in ensuring binary compatibility across versions.

According to feedback from the Rust maintainers ([OpenBSD support](https://github.com/rust-lang/rustup/issues/2168)), OpenBSD's ABI is very unstable, which is completely different from the practice of the Linux kernel keeping user-space ABI backward compatible. Therefore, the Rust team cannot provide OpenBSD users with a precompiled Rust toolchain through `rustup`.

Currently, OpenBSD users can only obtain the Rust toolchain through Ports, or pull the source code and compile it themselves.

> OpenBSD does not try to maintain backward compatibility. At any given time, OpenBSD supports only two stable versions, while providing a frequently updated development version called `-current`. Normally, binaries built for an older stable version cannot run on a newer stable version. There is also no guarantee that a binary built on `-current` last week will run correctly on this week's `-current`.

One might think that incompatibility between different versions is normal, but note OpenBSD's frequent release cycle.

### Security Considerations

In OpenBSD, some security models or security frameworks common in modern operating systems are not yet supported:

* No support for Secure Boot and TPM
* The build process for system and package software is not yet clear or transparent enough, and the technology stack is relatively backward (for example, CVS maintenance is clearly inadequate)
* Almost no compliance certification has been carried out, not even the CIS benchmarks
* No support for access control lists (ACL), and no support for a mandatory access control (MAC, Mandatory Access Control) framework
* No runtime integrity protection provided
* No support for multi-level security (MLS, Multi-Level Security) and the Biba integrity model
* No role-based access control (RBAC, Role-Based Access Control) mechanism
* No cutting-edge or authoritative academic paper verifying its security
* No independent external security audit
* No security certification of any kind

A years-long study found that the number of code vulnerabilities in OpenBSD decreases year by year, and the vulnerabilities that have been found are usually difficult to exploit in an attack. (J. Shi, Zou D, Xu S, Deng X, Jin H. Does OpenBSD and Firefox's Security Improve With Time?[J]. IEEE Transactions on Dependable and Secure Computing, 2023, 20(4): 2781-2793. doi: 10.1109/TDSC.2022.3153325. The study validated the continuous improvement of security protection in open-source operating systems through time-series analysis.)

OpenBSD's security policy is based on the judgment that the hyperthreading mechanism may pose a potential security risk. Therefore, its approach is not to patch the microcode but to disable hyperthreading entirely. Whether its insights into the security model and security philosophy are deep enough need further research to verify.

> **Thinking Question**
>
> > Some people argue: “If any operating system adopted a security policy as radical and strict as OpenBSD's, its security would surpass OpenBSD's. But is that really the case? Android's security policy is considered the most comprehensive of all operating systems, combining hardware and software. But how do things actually stand?”
>
> What do you think?

### Donating to OpenBSD

[Donating to the Foundation](https://www.openbsdfoundation.org/donations.html) For users in mainland China, because this foundation accepts only international PayPal, the message reads “donations to this recipient are not supported in this country or region,” making donations somewhat difficult. This problem has been reported by email, and a registered letter was once sent to the OpenBSD Foundation in Canada, but no response was received. Even using GitHub Sponsors would work, but repeated communication still did not gain support. This is quite inconvenient.

Currently, users in mainland China can, through a domestic-version PayPal or an ordinary UnionPay debit card, make transfers to the PayPal account `obsd-paypal@openbsdfoundation.org` (this account is the recipient account, not an email address) to donate to the OpenBSD Foundation. Please search for “PayPal personal transfer” yourself for the specific operation method.

## Appendix: The OpenBSD IPsec Protocol Stack FBI Backdoor Affair

In 2010, Theo de Raadt received and made public to the community [an email](https://marc.info/?l=openbsd-tech&m=129236621626462&w=2):

> I received an email about OpenBSD's initial development of the IPSEC protocol stack. Someone alleged that certain former developers (and the companies they once worked for) took funding from the U.S. government to implant a backdoor in our network protocol stack, particularly the IPSEC protocol stack, around 2000 to 2001.
>
> Since this was the first freely usable IPSEC protocol stack we had, the code in this part now appears in many other projects or products. Over the past decade and more, the IPSEC code has undergone many changes and fixes, so it is not yet clear how much actual impact the allegations have caused.
>
> This email was sent privately by someone I had not been in contact with for over ten years. I refuse to participate in such a conspiracy, and I will not discuss this matter with Gregory Perry. Therefore, I decided to make this letter public so that:
>
> (a) users of this code can audit whether such problems exist;
>
> (b) those who are angry about this claim can take other action;
>
> (c) if the claim is untrue, the accused can defend themselves.
>
> I also dislike my private email being forwarded. But compared with the small fault of leaking a private email, the far worse offense is the government paying companies to buy open-source developers (members of our community) to implant backdoors that violate privacy in software.
>
> > Sender: Gregory Perry <Gregory.Perry@GoVirtual.tv>
> >
> > Recipient: "<deraadt@openbsd.org>" <deraadt@openbsd.org>
> >
> > Subject: OpenBSD Cryptographic Framework
> >
> > Date: Saturday, December 11, 2010 23:55:25 +0000
> >
> > Hello Theo,
> >
> > Long time no see. You may remember that earlier I was the chief technology officer of NETSEC and secured some funding and donations for the OpenBSD cryptographic framework. Meanwhile, I also served as a consultant to the FBI, taking part in their GSA Technical Support Center in a cryptography reverse-engineering project, which aimed to implant backdoors and key-escrow mechanisms in smart cards and other hardware-based computing technologies.
> >
> > My non-disclosure agreement (NDA) with the FBI has recently expired, and I wanted you to know that the FBI had implanted a series of backdoors and side-channel key-exfiltration mechanisms in the OpenBSD cryptographic framework, with the explicit purpose of monitoring site-to-site VPN encryption systems deployed by the Executive Office for United States Attorneys (which belongs to the U.S. Department of Justice, the FBI's parent agency). Jason Wright and several other developers were responsible for implementing these backdoors, so you should carefully review all the code committed by Wright, as well as the code commits by developers from the NETSEC background who worked with him.
> >
> > This was also very likely the reason you lost DARPA (the U.S. Defense Advanced Research Projects Agency) funding—they likely detected the existence of these backdoors and did not want to develop any derivative based on this code.
> >
> > This is also why some people inside the FBI have recently been aggressively promoting using OpenBSD for VPN and firewall deployment in virtualized environments. For example, Scott Lowe is a well-known author in the virtualization field who happens to also be an FBI employee. He recently published several tutorials on using OpenBSD virtual machines in enterprise VMware vSphere deployments.
> >
> > Merry Christmas…
> >
> > Gregory Perry
> >
> > Chief Executive Officer
> >
> > GoVirtual Education
> >
> > "VMware Training Products and Services"
> >
> > Phone: 540-645-6955 ext. 111 (local)
> >
> > Free phone: 866-354-7369 ext. 111
> >
> > Mobile: 540-931-9099
> >
> > Fax: 877-648-0555

Is there an FBI (Federal Bureau of Investigation, responsible for intelligence and security affairs) backdoor in the so-called most secure operating system in the world? The OpenBSD project promptly audited the existing code and found no backdoor.

A week later, Theo de Raadt published another letter: [Latest Developments on the OpenBSD IPsec Backdoor Allegations](https://lwn.net/Articles/420858/).

> Latest Developments on the OpenBSD IPsec Backdoor Allegations
>
> From: Theo de Raadt <deraadt-AT-cvs.openbsd.org>
>
> To: Kurt Knochner <cdowlker-AT-googlemail.com>
>
> Subject: Re: The Allegations Concerning OpenBSD IPsec
>
> Time: Tuesday, December 21, 2010 12:34:54 -0700
>
> Cc: tech-AT-openbsd.org
>
> There is no "lead" (whether true or false),
>
> Indeed, these allegations do not provide any facts pointing to specific code.
>
> My view at the moment is roughly as follows:
>
> (a) NETSEC, the company, engaged in a kind of special business close to Washington, D.C., accepting contracts from certain government agencies to carry out work on security and anti-security.
>
> (b) Background: 1999–2001 was a special period, when many U.S. government agencies were loosening restrictions on cryptographic technology, because cryptography was handed over from the Department of Defense (DOD) to the Department of Commerce (Commerce) so that it could be "exported under certain restrictions"; the result was that use of cryptography in the private sector was about to explode, so the government, in order to keep being able to eavesdrop, was not only inventing technical means but also inventing "justifications" (they have always been addicted to eavesdropping).
>
> (c) Gregory Perry worked at NETSEC and was responsible for interviewing and hiring Jason (who had just graduated at the time); by the time Jason started working, Perry had already been "expelled" from the company for some unknown reason.
>
> (d) Jason did not specifically work on cryptography; he mainly wrote device drivers, but because the ipsec layer also involves IPCOMP, he also modified code in the ipsec layer. That is, he touched the data-flow part, not the algorithm part.
>
> (e) After Jason left, Angelos took on a NETSEC contract (he had been working on the ipsec stack for four years and was the architect and principal developer) and, while traveling around the world, wrote the cryptographic layer, enabling the ipsec stack to pass requests to the drivers Jason had written earlier. This cryptographic layer contained a poorly designed and insecure "half IV" idea favored by the U.S. government at the time. After the contract ended, this code was removed. Soon afterward, the CBC oracle problem was also published, and the encryption/ipsec code began to move to random IVs (perhaps this could not be done before, because we lacked high-quality, fast pseudorandom number generators such as arc4random). I do not think these two problems, or other undiscovered ones, were out of malice. All the problems we have unearthed so far are products of that specific historical period.
>
> (f) Jason and Angelos wrote a great deal of code for many parts of the systems we rely on every day, not just the ipsec stack. I forwarded their accusation, but I still find it hard to personally blame them. Please see the content of (a)-(c) in my original email.
>
> (g) I believe NETSEC was very likely required by contract to write the backdoors, as the allegations state.
>
> (h) If these backdoors were indeed written, I do not believe they entered our source tree. They may have been deployed as NETSEC's own products.
>
> (i) If NETSEC's projects of this kind exist, I do not know whether Jason, Angelos, or others knew of or participated in them.
>
> (j) If Jason and Angelos knew that NETSEC was doing this kind of thing, I expect they would have told me. The project and I might have made some adjustment in that situation; exactly how, I am not sure. From this angle, I think Jason's email was not entirely forthcoming.
>
> (k) I am glad that everyone is starting to use this opportunity to audit this important part of the source tree—for too long many people assumed it was "safe."
>
> Where do you start auditing the code? There is too much code.
>
> In fact, this is only a small part of the source tree. If each of us does our part, things will get better. It still will not be perfect; it is still too large. But we have already proved that as long as we keep looking for small bugs or unclear spots in the source tree little by little and improving them, we will eventually achieve results. So I cannot point to exactly where to start.
>
> Since I have already started, I will keep going, at least from the cryptography code and the pseudorandom number generator.
>
> After you sent the email, at least 10 people went to study this code. I myself found a small bug in another part of the random-number subsystem and am now cleaning up a fairly complex function.
>
> This is already the best result we can hope for.
>
> From the "half-full glass" point of view, it is reassuring to see everyone trying! :-)
>
> By the way: iTWire mentioned that two bugs were found in the cryptography code. Can you tell me the details of these two bugs?
>
> <https://web.archive.org/web/20260120172710/https://itwire.com/opinion-and-analysis/open-sauce/439>...
>
> These are the first two bugs found. The first is related to the CBC oracle problem mentioned earlier (Angelos fixed it in the software encryption stack, but it was ignored in all the drivers Jason maintained. At the time, neither Jason nor Angelos worked for NETSEC, so I think this was just an oversight, though a fairly serious one).
>
> ```text
> CVSROOT:        /cvs
> Module name:    src
> Changes by:     [mikeb@cvs.openbsd.org](mailto:mikeb@cvs.openbsd.org)   2010/12/15 16:34:23
>
> Modified files:
>    sys/arch/amd64/amd64: aesni.c via.c
>    sys/arch/i386/i386: via.c
>    sys/arch/i386/pci: glxsb.c
>    sys/dev/pci: hifn7751.c hifn7751var.h safe.c safevar.h
>             ubsec.c ubsecvar.h
>
> Log message:
> Bring the CBC oracle attack mitigation from version 1.32 of cryptosoft.c into
> the hardware-accelerated cryptography drivers. This fixes the aes-ni, via xcrypt,
> glxsb(4), hifn(4), safe(4), and ubsec(4) drivers.
> ```
>
> Original commit message (from Angelos):
>
> ```text
> In CBC mode, do not retain the last blocksize bytes of ciphertext as the IV for
> the next message. Each message should obtain a new IV with arc4random().
>
> Approved by: deraadt, markus, djm
>
> CVSROOT:        /cvs
> Module name:    src
> Changes by:     [jsg@cvs.openbsd.org](mailto:jsg@cvs.openbsd.org)     2010/12/16 09:56:08
>
> Modified files:
>    sys/crypto: cryptodev.h
>    lib/libssl/src/crypto/engine: hw_cryptodev.c
>
> Log message:
> Remove CRYPTO_VIAC3_MAX from cryptodev.h, placing it in the only file that uses
> it.
>
> Requested and approved by mikeb.
> ```
>
> Some more recent commits also stem from this audit. Please see the update log (Changelog).

Jason L. Wright, mentioned in the letter, also publicly stated that he had not planted a backdoor in the software:

> I hereby state clearly that I did not add a backdoor to the OpenBSD operating system or the OpenBSD cryptographic framework (OCF). The code I worked on in this effort mainly concerned the device drivers supporting this framework. I believe I never touched isakmpd or photurisd (user-space key-management programs), and I rarely touched the inner implementation of ipsec (though I did deal with cryptodev and cryptosoft). However, I welcome an audit of all the code I committed to the OpenBSD code repository.

Gregory Perry later [replied](https://cryptome.org/2012/01/0032.htm):

> The FBI Backdoor in OpenBSD, the RSA Encryption Flaw, and Cryptome
>
> Sender: Gregory Perry <Gregory.Perry [at] govirtual.tv>
>
> Subject: Follow-up on the discussion thread about a backdoor in the OpenBSD cryptographic framework
>
> Date: Thursday, January 12, 2012 01:57:39 +0000
>
> As promised, here is a follow-up on the discussion thread about a backdoor in the OpenBSD / OpenBSD cryptographic framework. A level-three fire occurred in our home during the Christmas holiday, and I have only just come back online.
>
> 1) Around 1997, the FBI found Lew Jenkins, the chairman and CEO of Premenos Technology Corp., who at the time was developing an enterprise EDI (Electronic Data Interchange) transaction software suite called "Templar."
>
> 2) At the time, cryptographic technology (especially public-key encryption algorithms) was still regarded by the U.S. government as munitions, so the FBI may have been interested in Premenos's research on key escrow and RSA encryption session recovery.
>
> 3) Part of Mr. Jenkins's research was conducted in collaboration with an Ecuadorian, who provided Premenos with at least one mathematical vulnerability in the RSA encryption algorithm, related to the conversion of RSA-encrypted moduli under different radices. Mr. Jenkins and Premenos also maintained extensive ties with the British royal family, including some British nobles involved in Internet communication technologies.
>
> 4) Premenos investor Ross Pirasteh is said to have once been the finance minister of the Iranian King (the Shah), and may even have been the Shah himself. Legend has it that before or during the Islamic Revolution led by Khomeini in 1979, Ross and his family were secretly smuggled out of Iran wrapped in a Persian carpet. After arriving in the U.S., the FBI provided the family with new identities, for reasons best left unstated. I met Ross in the early 1990s during a GPS-based car tracking project (non-military GPS), and in 1995 I introduced him to Templar; shortly after, he became an investor in Premenos.
>
> 5) In 1999, I, together with Ken Ammon and Jerry Harold, founded a computer security engineering company: Network Security Technologies Inc. (NETSEC). Ken was CEO, Jerry was COO, and I was CTO. Ken and Jerry were former senior staff in the NSA's information security division, with extensive connections in the Department of Defense and federal government. We provided hosted network security, penetration testing, vulnerability analysis, and reverse-engineering services to the federal government and the private sector.
>
> 6) NETSEC's first investor was Ross Pirasteh, who provided a bridge loan to start the company. The early Series A financing came from an angel group in Boca Raton, which I believe Ross introduced to Ken and his wife, but I do not know the details.
>
> 7) The first product we originally planned to launch was an ATM-based, high-speed embedded network security device, deployed in the customer's network for remote protocol analysis, monitoring, intrusion detection, and prevention. Each device connected to NETSEC's Network Operations Center (NOC) for monitoring through an encryption-accelerated VPN channel. The NOC prototype and network management system were designed by me. In developing this embedded hardware and seeking a foundry, I hired the engineers Doug Bostrom and Wayne Mitzen, who had previously worked at some telemetry-related company of Ross in Boston (see U.S. Patent 6,208,266).
>
> 8) In that project, I contacted Theo de Raadt of the OpenBSD project, hoping to secure funding and implement POSIX-compliant preemptive real-time thread capabilities in OpenBSD to replace the costly VxWorks RTOS (OpenBSD and its license are free and patent-unburdened). NETSEC provided hardware and funding to support the early development of the OpenBSD cryptographic framework (OCF), which was based on the HiFN series of encryption-acceleration chips and was eventually merged into the OpenBSD kernel. We originally wanted to use Broadcom, but because Ken had connections with HiFN, we initially used HiFN's chips. The x86 hardware of the late 1990s could not handle the high-speed DES and 3DES encryption tasks under the FIPS 140-1 and 140-2 certification requirements, so dedicated encryption processors were needed to achieve network throughput at the ATM level.
>
> 9) Not long after, NETSEC launched a project with the U.S. General Services Administration (GSA), the GSA Technical Support Center. This center was a joint project of the FBI and the Department of Defense, aimed at providing reverse-engineering and cryptanalysis services to the federal and military sectors. The project leader was the FBI's Ron Bitner (at least he claimed to be), and the GSA-funded representative was Dave Jarrell. When I first participated in the project, I raised concerns about the blurred (or even nonexistent) division of responsibilities between the FBI and the DoD, which was a clear violation of the Posse Comitatus Act (PCA). Ken explained that a multilevel security system such as Trusted Solaris would be used, to allow information at different classification levels to be shared between the FBI and the DoD, thereby nominally maintaining the traditional separation of military and civil. But I sensed trouble brewing, and I stopped participating in the project.
>
> 10) Later that same year, at a company meeting, I announced my resignation from NETSEC and the founding of an embedded wireless bandwidth-management company. Due to a two-year non-compete agreement with NETSEC, during that period I could not work in the security field.
>
> Clearly, this story cannot be told in a single page. But it is worth noting that the seemingly adversarial relations between the U.S. and "hostile countries" such as Iran are, in fact, closely intertwined. In 1995, the FBI firmly opposed loosening restrictions on cryptographic exports, yet by 1999 its attitude changed sharply (for example, see this report: <https://www.nytimes.com/1999/10/11/business/technology-easing-on-software-exports-has-limits.html>
>
> In my view, the FBI—or rather, certain officials in the government at the time—actively pushed for easing the export restrictions on cryptographic technology only after discovering a critical flaw in the RSA encryption algorithm. Compared with the mainstream Diffie-Hellman public-key encryption method of the time, RSA did indeed have undisclosed weaknesses. It is also worth noting that the RSA Security company did not seek to extend the RSA patent after its expiration in the U.S. (U.S. Patent 4,405,829), which is surprising. By ordinary rules, they could have easily obtained an extension on national-security grounds, yet they let the patent expire on their own, making the RSA algorithm a public standard while the company earned considerable revenue from licensing the RSA algorithm in the U.S.
>
> If the above speculation is true, then it can be reasonably asserted that the FBI deliberately promoted the adoption of an encryption algorithm with fundamental weaknesses, for the purpose of eavesdropping on domestic communications, thereby seriously weakening U.S. critical infrastructure and military capabilities. This had a profound impact on a large amount of technology based on the RSA encryption algorithm, such as military GPS used for weapon positioning, Common Access Card smart cards, and commercial smart-card technologies used in RFID and contactless payment. For embedded systems, these standards were almost already set, and most OpenBSD / OpenBSD cryptographic framework installations were embedded in form, with almost no upgrade path because of their small footprint and the permissive BSD license. There may be millions or even tens of millions of embedded devices running OpenBSD worldwide, such as routers, firewalls, and VPN devices; in addition, many operating systems directly integrated the OpenBSD cryptographic framework and the PF firewall stack, but did not audit the source code, relying on the OpenBSD project's security reputation and credibility.
>
> If you have any other questions, please feel free to contact me. Wishing you and Cryptome a pleasant 2012.
>
> Gregory Perry

By this point, the main course of the incident has been introduced. Looking at the outcome, the incident contains some content that may provoke controversy.

## Appendix: Other Security-Focused BSD Systems

### HardenedBSD

Security-focused BSD operating systems are not only OpenBSD; you can also try [HardenedBSD](https://hardenedbsd.org/), which was forked from FreeBSD in 2014.

Its official website states, "Our primary goal is to perform a clean-room development of the publicly documented parts of the Grsecurity patch set (a kernel patch set that enhances Linux kernel security)."

> The Grsecurity patch set provided to the Linux kernel is garbage.
>
> —Linus Torvalds (founder of Linux)

### CheriBSD

The [CheriBSD official website](https://www.cheribsd.org/)

CheriBSD implements Capabilities (capability-style pointers) on top of FreeBSD, providing memory protection and software isolation. CheriBSD mainly targets the ARM and RISC-V architectures and is jointly developed by SRI International (formerly the Stanford Research Institute) and the University of Cambridge.

### FuguIta

The [FuguIta official website](https://fuguita.org/)

FuguIta is a Live system developed based on OpenBSD, and it supports some models of Raspberry Pi (Raspberry Pi 3/4/5, arm64 architecture).

## Exercises

1. What are the fundamental differences between different BSD distributions and different Linux distributions?
