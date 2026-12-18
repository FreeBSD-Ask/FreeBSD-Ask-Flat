# 翻译风格指南（STYLE）

> 本文件为英文版翻译的强制风格基线。审校二环节（术语与专名校）以此为准。

## 1. 语言

- 美式英语（localization、license、behavior、analyze）。
- 标题、一级标题、章节标题用 Title Case。
- 句末只用半角标点；英文文本中夹入的中文引文保留原中文（书名、篇名、引文），首次出现时加英文译注。
- 中文与英文/数字之间保留一个半角空格（沿用源库 md-padding 习惯）。

## 2. 格式

- Markdown 基础语法；MD013 关闭，一段一行。
- 代码块标注语言（`sh`、`c`、`conf` 等）；命令块与示例输出分开。
- 裸 URL 写作 `<https://example.com>`。
- 强调用 `*italic*` 与 `**bold**`。
- 文件末尾单个换行，无连续空行，行尾无空格。
- 表格 MD060 compact + aligned_delimiter；CJK 字符按 2、ASCII 按 1 计算列宽。

## 3. 术语（详见 GLOSSARY.md）

- FreeBSD 专名保留英文原词：jail、ports、pkg、ZFS、OpenZFS、bhyve、Capsicum、DTrace、Netgraph、ipfw、pf、pfSense 等。
- 中文术语在英文文本中首次出现时给出英文对应：如 "Jail（监狱/容器）" 只用于必要处，正文以英文术语为主。
- 命令名、文件名、选项不加反引号当其为裸命令（如 `mv`、`cp`）；带选项/参数/路径时加反引号。
- root 提示符 `#`、普通用户 `$`，不用 sudo 代替（讲解 sudo 本身时除外）。
- 版本号一律写明：FreeBSD 15、KDE 6、X.Org、Wayland 等。

## 4. 文学性文本（前言、致读者、绪论、后记）

- 学术性意译：意义优先，保留原文修辞、论证节奏与长句结构。
- 不删减、不扩写；不「现代化」重写。
- 古典引文（如《晋书》《列子》、尼采、尼采、海德格尔等）译出并注明出处（书名、篇名、作者），必要时加译注。
- 中文成语、典故按语境意译，首次出现可加 `(Chinese idiom, literally "…")` 式译注。

## 5. 本地化与中国特有内容

- 忠实保留事实、链接、名称：QQ 群、微信群、CFC（Chinese FreeBSD Community）、境内镜像、人民币价格、中文资源链接。
- 首次出现时加简短译注，如 QQ group (a Chinese messaging platform)、WeChat (a Chinese messaging app)。
- 不改编、不删除、不替换为境外等价物。

## 6. 译注

- 必要处使用 `> **Note:**` 或括号内短注。
- 源文错误、过时内容不静默改写，用译注说明（"This section refers to an outdated practice; see …"）。
- 理论未实测内容保留原文警告标签，翻译为 `> **Warning:** The following content is theoretical and has not been practically tested. It is provided for reference only; if you can use it, please submit an issue so this tag can be removed.`

## 7. 语气

- 全书语气温和而坚定；面向零基础读者，不假定使用背景。
- 减少原文引用，改写并删除冗余。
- 章节标题在 SUMMARY.md 与 H1 中逐字一致。

## 8. 禁止

- 不使用 Gitee 等无法保证长期可访问的境内平台链接。
- 不臆造数据、版本、价格。
- 不改动代码、命令、配置的输出内容（仅翻译注释与说明文字）。
