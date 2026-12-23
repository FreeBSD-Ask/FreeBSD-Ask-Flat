# Translation Style Guide (STYLE)

> This file is the mandatory style baseline for the English translation. The second review stage (terminology and proper nouns) is judged against it.

## 1. Language

- American English (localization, license, behavior, analyze).
- Use Title Case for headings, H1s, and section titles.
- Use half-width punctuation at the end of sentences; Chinese quotations embedded in English text keep their original Chinese (book titles, article titles, quotations), with an English gloss or note on first occurrence.
- Keep one half-width space between Chinese and Latin letters or digits (following the source repository's md-padding convention).

## 2. Formatting

- Basic Markdown syntax; MD013 is off, one paragraph per line.
- Annotate code blocks with a language (`sh`, `c`, `conf`, etc.); keep command blocks separate from example output.
- Write bare URLs as `<https://example.com>`.
- Use `*italic*` and `**bold**` for emphasis.
- A single newline at the end of the file, no consecutive blank lines, no trailing spaces.
- Tables use MD060 compact + aligned_delimiter; compute column widths with CJK characters as 2 and ASCII as 1.

## 3. Terminology (see GLOSSARY.md for details)

- Keep FreeBSD proper names in their original English form: jail, ports, pkg, ZFS, OpenZFS, bhyve, Capsicum, DTrace, Netgraph, ipfw, pf, pfSense, and so on.
- When a Chinese term first appears in English text, give its English equivalent: for example "Jail（监狱/容器）" is used only where necessary; the body text relies mainly on English terms.
- Do not put command names, file names, or options in backticks when they are bare commands (such as `mv`, `cp`); use backticks when they carry options, parameters, or paths.
- The root prompt is `#` and the ordinary user prompt is `$`; do not substitute sudo, except when explaining sudo itself.
- Always state version numbers: FreeBSD 15, KDE 6, X.Org, Wayland, and so on.
- Fixed spellings: `Internet` (capital I), `Wi-Fi` (the Wi-Fi Alliance trademark, never `WiFi`), `boot loader` (two words; FreeBSD manual pages use it, and `bootloader` is kept only in command-line options and file names such as `--bootloader-id` and `bootloader.bin`), `PkgBase` (the base-system packaging project; `pkgbase` is kept only in paths and key names such as `pkgbase-15`), `email` (no hyphen), `Fast File System` for FFS, and `real-time` for the adjective except where the FreeBSD manual page itself spells it `realtime`, as in the `mac_priority(4)` policy name and its `realtime` group.

## 4. Literary Texts (prefaces, To the Reader, introduction, afterword)

- Academic paraphrase: meaning first, preserving the original rhetoric, argumentative rhythm, and long-sentence structure.
- Do not cut or expand; do not rewrite to “modernize.”
- Translate classical quotations (such as the *Book of Jin*, the *Liezi*, Nietzsche, Heidegger, and so on) and cite the source (book, chapter, author), adding a translator's note where necessary.
- Render Chinese idioms and allusions according to context; on first occurrence a note of the form `(Chinese idiom, literally "…")` may be added.

## 5. Localization and China-Specific Content

- Faithfully keep facts, links, and names: QQ groups, WeChat groups, CFC (Chinese FreeBSD Community), domestic mirrors, prices in renminbi, and Chinese resource links.
- Add a brief translator's note on first occurrence, such as QQ group (a Chinese messaging platform), WeChat (a Chinese messaging app).
- Do not adapt, delete, or replace them with foreign equivalents.

## 6. Translator's Notes

- Use `> **Note:**` or a short parenthetical note where necessary.
- Do not silently rewrite source errors or outdated content; explain them in a note ("This section refers to an outdated practice; see …").
- Keep the original warning tag for theoretical, untested content, translated as `> **Warning:** The following content is theoretical and has not been practically tested. It is provided for reference only; if you can use it, please submit an issue so this tag can be removed.`

## 7. Tone

- The tone of the whole book is gentle but firm; it targets readers with no background and assumes none.
- Reduce quotations from the source, rewrite them, and delete redundancy.
- Chapter titles must match word for word in SUMMARY.md and the H1.

## 8. Prohibited

- Do not use links to domestic platforms that cannot guarantee long-term access, such as Gitee.
- Do not invent data, versions, or prices.
- Do not change the output of code, commands, or configurations (translate only comments and explanatory text).
