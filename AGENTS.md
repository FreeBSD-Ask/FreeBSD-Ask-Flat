# AGENTS.md

This file is for AI agents and automated collaborators. It specifies how to read, modify, verify, and commit in this repository. The complete specification for human contributors is in `CONTRIBUTING.md`. Before performing writing or bulk modification, read `CONTRIBUTING.md` and the relevant workflow configurations in `.github/workflows/`; if this file conflicts with either, follow the two and report the conflict to the maintainers rather than choosing for yourself.

## Repository Positioning

This repository is the English edition of *FreeBSD Ask*, written in Markdown and rendered with GitBook (book.bsdcn.org). Site building and the site icon are maintained separately in the FreeBSD-Ask/FreeBSD-Ask.github.io repository (using the FreeBSD-Ask/zola-vitepress theme); this repository provides the content only. It accepts every tutorial related to FreeBSD and the various architectures, whether by expanding existing chapters or creating new ones; literary-story chapters accept personal experience and insights. CI performs format checks, table-of-contents sync, link and image verification, word counting, and PDF/EPUB generation. The body uses only basic Markdown syntax to guarantee GitBook compatibility.

## Directory and Naming

- Chapter directories are `di-<number>-zhang-<title pinyin>`, and chapter files are `di-<number>.<section>-jie-<section title pinyin>.md`; the chapter number in the two must match.
- There are also `qian-yan` (preface), `fu-lu1`, `fu-lu2` (appendices), `hou-ji` (afterword), and `.gitbook/assets` (body images); site icons live in the `static/` directory of the FreeBSD-Ask/FreeBSD-Ask.github.io repository, not here.
- New chapters must be registered in `SUMMARY.md` at the same time; the registered path and the actual location must match.
- Temporary scripts and intermediate artifacts go in `script/` or `scripts/` (both gitignored and out of lint scope); no new files or directories at the repository root apart from the manuscript and existing configuration.

### Pinyin Transliteration Rules

`<title pinyin>` in chapter and section titles is transcribed verbatim from the title in `SUMMARY.md`, not newly devised:

- Take the toneless pinyin of the Chinese characters word by word, joining characters and words with a single hyphen, with no spaces, no tone marks, and no punctuation: `显卡驱动` is written `xian-ka-qu-dong`.
- Latin letters, abbreviations, and version numbers in titles are kept as-is and lowercased: `FreeBSD` is written `freebsd`, `KDE 6` is written `kde-6`, `IBus` is written `ibus`.
- Duns, commas, slashes, colons, interpuncts, and spaces all become hyphens; parenthetical qualifiers are transcribed and attached to the word they modify: `(pkg)` is written `-pkg`, `(X11)` is written `-x11`.
- Do not add words beyond the title, do not omit qualifiers within the title, and do not add an English gloss or drop parenthetical content; all of those are violations.
- The section number before a title (such as `10.4`) and the space after it do not enter the pinyin segment; even a summary heading that is a single word must be transcribed in full, not truncated to that word.
- Exceptions must be recorded one by one in `CHANGELOG.md`; typical cases are closed-up words consistent with upstream product naming, such as `pgAdmin 4` written as `pgadmin4`.
- File names allow only `a-z`, `0-9`, `.`, and `-`; no Chinese characters, uppercase letters, spaces, underscores, full-width punctuation, or tone marks.

Examples:

| Title | File name |
| ----- | --------- |
| 3.1 George Berkeley and the BSD Cultural Tradition | `di-3.1-jie-qiao-zhi-bei-ke-lai-yu-bsd-wen-hua-chuan-tong.md` |
| 8.8 Building FreeBSD Binary Packages (pkg) | `di-8.8-jie-zhi-zuo-freebsd-er-jin-zhi-bao-pkg.md` |
| 33.3 pgAdmin 4 | `di-33.3-jie-pgadmin4.md` |
| 38.5 The R Language | `di-38.5-jie-r-yu-yan.md` |
| Chapter 13 Desktop Environments | `di-13-zhang-zhuo-mian-huan-jing` |

Before renaming, check each item one by one: remove the section-number prefix from the title, transcribe by the rules above, and the result must be identical to the file name character by character. When batch checking, you can use pypinyin to recover the pinyin from `SUMMARY.md` titles and compare with the actual file names, judging each deviation individually rather than by sampling.

