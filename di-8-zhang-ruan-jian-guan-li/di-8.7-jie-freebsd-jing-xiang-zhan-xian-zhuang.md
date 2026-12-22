# 8.7 The State of FreeBSD Mirror Sites

The official FreeBSD rsync service is not open to the public, and the project does not accept applications for official secondary mirrors. This section sorts out the policy constraints, historical evolution, and community practice around mirror-site deployment, providing background reference for readers interested in participating in mirror construction.

## The Current State and Basic Landscape of Mirror Sites

### The Official rsync Service Is Not Open

The current FreeBSD mirror-site ecosystem faces two core constraints:

1. The official rsync service is not yet open to the public;
2. The project does not accept applications for official secondary mirrors.

According to verifiable historical information, the FreeBSD project stopped its public rsync service by May 2015 at the latest. The related document [Add small section explaining we are not allowing public mirrors of packages and possible workarounds.](https://reviews.freebsd.org/R9:3418e47d2f6cd8dd04ac934f38d136ba9101a5a8) records the project's decision to prohibit public package mirrors and the alternatives. The official reason given is as follows:

> Due to very high requirements of bandwidth, storage and administration the FreeBSD Project has decided not to allow public mirrors of packages.

---

The latest official reply obtained in February 2025 further clarified the project's position:

> On Fri, 28 Feb 2025, at 17:45, ykla wrote:
>> How to mirror pkg and update from official mirror sites?
>
> As we replied on several occasions before: pkg and freebsd-update need machines under our control with internet connectivity to the rest of our cluster.
>
> At one point someone tried to offer a machine in Nanjing. That then turned into a virtual machine and the conversation went nowhere. We can't use a virtual machine. We need real hardware. With real storage. And real transit.

> **Note**
>
> In the reply above, “machines under our control” means machines on which the project holds root access, and “real hardware” means bare metal.

### Analysis of Possible Reasons for Not Opening Up

#### Security Factors

Tracing the historical record, the FreeBSD infrastructure cluster suffered a security intrusion in 2012. After fully switching to the pkg distribution mechanism, the project terminated the authorization of external mirrors to safeguard software-supply-chain integrity and security.

References:

- delphij. The FreeBSD.org Intrusion This Time[EB/OL]. (2012-12-17)[2026-03-25]. <https://blog.delphij.net/posts/2012/12/freebsdorg-2/>. Chinese explanation.
- FreeBSD Project. FreeBSD.org intrusion announced November 17th 2012[EB/OL]. (2012-11-17)[2026-03-25]. <https://www.freebsd.org/news/2012-compromise.html>. The FreeBSD project's official statement.

#### Transmission-Mechanism Factors

The current cluster's data-synchronization mechanism uses a direct transfer method based on the ZFS file system (understood by the community to be implemented through the `zfs send` / `zfs receive` commands), rather than the traditional rsync mirror-synchronization mode. This also limits the feasibility of external mirrors.

#### Resource-Constraint Factors

According to [[NEW MIRROR] New full mirror in Belgium](https://bugs.freebsd.org/bugzilla/show_bug.cgi?id=288631), the cluster administrator bofh replied as follows:

> There are couple of reasons:
>
> 1. Bandwidth from our central servers. Increasing number of community mirrors require more bandwidth in case everyone starts pulling altogether like just after a new quarterly branch
> 2. While many sites are excited to create mirrors as they think they have real bandwidth in reality they lose their moral bandwidth in couple of days and our mirrors are no longer in sync. We are often communicated regarding the problems of other community mirrors. We already operate in a tight schedule and often overseeing other mirrors is just another nail in the wall.
> 3. We still accept mirrors but on a different way. If people can sponsor bare metal we would be happy to deploy a new mirror. However our mirror requirements are pretty high. You can have a look at the following to understand our requirements:
>
> - <https://wiki.freebsd.org/Teams/clusteradm/generic-mirror-layout>
>
> - <https://wiki.freebsd.org/Teams/clusteradm/tiny-mirror>

> **Thinking Question**
>
>> I think “not accepting community mirrors” and “refusing mirrors” are two completely different things. Ubuntu has a large number of community mirrors, of which only a very few are truly officially recognized. This essentially reflects the user's freedom of choice. Users can choose the official mirror that appears more secure, or sacrifice some security and privacy for speed. We are not qualified to make this choice for users.
>>
>> For someone about to die of thirst, the question is not whether he should drink Coca-Cola or sewage.
>
>> By closing rsync and not providing other synchronization channels, while most open-source mirrors rely on rsync, they have actually hindered the FreeBSD project's own development. The project claims insufficient bandwidth, but I doubt OpenBSD or NetBSD has significantly more bandwidth. Yet they let users make their own choices through an open and free approach.
>>
>> Just like what happened today: I criticized a speed-testing tool said to be used for testing and switching between different FreeBSD package mirrors, yet installing it required pulling in 45 additional dependencies. This is like imagining what clothes the emperor should wear and which golden hoe to till the field with—or inventing a light bulb that can only be lit during the day.
>>
>> I am not criticizing any individual; what I really question is whether this system and its design are reasonable.
>>
>> FreeBSD has only technically switched to Git; its thinking is still stuck in the SVN era. SVN is centralized, unified, and strongly permissioned; Git is distributed, permissionless, and allows free branching. The contemporary Internet emphasizes decentralization and sharing. There is no why; just as urbanization and counter-urbanization are both reasonable and both unreasonable, it is only that a trend requires us to do this or that, otherwise we lose the rationality of our own existence. You are right and it is reality that they may synchronize for a few days and then let it go. But the problem is that the choice should depend on the user rather than the project itself. I think this is a manifestation of paternalism. It also shows that the difficulty of transforming an old project lies more in philosophy than in technology.
>>
>> Today I have arrived at Longnan; tomorrow I enter Chao, and the four columns of troops have all advanced as scheduled, so the bandits are certain to be defeated. When I was at Hengshui, I once sent a letter to Shide saying: “It is easy to defeat the bandits in the mountains, but hard to defeat the bandit in the heart.” Merely wiping out petty thieves is nothing remarkable. If you worthy gentlemen sweep away the bandits in your hearts and achieve the merit of clearing and pacifying, this is truly a peerless great achievement of a great man. Over the past few days I trust you have already obtained the strategy of certain victory, and the report of victory will come soon. What joy could compare!
>>
>> Rifu is of fine quality and truly can be studied together with; by now he has probably set out by boat. If he has not yet gone, show him this to convey my regards. The affairs in the office are left to Shangqian, who I think will not be annoyed by their triviality. My little son Zhengxian still hopes you will favor him with supervision and reproof from time to time. (*The Complete Works of Wang Yangming*, Volume 4, Prose Record 1, “Letter to Yang Shide and Xue Shangqian”)
>
>> Combining the historical facts of Wang Yangming's pacification of southern Jiangxi, reform of official administration, cleansing of court and countryside, and breaking the “bandits in the heart” of officials and people, please explain to the reader: is forcing someone to be free itself a kind of freedom or a kind of fascism?

### There Is Currently No Official FreeBSD Mirror Site in Mainland China

After multiple attempts at communication (including about five contacts through the mailing list, three of which received responses and two of which did not), no effective progress was made. The main official reply was “we are very sorry, but there is already a mirror in the Taiwan region,” without providing further explanation of the specific process for mirror applications. In addition, a mirror was specifically requested from the Linux User Group of the University of Science and Technology of China, and the feedback was that the FreeBSD official side also did not respond.

Currently closed (Closed as not planned) unofficial mirror-request issues:

USTC:

- <https://github.com/ustclug/mirrorrequest/issues/172>
- <https://github.com/ustclug/mirrorrequest/issues/171>

Currently closed unofficial mirror-request issues:

TUNA: <https://github.com/tuna/issues/issues/16>

## A Call for University Students to Participate in Mirroring FreeBSD

If conditions permit building an unofficial mirror, you can use the synchronization scripts provided by USTCLUG:

1. USTCLUG. FreeBSD-pkg Script[EB/OL]. [2026-03-25]. <https://github.com/ustclug/ustcmirror-images/blob/master/freebsd-pkg/sync.sh>.
2. USTCLUG. FreeBSD-ports Script[EB/OL]. [2026-03-25]. <https://github.com/ustclug/ustcmirror-images/blob/master/freebsd-ports/sync-ports.sh>.

to build an unofficial mirror site. A rose given to another leaves a fragrance on your hand.

University students are especially encouraged to use on-campus resources to build one, or to synchronize directly from USTC's `rsync` service. It is recommended to consult USTCLUG before synchronizing, to avoid unnecessary trouble; contact: [lug@ustc.edu.cn](mailto:lug@ustc.edu.cn). Refer to [USTC Mirror Synchronization Methods and Notes](https://mirrors.ustc.edu.cn/help/rsync-guide.html) for synchronization.

## The Basic Requirements for Mirror Sites Given by the Official Side

- Root privileges on the server are likewise scarce in China, and open-source mirror sites usually do not grant them;
- IPv6 and a BGP network—also relatively scarce in China; the CN2 network in particular is also scarce in mainland China, but this is not an official FreeBSD requirement, rather an additional consideration of the domestic network environment;
- Sufficient storage space (a tiny mirror is about 16 TB; a full mirror needs much more) and 1 G of bandwidth;
- A tiny mirror needs 1 server; a full mirror needs multiple;
- The filing (ICP) issue—a dedicated company or social organization is needed to file for cn.FreeBSD.org;
- And the biggest problem: **lack of funding**.

For details, see:

- Tiny mirror: <https://wiki.freebsd.org/Teams/clusteradm/tiny-mirror>
- Full mirror: <https://wiki.freebsd.org/Teams/clusteradm/generic-mirror-layout>

## Unofficial Mirror Sites

FreeBSD has no official mirror site in mainland China; there is an official mirror in the Taiwan region of China (as of the second quarter of 2026, the Taiwan mirror has been in a long-term outage, and the project is working to restore it).

The few mirror sites in mainland China that can synchronize normally all do not use `rsync` or similar methods to synchronize, but adopt some special means.

- [FreeBSD-pkg script](https://github.com/ustclug/ustcmirror-images/blob/master/freebsd-pkg/sync.sh)
- [FreeBSD-ports script](https://github.com/ustclug/ustcmirror-images/blob/master/freebsd-ports/sync-ports.sh)

> **Tip**
>
> Those with the capacity are called upon to maintain and revise the above two scripts, to reduce the pressure on the USTC mirror and at the same time provide better FreeBSD mirror service in China.

FreeBSD currently has several unofficial mirror sites in mainland China:

| Mirror site | Service type | Link | Notes |
| ----------- | ------------ | ---- | ----- |
| USTC Mirror | pkg, Ports, pub | <https://mirrors.ustc.edu.cn/> | Contact: [lug@ustc.edu.cn](mailto:lug@ustc.edu.cn) |
| USTC Mirror | FreeBSD Pub | <https://mirrors.ustc.edu.cn/freebsd/> | / |
| USTC Mirror | FreeBSD Packages | <https://mirrors.ustc.edu.cn/freebsd-pkg/> | / |
| USTC Mirror | FreeBSD Ports | <https://mirrors.ustc.edu.cn/freebsd-ports/> | [Usage documentation](https://mirrors.ustc.edu.cn/help/freebsd-ports.html) |
| NetEase 163 Mirror | pkg, Ports (upstream is USTC) | <https://mirrors.163.com/> | / |
| NetEase 163 Mirror | FreeBSD Pub | <https://mirrors.163.com/freebsd/> | / |
| NetEase 163 Mirror | FreeBSD Packages | <https://mirrors.163.com/freebsd-pkg/> | / |
| NetEase 163 Mirror | FreeBSD Ports | <https://mirrors.163.com/freebsd-ports/> | / |
| Nanjing University Open Source Mirror | pkg, Ports (upstream is USTC) | <https://mirrors.nju.edu.cn/> | Contact: [GitHub Issue](https://github.com/nju-lug/NJU-Mirror-Issue/issues) |
| Nanjing University Open Source Mirror | FreeBSD Pub | <https://mirrors.nju.edu.cn/freebsd/> | / |
| Nanjing University Open Source Mirror | FreeBSD Packages | <https://mirrors.nju.edu.cn/freebsd-pkg/> | / |
| Nanjing University Open Source Mirror | FreeBSD Ports | <https://mirrors.nju.edu.cn/freebsd-ports/> | / |

Official FreeBSD contact:

- [mirror-admin@freebsd.org](mailto:mirror-admin@freebsd.org)
- [freebsd-hubs@freebsd.org](mailto:freebsd-hubs@freebsd.org); this mailing list seems no longer active.

## Other Approaches or Solutions

Build and distribute your own with Poudriere. For example, [RISC-V FreeBSD-pkg software source is online! 11619+ precompiled packages help build FreeBSD environments quickly](https://mp.weixin.qq.com/s/ngv3eZh1TEVgk3Pn3XfRBg) (the project is no longer maintained).

## Exercises

1. Find the FreeBSD-pkg synchronization script provided by USTCLUG, build a minimal pkg mirror locally, and test whether it can be used as a software source by other FreeBSD systems.

2. Compare the mirror-site authorization policies of the FreeBSD, OpenBSD, and NetBSD projects, and analyze how these differences affect their respective user-base sizes and ecosystem health.

3. Suppose a bare-metal server could be sponsored to the FreeBSD project; design a complete mirror-site deployment plan.
