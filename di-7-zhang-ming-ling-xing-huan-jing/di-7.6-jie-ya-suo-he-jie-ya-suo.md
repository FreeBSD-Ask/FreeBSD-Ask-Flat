# 7.6 Compression and Decompression

Compression and decompression tools are fundamental tools in computer file management. Data compression exploits the statistical redundancy of information and reduces the storage space needed for data representation through encoding algorithms. According to whether information loss is allowed, compression algorithms fall into two categories: lossless compression and lossy compression. All the tools involved in this section use lossless compression algorithms, that is, the data after decompression is completely identical to the original data.

Common lossless compression algorithms and their characteristics are as follows:

| Algorithm | Format used | Technical basis | Characteristics |
| --------- | ----------- | --------------- | --------------- |
| DEFLATE | zip/gzip | LZ77 + Huffman coding | Classic and general-purpose |
| LZMA/LZMA2 | xz | LZMA chained compression | High compression ratio |
| LZ4 | lz4 | Byte-level LZ77 | Extremely high speed |
| Zstandard | zstd | Finite-state entropy + LZ77 | Balances speed and compression ratio |
| bzip2 | bz2 | Burrows-Wheeler transform + Huffman | Relatively high compression ratio, slower speed |

## zip

The zip format is an implementation of the PKZIP archive format; its specification is maintained by PKWARE (APPNOTE.TXT), and the Info-ZIP project provides the open-source zip/unzip tool implementation. zip is a compression and file-packaging tool, compatible with PKZIP (Phil Katz's ZIP for MSDOS system); version 3.0 is compatible with PKZIP 2.04 and supports the Zip64 extension (allowing archives and files to exceed the 2 GB limit). zip uses deflation as its default compression method, can also store uncompressed files, and automatically chooses the better method for each file.

The zip format is the most common format on Windows, but its support for Unicode filenames is limited (depending on the zip tool version and the compression settings). When exchanging files across platforms, the tar.xz or tar.zst format is recommended.

> **Tip**
>
> It is normal for garbled text to appear when using zip to compress Chinese or non-English characters. Because of the different encoding, when zip 3.0 is compiled on a Unicode-supporting platform, it additionally stores a UTF-8 translation of the path to improve cross-platform filename compatibility. When decompressing, you can use the `unzip -O` option to specify the filename encoding (such as `unzip -O GBK`), or use convmv to batch-convert garbled filenames that have already been decompressed.

### Installing zip

- With pkg

```sh
# pkg install zip
```

- With Ports

```sh
# cd /usr/ports/archivers/zip/
# make install clean
```

### Compressing with zip

```sh
$ zip test.zip test # compress into a zip file
```

### Decompressing with zip

When decompressing a zip file, you need the `unzip` tool (the `bsdunzip` built into the FreeBSD base system is based on libarchive and has limited functionality; for the full features, install the Info-ZIP version with `pkg install unzip`).

```sh
$ unzip test.zip # decompress the zip file to the current path
$ unzip test.zip -d /home/ykla/test # decompress to the specified path; -d means directory
```

unzip's `-d` option is followed by a directory name; the name may be separated by a space (such as `-d /path`) or attached directly (such as `-d/path`).

## tar

The base system has `tar`, so no installation is needed.

tar is the abbreviation of “tape archive,” originally used for file storage on magnetic tape. FreeBSD's tar implementation is based on the libarchive library (that is, bsdtar), replacing the GNU tar in earlier versions. This implementation can extract files from tar, pax, cpio, zip, jar, ar, xar, rar (including the RAR2, RAR3, and most RAR5 formats, read-only, limited by the proprietary format), rpm, 7-zip, and ISO 9660 optical-disc images, and can create archives in tar, pax, cpio, ar, zip, 7-zip, and shar formats.

GNU tar supports automatic recognition of multiple compression formats; bsdtar likewise automatically detects the compression format when decompressing (there is no need to manually specify options such as `-z`, `-j`, `-J`), and supports extracting from multiple formats such as tar, pax, cpio, and zip, while GNU tar supports only tar-related formats.

> **Thinking Question**
>
>> An archive is a collection of files with a compression ratio of `0`, that is, multiple files or directories are packaged into a single file for storage. Using `tar` alone only packages without compressing. The essence of compression is to reduce the storage space a file occupies through an algorithm, not for the directory itself. Therefore, common compression software usually first archives a directory into a file, then compresses it.
>
> ![Archiving and Compression](../.gitbook/assets/mermaid-tar.png)
>
> How do you understand the relationship between archiving and compression?

### Compressing with tar

```sh
$ tar -cvf test.tar test # package into a tar format file. -c is Create, create
$ tar -zcvf test.tar.gz test # compress into a gzip format file. -z is gzip
$ tar -jcvf test.tar.bz2 test # compress into a bzip2 format file. The parameter -j is bzip2, note the case
$ tar -Jcvf test.tar.xz test # compress into an xz format file. The parameter -J is xz, note the case
$ tar --zstd -cvf test.tar.zst test # compress into a zstd format file
```

### Decompressing with tar

```sh
$ tar -xvf test.tar.other-compression # decompress a tar format file, supporting formats such as test.tar.bz2, test.tar.gz, test.tar.xz, test.tar.zst
$ tar -xvf test.tar -C /home/ykla/mytest # decompress test.tar to the specified path
```

Option descriptions:

| Option | Meaning |
| ------ | ------- |
| `x` | Extract, decompress |
| `v` | verbose, output detailed information mode |
| `f` | file, specify the file |
| `C` | cd, specify the path |

## xz

The base system has `xz` and `unxz`, so no installation is needed. The xz format offers one of the highest compression ratios currently available and is especially suitable for archiving large files.

### Compressing with `xz`

After compression, the original file is deleted by default; it is recommended to add the `-k` option to keep the original file.

```sh
$ xz -k test.txt
```

Compress and delete the original file:

```sh
$ xz test.pdf
```

### Decompressing with `unxz`

unxz is actually a hard link of xz; using `xz -d` or directly `unxz` has the same effect.

```sh
$ unxz -k test.tar.xz  # decompress and keep the original file; the parameter -k is keep (retain), same below
$ unxz test.tar.xz     # decompress and delete the original file
```

## 7z

The 7z format has a very high compression ratio and is especially suitable for archiving large files.

In the FreeBSD operating system, the 7z command can be used by installing the `archivers/7-zip` package.

### Installing 7-zip

- With pkg:

```sh
# pkg install 7-zip
```

- Through Ports:

```sh
# cd /usr/ports/archivers/7-zip/
# make install clean
```

### Compressing with 7z

```sh
$ 7z a test.7z test # compress the test file into a 7z file.
```

`a` means add, adding the file to be compressed into test.7z.

### Decompressing with 7z

```sh
$ 7z x test.7z # decompress the 7z file
$ 7z x test.7z -o/home/ykla/Downloads/test # decompress test.7z to the specified path
```

`-o` means Output, specifying the output path.

> **Warning**
>
> In `-o/home/ykla/Downloads/test`, there **must be no space** between `-o` and the path; this is not a typo, but the way the 7z command is designed. PRs to improve it are welcome.

## rar

rar is one of the most popular formats on Windows, but has a lower usage rate in the Unix world; rar has good recovery records and volume-splitting features and is suitable for transferring large files.

The rar format is proprietary and is not built into the base system.

### Installing rar

- Install with pkg:

```sh
# pkg install rar unrar
```

- Through Ports:

```sh
# cd /usr/ports/archivers/rar/ && make install clean
# cd /usr/ports/archivers/unrar/ && make install clean
```

### Compressing with rar

```sh
$ rar a archive.rar test
```

`a` means add (adding), adding the file to `archive.rar`.

### Decompressing with rar

```sh
$ unrar x archive.rar # decompress to the current path. The command x is Extract, decompress
$ unrar x archive.rar /home/ykla/Desktop/test/ # decompress to the specified directory
```

## zstd

zstd is a fast compression algorithm developed by Meta (formerly Facebook), balancing compression speed and compression ratio, and is the preferred compression format for modern systems.

zstd is also a compression tool built into the base system; zstd supports multiple preset levels, from the fastest (`-1`) to extreme compression (`--ultra -22`).

### Compressing with zstd

- Compress a single file with zstd

```sh
$ zstd test.pdf
```

- Compress a folder with zstd.

zstd does not directly support compressing folders (see: GitHub. How can I compress a directory?[EB/OL]. [2026-03-26]. <https://github.com/facebook/zstd/issues/1526>). This Issue discusses the technical reasons and alternatives for zstd not supporting direct directory compression, so the folder must first be packaged into a tar file.

> **Thinking Question**
>
> Why does zstd not support compressing folders? What are the possibilities?

```sh
$ tar -cf test.tar /home/ykla/test/ # first package into tar. The parameter -f is file (file)
```

Compress `test.tar` into `test.tar.zst`

```sh
$ zstd -o test.tar.zst test.tar # the parameter -o represents file, used to specify the output file
```

In addition, you can directly use tar's `--zstd` option to complete packaging and compression in one step:

```sh
$ tar --zstd -cvf output file -C starting directory relative path
```

Example:

```sh
$ tar --zstd -cvf test.tar.zst -C /home/ykla/ test # package and compress into the zstd format
a test
```

View the result:

```sh
$ ls -al
drwxr-xr-x  2 ykla ykla     2 Apr 16 11:53 test
-rw-r--r--  1 ykla ykla    98 Apr 16 11:58 test.tar.zst
```

The file-structure diagram:

```sh
Current working directory (where the command is executed, such as ~)
│
├── test.tar.zst   ← output file (always generated in the "current directory")
│
└── (the -C option switches the directory before adding subsequent files)
     ↓
     Switch to: /home/ykla/
                │
                └── test   ← the object being packaged
```

### Decompressing with zstd

#### Decompress to the current path

```sh
$ zstd -d test.tar.zst
```

> **Tip**
>
> What is decompressed this way is `test.tar`, which still needs to be decompressed once more with `tar`.

#### Decompress to the specified path

```sh
$ zstd -d test.tar.zst -o /home/ykla/mytest # the parameter -d means decompress (decompression)
```

> **Tip**
>
> Same as above, what is decompressed is `test.tar`, which still needs to be decompressed once more with `tar`.

## Exercises

1. Use tools such as zip, tar, xz, 7z, rar, and zstd to respectively compress and decompress files containing Chinese filenames, compare how each tool handles UTF-8 encoding, and analyze the design differences of different compression formats in internationalization support.
2. Use different compression algorithms (gzip, bzip2, xz, zstd) to compress the same set of files, compare the compression ratio, compression time, and decompression time, and analyze the trade-off strategies of each algorithm between compression efficiency and computational performance.
3. Look up the clauses about filename encoding in the zip format specification, analyze the root cause of the garbled-Chinese-filename problem, and evaluate the applicable scope of existing patch solutions.