### Renaming and Reordering

- Always use `git mv` to migrate; never delete and recreate, to preserve commit history.
- When only the case differs, migrate in two steps through a temporary file name; in repositories where `core.ignorecase` is true, `git add` and `git reset` may still restore the index path to the original case, so after migrating, recheck with `git ls-files` and, if necessary, use `git update-index --force-remove` together with `git update-index --add --cacheinfo` to write the new form explicitly.
- Before committing, verify the paths listed in `SUMMARY.md` with `git ls-tree -r HEAD`; problems where the file is locally visible on Windows but judged missing on Linux usually stem from case differences.
- Renaming must sync the registration path in `SUMMARY.md`; `mu-lu.md` is regenerated from `SUMMARY.md` by `mulu.yml` and must not be hand-edited.
- After renaming, adding, or deleting chapters, record the old and new names, the changes, and the reasons under the current season's section in `CHANGELOG.md`.
- When adding or removing sections leaves a gap in the numbering, the following sections move up in turn, and the file names, first-level headings, and `SUMMARY.md` must all be synced; numbering must not jump (for example, from 13.1 directly to 13.3).
- File-name changes break existing links in GitBook and the PDF; note this in `CHANGELOG.md`.

## Files That Are Overwritten Automatically

| File | Maintenance | Prohibited |
| ---- | ----------- | ---------- |
| `SUMMARY.md` | Maintained by hand; the only source of truth for the table of contents and first-level headings | Changing the first line `# Table of contents`; entries whose paths do not match the files |
| `mu-lu.md` | Generated from `SUMMARY.md` by `mulu.yml` | Hand editing |
| First-level headings of chapters | Overwritten from `SUMMARY.md` by `sync-headers.yml` | Changing only the H1 in the file without changing `SUMMARY.md` |
| Marker blocks in `README.md` | Overwritten by `update-ga4.yml`, `count-chinese.yml` | Hand editing the text inside the blocks |
| `CHANGELOG.md` | Maintained by hand; `create-pdf.yml` takes its full text as the release notes | Deleting historical entries or rearranging the structure |

## Local Verification

The format checks in CI are not merge gates; you must self-check before committing.

| Tool | Local version | Role |
| ---- | ------------- | ---- |
| markdownlint-cli2 | v0.24.1 (built-in markdownlint v0.42.1) | Syntax, blank lines, table structure; `--fix` repairs most issues |
| md-padding | 1.10.0 | Adds spaces between CJK and Latin characters |
| autocorrect | Not in the local dependencies | Spaces and full-width punctuation; CI installs it temporarily via yarn, and the repository has no package.json |

The version is whatever `markdownlint-cli2 --version` outputs. The markdownlint version inside that output is cli2's built-in dependency and is not necessarily the same as the separately installed markdownlint package; the global cli2 here is v0.24.1, the built-in markdownlint is v0.42.1, and the global markdownlint package is v0.42.0, so when comparing versions, note which one you are taking. The repository has no package.json, and these versions each upgrade independently and are not locked with the repository.

```sh
# Check
markdownlint-cli2 "**/*.md" "!en/**" "!.github/**" "!.gitbook/**" "!node_modules/**" "!script/**" "!.workbuddy/**" --config .github/.markdownlint.json

# Fix
markdownlint-cli2 "**/*.md" "!en/**" "!.github/**" "!.gitbook/**" "!node_modules/**" "!script/**" "!.workbuddy/**" --config .github/.markdownlint.json --fix
```

The `markdown-lint2.yml` in CI uses `**/*.md` with no exclusions; locally exclude `.github/` to avoid changing the workflows and their config, and exclude `.workbuddy/` and `script/` because both are gitignored and absent from the CI checkout, where `.workbuddy/` holds tool-written work records that `--fix` would break. `en/` was reserved for the English edition and no longer exists. After running `--fix` on the whole repository, recheck the diff to avoid unrelated files being swept into the change.

## Table Format (MD060)

`.github/.markdownlint.json` enables `compact` and `aligned_delimiter` for MD060: exactly one space between a cell and the pipe, and the delimiter row's pipes must align with the header by display width. `--fix` only adds the spaces beside the pipes; the alignment must be computed by hand.

