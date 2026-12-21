# Bug Reporting Process

> **Tip**
>
> Before submitting a bug report, it is advisable to ask on the mailing lists first to confirm the nature of the problem, avoid duplicate reports, and use community resources more effectively.

The FreeBSD defect reporting system is at [https://bugs.freebsd.org/bugzilla](https://bugs.freebsd.org/bugzilla) and provides defect tracking and management functions.

When a problem occurs, it is advisable to proceed as follows:

First confirm that the problem is not caused by the user's own operation or misconfiguration, checking with the following steps:

- Consult the list of frequently asked questions, documentation, or manuals;
- Search for relevant information with a search engine;
- Search the mailing lists to see whether anyone has reported a similar problem;
- Ask on the mailing lists.

For problems in a system that was just upgraded, check the notes in **/usr/src/UPDATING**; for third-party software that was just upgraded, check **/usr/ports/UPDATING** and **/usr/ports/CHANGES**.

The relevant file structure:

```sh
/
├── usr/
│   ├── src/
│   │   └── UPDATING # system upgrade notes
│   └── ports/
│       ├── UPDATING # Ports upgrade notes
│       └── CHANGES # Ports change log
└── var/
    └── log/
        └── messages # system log file
```

Determine whether the problem is a defect (bug). If the problem can be phrased as a question (for example, “How do I …?” or “Where can I find …?”), ask on the FreeBSD mailing lists first.

If it is confirmed to be a bug, verify that the system version is still supported; unsupported versions may receive no attention.

Confirm whether the bug has already been fixed:

- Check the system version and confirm whether updates and patches exist;
- Search the FreeBSD bug management system to confirm whether anyone has reported a similar problem.

If no one has reported a similar problem, a report can be submitted.

The following types of problems should not be submitted:

- An application already has a newer version (maintainers are usually notified automatically);
- For unmaintained software, submitting a bug report alone may receive no attention if there is no patch; if you are willing to maintain the software, submit the relevant request;
- If the problem cannot be reproduced, it is hard for others to solve;
- Requests to add new features (these can be discussed on the FreeBSD mailing lists, but it is advisable to implement them yourself first before submitting).

Determine whom the problem should be reported to:

| Problem scope | Report to | Exceptions |
| ------------- | --------- | ---------- |
| Base system components, documentation, or websites | FreeBSD developers | — |
| Software shipped with the system but maintained by others | FreeBSD developers | When the problem can be confirmed to be unrelated to the system, report to the software developer |
| Third-party software | The software developer | When the problem can be confirmed to be related to the system, report to FreeBSD developers |

Tips for writing the report:

- The Summary field becomes the email subject; do not leave it blank;
- “Summary” should be representative, concise, and clear;
- If a patch exists, be sure to upload it;
- Note the system version and computer architecture; for software compiled by yourself, also state the build settings;
- If the problem is reproducible, note the conditions under which it occurs;
- For a kernel problem, prepare the following information: hardware configuration, kernel configuration, whether debugging options are enabled, error messages or **/var/log/messages**, and state that **/usr/src/UPDATING** was checked but the problem remains (since this is often asked), as well as whether other kernels can be run;
- For a third-party software problem, prepare: the installed software, all environment variables that override **bsd.port.mk** defaults, and state that **/usr/ports/UPDATING** was checked but the problem remains (since this is often asked);
- Each report should contain only one problem unless several problems are closely related;
- Be cautious with controversial issues and discuss them first;
- Pay attention to formatting, especially when copying and pasting content;
- Back up the report in case a poor network connection causes submission to fail;
- Be polite: most recipients are volunteers, so please be understanding.

The following explains how to fill in a bug report:

Note that mailing lists are public and you may receive harassing messages; take protective measures or use a public mailbox.

- Summary: a brief overview, concise and clear;
- Severity: severity level, affecting only me / affecting some people / affecting many people; do not overestimate severity;
- Category: Bugzilla currently uses a two-level Product/Component structure. The main products are:
  - Base System: the base system
    - kern (kernel, libraries, built-in drivers, sections 2–4 of the manual), except the USB subsystem and threading libraries
    - bin (built-in programs)
    - conf (configuration files or startup scripts, section 5 of the manual)
    - usb (the USB subsystem)
    - threads (threading libraries)
    - standards (standards compliance)
    - a particular architecture (related to a specific architecture)
    - misc (other, or genuinely hard to classify; ask on the mailing lists first), and so on;
  - Ports & Packages: third-party software, whose main component is Individual Port(s);
  - Documentation: documentation or websites;
- Description (problem description): the content should be complete and detailed, and should not include personal speculation; include the runtime environment information in the description (system version, program version, system configuration, and so on).

FreeBSD has limited developers, and bug reports may go unanswered for a long time. Most recipients are volunteers and should not be held to unrealistic expectations. If possible, solve the problem yourself first and then submit it upstream.

> **Tip**
>
> [FreeBSD's GrimoireLab dashboard](https://grimoire.freebsd.org/) provides an overview of the current bug report status of the FreeBSD project, showing data analysis of project development activity and community contributions, so the situation can be understood intuitively.

## References

- FreeBSD Project. Writing FreeBSD Problem Reports[EB/OL]. [2026-04-17]. <https://docs.freebsd.org/en/articles/problem-reports/>. The official FreeBSD guide to writing problem reports, detailing the submission process and field meanings of bug reports.

## Discussion Questions

1. Find a submitted FreeBSD kernel bug report, analyze the completeness of the information it contains, reproduce its reporting process, and try to solve it.
2. Redesign a localized code of conduct.
3. The code of conduct of the free software community gradually evolved from an initial reflection of radical free-software egalitarianism into a gentler and more inclusive organizational governance tool. Compare the dispute-resolution mechanisms of the FreeBSD community's current CoC and the Linux kernel community's CoC, and analyze whether explicit codes of conduct have actually improved diversity of contributions to the community.
