# Translation and Maintenance Guide

This repository is the English edition of *FreeBSD Ask*, translated from the Chinese source repository [FreeBSD-Ask/FreeBSD-Ask](https://github.com/FreeBSD-Ask/FreeBSD-Ask). This document explains how the translation is kept in sync with the Chinese source and how to update it.

## Source and status

- Source repository: `FreeBSD-Ask/FreeBSD-Ask`
- Edition: the fourth Chinese edition (development version)
- Source commit of the current translation: see `.github/translation-manifest.json`
- Translation status: see `.work/PROGRESS.md` in the working copy (not tracked; it is created during translation sessions)

The English edition mirrors the Chinese source file for file. Directory and file names are kept exactly as in the source (pinyin), so links, bookmarks, and cross-references remain stable. Only the content and the headings are translated.

## Conventions

- [STYLE.md](STYLE.md): language variant, heading case, formatting, notes.
- [GLOSSARY.md](GLOSSARY.md): terminology, with the original Chinese term for reference.
- Every article must pass the six-pass review described below before it is committed.
- The first heading of every article must match its entry in [SUMMARY.md](SUMMARY.md) exactly; CI enforces this.
- The English edition has its own issue tracker: links to issues in English articles point to `https://github.com/FreeBSD-Ask/FreeBSD-Ask-Flat/issues`.
- Navigation anchors are localized with the translated headings (for example, `#基本认证` becomes `#basic-authentication`).

## Localization exceptions

The following differences from the Chinese source are intentional and approved:

1. `di-3.2-jie-bsd-xu-ke-zheng-gai-lan.md`: the Chinese edition includes an additional “non-official translation” code block for each license (Chinese translation of the English license text). The English edition omits those five blocks because the license text is already in English; the original English blocks are kept verbatim.
2. The Chinese edition's `GA_STATS`, `GA_BADGES`, and `CHINESE_CHAR_COUNT` marker blocks in `README.md`, and the `count-chinese.yml` and `update-ga4.yml` workflows, are specific to the Chinese website statistics and are not applicable to the English edition.
3. Issue links in warning tags point to the English edition's issue tracker rather than the Chinese repository's tracker.
4. Natural-language text inside code blocks (command output, timeline labels, UI text) may be translated; commands, configuration syntax, and identifiers remain unchanged.

## Six-pass review

Each article is translated and reviewed in six passes. Passes 1–3 are review (`审`), passes 4–6 are proofreading (`校`).

1. **Bilingual pass** — compare the translation with the Chinese source paragraph by paragraph; check for omissions, mistranslations, terminology, numbers, code, links, and images.
2. **Monolingual pass** — read the English alone; check idiom, grammar, register, logic, and redundancy.
3. **Whole-book pass** — check cross-chapter terminology, headings, cross-references, and consistency of the appendices.
4. **Mechanical pass** — Markdown structure, heading levels, code-block languages, table columns, links, image references, and bare URLs.
5. **Terminology and proper-noun pass** — compare against `GLOSSARY.md` and `STYLE.md`; scan for leftover CJK characters.
6. **Final pass** — read the article end to end; check metadata (SUMMARY, mu-lu, changelog) and run `markdownlint`.

Review notes are kept in `.work/` during translation and are not committed.

## Tracking upstream changes

`tools/ask-sync` (Rust, `unsafe_code = "forbid"`) compares the Chinese source with `.github/translation-manifest.json`. The manifest records, for every translated file, the SHA-256 of the source file it was translated from.

```sh
# Compare a checkout of the Chinese source with the manifest.
cargo run --release --manifest-path tools/ask-sync/Cargo.toml -- status \
  --source ../FreeBSD-Ask --target . --manifest .github/translation-manifest.json

# Include a report of lines that still contain CJK characters.
cargo run --release --manifest-path tools/ask-sync/Cargo.toml -- status \
  --source ../FreeBSD-Ask --target . --manifest .github/translation-manifest.json --cjk

# Verify that the manifest and the working tree agree.
cargo run --release --manifest-path tools/ask-sync/Cargo.toml -- check \
  --source ../FreeBSD-Ask --target . --manifest .github/translation-manifest.json

# Refresh the manifest after translating the affected files.
cargo run --release --manifest-path tools/ask-sync/Cargo.toml -- manifest \
  --source ../FreeBSD-Ask --target . --manifest .github/translation-manifest.json
```

`status` reports:

- `changed` — translated files whose Chinese source changed;
- `added` — source files with no manifest entry (not translated yet, or new upstream files);
- `removed` — manifest entries whose source file no longer exists;
- `missing_targets` — manifest entries whose English file is missing;
- `untracked_targets` — English files the manifest does not know about.

The workflow `.github/workflows/translation-sync.yml` runs this comparison on a schedule and on manual dispatch. When differences are found it creates or updates a GitHub issue listing the affected files.

## Updating the translation

1. Check out the latest Chinese source, then run `ask-sync status`.
2. For every changed or new source file, retranslate the English article and run the six-pass review.
3. For removed source files, remove the English article and update `SUMMARY.md` and `mu-lu.md`.
4. Run `ask-sync manifest` to record the new source hashes and commit.
5. Run `markdownlint-cli2` and the link and image checks before pushing.

## Automated checks

| Workflow | Trigger | Behavior |
| -------- | ------- | -------- |
| `translation-sync.yml` | daily schedule and manual | Compare the Chinese source with the manifest; open or update an issue when it changes |
| `codeql.yml` | push, pull request, weekly schedule, manual | Run CodeQL analysis for Actions and Python |
| `markdown-lint2.yml` | manual | Run markdownlint; open a pull request with fixes when changes are produced |
| `AutoCorrect.yml` | manual | Fix spacing around CJK text; open a pull request |
| `md-padding.yml` | manual | Add spaces between CJK and Latin characters; open a pull request |
| `links.yml` | monthly and manual | Check links with lychee; open or update an issue on failure |
| `link-arch.yml` | manual | Archive external links and open a pull request |
| `file-name-check.yml` | push | Verify that every `SUMMARY.md` entry exists |
| `check-images.yml` | push to `.gitbook/assets` or Markdown, manual | Compare image references with the files present |
| `mulu.yml` | push to `SUMMARY.md` | Regenerate `mu-lu.md` from `SUMMARY.md` |
| `sync-headers.yml` | push | Keep each article's first heading in sync with `SUMMARY.md` |
| `create-pdf.yml` | weekly and manual | Build and publish the PDF and EPUB |
| `Auto-Assign.yml` | issue and pull request events | Assign issues and pull requests to the maintainer |
