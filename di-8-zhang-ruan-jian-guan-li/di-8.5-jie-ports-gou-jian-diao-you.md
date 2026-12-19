# 8.5 Ports Build Tuning

## Multi-Threaded Compilation for FreeBSD Ports

To speed up compilation, you can configure multi-threaded compilation options to make use of multi-core processor performance.

Write the following into the **/etc/make.conf** file; if it does not exist, `touch` a new file.

```ini
FORCE_MAKE_JOBS=yes       # force-enable parallel compilation
MAKE_JOBS_NUMBER=4        # set the number of parallel compilation jobs to 4
```

On Linux (such as Gentoo), one generally uses `-jX` or `-j(X+1)` directly, where `X` is the number of cores.

`4` indicates the number of parallel compilation jobs of the processor (usually corresponding to the number of cores or threads).

You can use a command to view the number of CPU cores detected by the system:

```sh
# sysctl kern.smp.cpus
kern.smp.cpus: 16
```

Or view the number of CPU cores available to the system:

```sh
# sysctl hw.ncpu
hw.ncpu: 16
```

The output value can be used as the value of `MAKE_JOBS_NUMBER`.

Search for the Intel processor model plus `ARK` to jump to Intel's official website and check the number of threads.

- FreeBSD Project. SMP -- symmetric multiprocessing kernel subsystem[EB/OL]. [2026-03-25]. <https://man.freebsd.org/cgi/man.cgi?query=SMP&sektion=4>. Documentation of the SMP subsystem's sysctl variables such as kern.smp.cpus and hw.ncpu.

## Setting /tmp as a Memory File System

To improve the read/write speed of temporary files, you can mount the **/tmp** directory as the tmpfs memory file system.

Edit the **/etc/fstab** file and write the following line:

```ini
tmpfs /tmp tmpfs rw 0 0
```

Then `reboot` to restart.

### References

- FreeBSD Project. tmpfs -- in-memory file system[EB/OL]. [2026-03-25]. <https://man.freebsd.org/cgi/man.cgi?query=tmpfs&sektion=4>. The official technical specification of the tmpfs memory file system.

## Using the ccache Compilation Cache

ccache is a compilation-cache tool that speeds up repeated compilation.

> **Warning**
>
> Using ccache may cause compilation failures. It is effective only for repeated compilation; the first compilation is not only not faster but may even be slower. It is a means of trading space for time.

```sh
How ccache works

  First compilation (Cache Miss):
    source code ──► ccache ──► compiler ──► object file
                  │
                  └──► stored in cache

  Repeated compilation (Cache Hit):
    source code ──► ccache ──► output the object file directly
                  │
                  └──► cache hit (skip compilation)
```

ccache3 is a commonly used version.

### Installing ccache3

Install with pkg:

```sh
# pkg install ccache
```

- Install with Ports:

```sh
# cd /usr/ports/devel/ccache/
# make install clean
```

After installation, you can view the symbolic links created by ccache:

```sh
# ls -al /usr/local/libexec/ccache
total 56
drwxr-xr-x   3 root wheel 15 Sep 20 02:02 .
drwxr-xr-x  18 root wheel 49 Sep 20 01:39 ..
lrwxr-xr-x   1 root wheel 21 Sep 20 00:29 CC -> /usr/local/bin/ccache
lrwxr-xr-x   1 root wheel 21 Sep 20 00:29 c++ -> /usr/local/bin/ccache
lrwxr-xr-x   1 root wheel 21 Sep 20 00:29 cc -> /usr/local/bin/ccache
lrwxr-xr-x   1 root wheel 21 Sep 20 00:29 clang -> /usr/local/bin/ccache
lrwxr-xr-x   1 root wheel 21 Sep 20 00:29 clang++ -> /usr/local/bin/ccache
lrwxr-xr-x   1 root wheel 21 Sep 20 00:29 clang++15 -> /usr/local/bin/ccache
lrwxr-xr-x   1 root wheel 21 Sep 20 02:02 clang++18 -> /usr/local/bin/ccache
lrwxr-xr-x   1 root wheel 21 Sep 20 00:29 clang15 -> /usr/local/bin/ccache
lrwxr-xr-x   1 root wheel 21 Sep 20 02:02 clang18 -> /usr/local/bin/ccache
lrwxr-xr-x   1 root wheel 21 Sep 20 00:29 cpp13 -> /usr/local/bin/ccache
lrwxr-xr-x   1 root wheel 21 Sep 20 00:29 g++13 -> /usr/local/bin/ccache
lrwxr-xr-x   1 root wheel 21 Sep 20 00:29 gcc13 -> /usr/local/bin/ccache
drwxr-xr-x   2 root wheel 15 Sep 20 02:02 world
```

#### Configuring ccache3

Configure ccache to enable the compilation cache:

- Modify the **/etc/make.conf** file and add the following line to enable ccache compilation acceleration:

```ini
WITH_CCACHE_BUILD=yes
```

To avoid the cache occupying too much disk space, it is recommended to set an upper limit on the cache size.

- Set the ccache compilation cache to a maximum of 10 GB:

```sh
# ccache -M 10G
Set cache size limit to 10.0 GB
root@ykla:/usr/ports/www/chromium # ccache -s
cache directory                     /root/.ccache
primary config                      /root/.ccache/ccache.conf
secondary config      (readonly)    /usr/local/etc/ccache.conf
cache hit (direct)                     0
cache hit (preprocessed)               0
cache miss                             0
cache hit rate                      0.00 %
cleanups performed                     0
files in cache                         0
cache size                           0.0 kB
max cache size                      10.0 GB
```

After using it for a while, you can view ccache's statistics to understand the cache hit situation.

- Display ccache statistics after compiling Ports for a while:

```sh
# ccache -s
cache directory                     /root/.ccache
primary config                      /root/.ccache/ccache.conf
secondary config      (readonly)    /usr/local/etc/ccache.conf
stats updated                       Fri Sep 20 02:05:35 2024
cache hit (direct)                    20
cache hit (preprocessed)              17
cache miss                           918
cache hit rate                      3.87 %
called for link                      121
called for preprocessing              26
compile failed                       115
preprocessor error                    66
bad compiler arguments                15
autoconf compile/link                523
no input file                         71
cleanups performed                     0
files in cache                      2305
cache size                           0.0 kB
max cache size                      10.0 GB
```

### Installing ccache4

ccache4 is a newer major version of ccache; the installation and configuration method is the same as ccache3, only the package name differs.

Install with pkg:

```sh
# pkg install ccache4
```

Or install with Ports:

```sh
# cd /usr/ports/devel/ccache4/
# make install clean
```

#### Configuring ccache4

The symbolic links and the **/etc/make.conf** configuration are the same as ccache3 and are not repeated. ccache4's output format differs slightly:

- Set the compilation cache to a maximum of 20 GB:

```sh
# ccache -M 20G
Set cache size limit to 20.0 GB
```

- After compiling Ports for a while, view the compilation cache:

```sh
# ccache -s
Cacheable calls:   558 /  579 (96.37%)
  Hits:            110 /  558 (19.71%)
    Direct:        110 /  110 (100.0%)
    Preprocessed:    0 /  110 ( 0.00%)
  Misses:          448 /  558 (80.29%)
Uncacheable calls:  21 /  579 ( 3.63%)
Local storage:
  Cache size (GB): 0.0 / 20.0 ( 0.11%)
  Hits:            110 /  558 (19.71%)
  Misses:          448 /  558 (80.29%)
```

Display ccache4's current configuration parameters:

```sh
# ccache -p
(default) absolute_paths_in_stderr = false
(default) base_dir =
(default) cache_dir = /root/.cache/ccache
……(part omitted)……
```

### References

For more detailed information on ccache and how to use it, see the following materials.

- FreeBSD Project. ccache-howto-freebsd.txt.in[EB/OL]. [2026-03-25]. <https://github.com/freebsd/freebsd-ports/blob/main/devel/ccache/files/ccache-howto-freebsd.txt.in>. The ccache configuration guide in FreeBSD Ports, explaining how to enable cache acceleration during compilation.
- FreeBSD Project. ccache - a fast C/C++ compiler cache[EB/OL]. [2026-03-25]. <https://man.freebsd.org/cgi/man.cgi?query=ccache&sektion=1&n=1>.

## Multi-Threaded Downloading

To speed up downloading the Ports source code, you can use multi-threaded download tools.

### axel

axel is a lightweight multi-threaded download tool that can significantly increase download speed.

Install with pkg:

```sh
# pkg install axel
```

Or install with Ports:

```sh
# cd /usr/ports/ftp/axel/
# make install clean
```

After installation, configure the Ports framework to use axel as the download tool.

Create or edit the **/etc/make.conf** file and write the following lines:

```ini
FETCH_CMD=axel                # set axel as the download tool
FETCH_BEFORE_ARGS=-n 10 -a    # set axel's pre-download arguments: use 10 threads and show the alternative progress bar
FETCH_AFTER_ARGS=              # the command argument to execute after download is empty
DISABLE_SIZE=yes               # disable the file-size check
```

### wget2

Install with Ports:

```sh
# cd /usr/ports/www/wget2/ && make install clean
```

Create or edit the **/etc/make.conf** file and write the following lines:

```ini
FETCH_CMD=wget2               # set wget2 as the download tool
FETCH_BEFORE_ARGS=-c -t 3 --max-threads=16 # set wget2's pre-download arguments
FETCH_AFTER_ARGS=             # the command argument to execute after download is empty
DISABLE_SIZE=yes              # disable the file-size check
```

wget2 parameter description:

- `-c` resume an interrupted download
- `-t 3` retry 3 times
- `--max-threads=16` set the maximum number of concurrent download threads to 16; the default is 5

> **Tip**
>
> Many servers do not support simultaneous downloads with many threads. This places a large load on the server and may also trigger countermeasures such as blacklisting the downloading IP.

### References

- FreeBSD Project. ports -- contributed applications[EB/OL]. [2026-03-25]. <https://man.freebsd.org/cgi/man.cgi?query=ports&sektion=7>. The official documentation of the Ports framework, including descriptions of parameters such as FETCH_CMD and BATCH.