Display width is counted with CJK characters as 2 and ASCII as 1. If a header column's content has display width W, the header cell with one space on each side occupies W + 2 columns, and the delimiter cell must also occupy W + 2 columns, of which the dashes and colons occupy exactly W columns, with one space on each side. Therefore:

- No alignment colon (`---`): W dashes
- Left or right alignment (`:---`, `---:`): W − 1 dashes
- Centered (`:---:`): W − 2 dashes

For the header `| FreeBSD 版本 | 支持情况 |`, the two columns' W are 12 and 8, so without a colon the delimiter row is `| ------------ | -------- |`, and centered it is `| :----------: | :------: |`, with 10 and 6 dashes respectively. Whether a column is centered depends only on the pipe position. In the centered example, if 8 and 4 dashes are written by mistake, the content width is only 10 and 6, narrower than the header by 2 columns each, so the pipes move forward and the check reports `MD060/table-column-style`, saying the pipes are not aligned with the header. When in doubt, write the sample table into a temporary file and run the command above; no error means it is correct.

The pipes in body rows do not participate in the alignment check and only need a single space; empty cells are written `| |`. The header declares how many columns, and data rows must have that many (MD056).

## Other markdownlint Rules That Must Be Followed

- MD041, MD025, MD003: the first non-blank line is the only one-level heading, ATX style `#`
- MD022, MD031, MD032, MD058: one blank line around headings, code blocks, lists, and tables
- MD040: fenced code blocks must be annotated with a language
- MD047, MD012, MD009: the file ends with a single newline, no consecutive blank lines, no trailing spaces
- MD034: bare URLs are written as `<https://example.com>`
- MD049, MD050: emphasis uses `*italic*` and `**bold**`
- MD013 is off (paragraphs are written one line per line, no hard wrapping), MD033 is off (inline HTML allowed), MD036 is off (emphasis used as a heading not checked)
- Line endings are forced to LF by `.gitattributes`; editing on Windows locally must avoid writing CRLF

## CI Overview

| Workflow | Trigger | Behavior |
| -------- | ------- | -------- |
| `audit.yml` | push, pull request, manual | Read-only format audit: markdownlint (no fix), encoding/line-ending/final-newline and SUMMARY path checks, plus `ask-sync check`; never auto-fixes |
| `markdown-lint2.yml` | workflow_dispatch only | Runs markdownlint with fix and opens a PR when changes are produced (excludes `.github/` and `.gitbook/`) |
| `AutoCorrect.yml` | repository_dispatch, workflow_dispatch | Runs autocorrect over all Markdown (excluding `.github/` etc.), fixes then lints, and opens a PR on change |
| `md-padding.yml` | repository_dispatch, workflow_dispatch | Adds CJK spaces and opens a PR on change |
| `links.yml` | Monthly on the 15th at 18:00 UTC, repository_dispatch, manual | lychee checks all links; creates or updates an issue on failure |
| `link-arch.yml` | workflow_dispatch only | Runs `.github/scripts/link.py`, commits external links to the Wayback Machine, archive.today, and Megalodon, retrieves archived addresses, writes them back, and opens a PR on change |
| `file-name-check.yml` | push (`**/*.md`) | Parses table-of-contents entries at the start of lines, checks that files exist and entries are unique, and creates or updates an issue (label summary-check) when missing or duplicated |
| `check-images.yml` | push (`.gitbook/assets/**` or `**/*.md`), manual | `check_images.py` compares image references with the files present, opening an issue (label report) when missing or unused |
| `mulu.yml` | push (`SUMMARY.md`) | Generates `mu-lu.md` and auto-commits (serialized with other auto-commit workflows) |
| `sync-headers.yml` | push, after `mulu.yml` completes | Overwrites each chapter's first-level heading from `SUMMARY.md` with an out-of-tree guard and auto-commits (serialized) |
| `create-pdf.yml` | Weekly on Sunday at 15:30 UTC, manual | main branch only; hash-pinned dependencies; tags `YYYY.MM.DD`, builds and publishes the PDF and EPUB |
| `codeql.yml` | push, pull request, weekly schedule, manual | CodeQL analysis for Actions and Python |
| `Auto-Assign.yml` | issue, pull request events | Auto-assigns ykla |
| `dependabot.yml` | daily | Checks Action and Cargo versions and opens PRs |
| `translation-sync.yml` | daily schedule and manual | Compares the Chinese source with the manifest and creates or updates an issue when it changes |

These constraints follow: format problems will not be blocked automatically on PRs; changes involving `README.md`, `mu-lu.md`, and first-level headings must be driven from the source file; the workflows' automatic commits rewrite the working tree, so avoid modifying the same files concurrently with them.

## Commit and PR

- Always commit to the main branch; PRs are auto-assigned to ykla and generate a GitBook preview site, updated on every push.
- When adding a subsection, thoroughly rewriting, or deleting a chapter, record the change under the current season's section in `CHANGELOG.md`. The format is `- YYYY.M.D` (month and day not zero-padded) plus a second-level indented entry, each stating the change first and then the reason introduced by "Reason:"; when the reason is self-evident it may be omitted.
- `CHANGELOG.md` entries record only changes and reasons, not sources, author signatures, review processes, or implementation parameters and version numbers; when a file path or command must be indicated, inline code may be used, and a PR or bug may be cited as evidence with `see [#number](link)` or an appended link.
- Chapter names are enclosed in English quotation marks; when a later change invalidates an earlier entry (for example, a "pending rewrite" has since been completed), revise the original entry rather than keeping it stale.
- Commit messages state the change in Chinese, with a PR number if applicable, such as `增补 (#2368)` or `第 13.9 节改用 Budgie 替代 CDE (#2364)`; the `CI:` and `chore:` prefixes belong to automatic commits, and human commits do not add them.
- Commit format fixes and content changes separately to avoid a full-repo `--fix` burying the content diff.
- The repository is large; if clone or pull fails, adjust http.postBuffer and the network proxy per `CONTRIBUTING.md`.

## Content Standards

Citations and evidence:

- Prioritize primary, secondary, and tertiary sources; verify primary sources and do not directly quote website content.
- Cite a link where a citation or inspiration is given; use an Internet Archive snapshot when long-term retention is needed.
- Trace conceptual content to specific FreeBSD source files, commit records, or functions, and cite the relevant standards, specifications, or legal documents; verify operational content in a real FreeBSD environment for reproducibility.
- Point out and correct errors and outdated content in the upstream official handbook; delete the corresponding chapters of techniques removed from FreeBSD.

Writing:

- Aimed at zero-foundation readers; assume no prior background; note the version number when introducing large software.
- Use the latest FreeBSD RELEASE as the baseline; forbid outdated content such as `pkg_add`, and note versions where necessary.
- When installing software, give both the pkg and the Ports methods, unless pkg is clearly not advised (such as some kernel modules).
- The root prompt is `#`, the ordinary user is `$`; do not substitute sudo, except when explaining sudo itself.
- Add a half-width space between Chinese and Latin characters and numbers.
- Untested content carries a tag: "**Warning:** The following content is theoretical and has not been practically tested. It is provided for reference only; if you can use it, please submit an issue so this tag can be removed."
- Reduce original quotations; rewrite and delete redundancy.
- The tone of the whole book is gentle but firm.
- Literary-story chapters must not be cut beyond typos and typesetting.
- Modifying a typo must be confirmed, per materials such as the 7th edition of 《现代汉语词典》.
- Do not use links on domestic platforms that cannot guarantee long-term access, such as Gitee.

AIGC:

- All AIGC content must be manually re-confirmed, verifying the reliability of its original sources and provenance, before submission; pure translation is exempt.
- The submitter is responsible for the content, whether or not it was generated by AIGC.
- Comply with the FreeBSD Chinese Community code of conduct and the relevant provisions on academic misconduct.

## Documentation Style

- Bare commands without options or parameters (such as `mv`, `cp`) do not take backticks; with options, parameters, or paths they do.
- Command blocks use `sh`; configuration files use the actual syntax; example output and commands are separated.

## References

- `CONTRIBUTING.md`: scope of inclusion, basic principles, detailed rules, open tasks
- `README.md`, `SECURITY.md`, `CODE_OF_CONDUCT.md`: project description, security policy, code of conduct
- `.github/workflows/`, `.github/.markdownlint.json`, `.github/.autocorrectrc`, `.github/lychee.toml`: the sole basis for CI behavior
