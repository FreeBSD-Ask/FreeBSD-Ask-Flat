# 3.2 An Overview of BSD Licenses

The BSD licenses are an important category of free-software licenses, and their terms are relatively permissive. This section lists the main BSD licenses, including those approved by the OSI (Open Source Initiative), as well as the historically significant but OSI-unapproved BSD-4-Clause. For more information on BSD licenses, see the OSI.

All the BSD licenses listed below are non-copyleft licenses; that is, they do not require that modified derivatives continue to be released as free software.

The number of clauses in a BSD license indicates the complexity of the additional obligations and restrictions it imposes. 0BSD has the fewest restrictions, and BSD-4-Clause the most.

```sh
Increasing restrictiveness of the BSD licenses

0BSD (Zero-Clause)
  │  No restrictions at all
  ↓
BSD-1-Clause (One-Clause)
  │  + copyright notice
  ↓
BSD-2-Clause (Two-Clause, FreeBSD's preferred choice)
  │  + notice for binary redistribution
  ↓
BSD-3-Clause (Three-Clause)
  │  + endorsement restriction
  ↓
BSD-4-Clause (Four-Clause, original, not approved by the OSI)
     + advertising clause
```

## The BSD Zero-Clause License (Zero-Clause BSD, 0BSD)

The BSD Zero-Clause License is the least restrictive of the BSD license family. Although it is named “BSD,” it does not actually originate from the traditional BSD family.

This license is a variant of the ISC license. The ISC license derives from the Internet Software Consortium (later renamed the Internet Systems Consortium) and is a simple permissive license; 0BSD is close to a public-domain license.

The full text follows:

```text
Zero-Clause BSD
=============

Permission to use, copy, modify, and/or distribute this software for
any purpose with or without fee is hereby granted.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL
WARRANTIES WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES
OF MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE
FOR ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY
DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN
AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT
OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.
```

Unofficial translation:

```text
Zero-Clause BSD

Permission is hereby granted to any person obtaining a copy of this software
to use, copy, modify, and/or distribute this software for any purpose, with
or without fee.

This software is provided "as is", and the author disclaims all warranties
with respect to this software, including all implied warranties of
merchantability and fitness. In no event shall the author be liable for any
special, direct, indirect, or consequential damages, or any damages
whatsoever, arising from loss of use, data, or profits, whether in an action
of contract, negligence, or other tortious action, arising out of or in
connection with the use or performance of this software.
```

## The 1-Clause BSD License (The 1-Clause BSD License, BSD-1-Clause)

The 1-Clause BSD License adds a copyright-notice requirement on top of the zero-clause license.

The full text follows:

```text
Copyright (c) [Year]
[Organization name] [All rights reserved].

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

Redistributions of source code must retain the above copyright notice, this
list of conditions and the following disclaimer.

THIS SOFTWARE IS PROVIDED BY [Name of Organization] "AS IS" AND ANY EXPRESS
OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES
OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO
EVENT SHALL [Name OF Organization] BE LIABLE FOR ANY DIRECT, INDIRECT,
INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR
PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF
LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING
NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE,
EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

Unofficial translation:

```text
1-Clause BSD License

Copyright (c) [year]
[Organization name] All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following condition is met:

Redistributions of source code must retain the above copyright notice, this
list of conditions and the following disclaimer.

This software is provided by [name of organization] "as is", without any
express or implied warranties, including, but not limited to, the implied
warranties of merchantability and fitness for a particular purpose. In no
event shall [name of organization] be liable for any direct, indirect,
incidental, special, exemplary, or consequential damages (including, but not
limited to, procurement of substitute goods or services; loss of use, data, or
profits; or business interruption) however caused and on any theory of
liability, whether in contract, strict liability, or tort (including
negligence or otherwise) arising in any way out of the use of this software,
even if advised of the possibility of such damage.
```

## The 2-Clause BSD License (The 2-Clause BSD License, BSD-2-Clause)

The 2-Clause BSD License is widely used; it is the FreeBSD license, also known as the Simplified BSD License, and is the license the FreeBSD project prefers. It removed the advertising and endorsement clauses of the original BSD license (BSD-4-Clause), and only requires that source and binary redistributions retain the copyright notice, the list of conditions, and the disclaimer. The advertising clause originally required that all advertising material mentioning the software's features or use acknowledge the use of software developed by the original author; because it was impractical to use, it has been removed.

The full text follows:

```text
Copyright <year> <owner>

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this
   list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright notice,
   this list of conditions and the following disclaimer in the documentation
   and/or other materials provided with the distribution.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER OR CONTRIBUTORS BE LIABLE
FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY,
OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

Unofficial translation:

```text
2-Clause BSD License

Copyright <year> <owner>

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this
   list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright notice,
   this list of conditions and the following disclaimer in the documentation
   and/or other materials provided with the distribution.

This software is provided by the copyright holders and contributors "as is",
without any express or implied warranties, including, but not limited to, the
implied warranties of merchantability and fitness for a particular purpose. In
no event shall the copyright holders or contributors be liable for any direct,
indirect, incidental, special, exemplary, or consequential damages
(including, but not limited to, procurement of substitute goods or services;
loss of use, data, or profits; or business interruption) however caused and on
any theory of liability, whether in contract, strict liability, or tort
(including negligence or otherwise) arising in any way out of the use of this
software, even if advised of the possibility of such damage.
```

## The 3-Clause BSD License (The 3-Clause BSD License, BSD-3-Clause)

The 3-Clause BSD License adds a restriction on using the author's name to promote derived products on top of the two-clause version. The 3-Clause BSD License is also known as the New BSD License or the Modified BSD License. This license removed the advertising clause of the original BSD license (that is, BSD-4-Clause) and additionally restricts the use of the author's name to promote derived products.

The full text follows:

```text
Copyright <year> <owner>

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this
   list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright notice,
   this list of conditions and the following disclaimer in the documentation
   and/or other materials provided with the distribution.

3. Neither the name of the copyright holder nor the names of its contributors
   may be used to endorse or promote products derived from this software without
   specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE
FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY,
OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

Unofficial translation:

```text
3-Clause BSD License

Copyright <year> <owner>

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this
   list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright notice,
   this list of conditions and the following disclaimer in the documentation
   and/or other materials provided with the distribution.

3. Neither the name of the copyright holder nor the names of its contributors
   may be used to endorse or promote products derived from this software
   without specific prior written permission.

This software is provided by the copyright holders and contributors "as is",
without any express or implied warranties, including, but not limited to, the
implied warranties of merchantability and fitness for a particular purpose. In
no event shall the copyright holders or contributors be liable for any direct,
indirect, incidental, special, exemplary, or consequential damages
(including, but not limited to, procurement of substitute goods or services;
loss of use, data, or profits; or business interruption) however caused and on
any theory of liability, whether in contract, strict liability, or tort
(including negligence or otherwise) arising in any way out of the use of this
software, even if advised of the possibility of such damage.
```

## The 4-Clause BSD License (BSD 4-Clause "Original" or "Old" License, BSD-4-Clause)

The 4-Clause BSD License is the original version of the BSD licenses and carries more restrictions. The 4-Clause BSD License is the original BSD license and is currently not approved by the OSI. This license carries an advertising clause, requiring that all advertising material mentioning the software's features or use acknowledge the use of the original author's product (see clause 3 below).

The full text follows:

```text
Copyright (c) <year> <owner>. All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this
   list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright notice,
   this list of conditions and the following disclaimer in the documentation
   and/or other materials provided with the distribution.

3. All advertising materials mentioning features or use of this software must
   display the following acknowledgement:
   This product includes software developed by the organization.

4. Neither the name of the copyright holder nor the names of its contributors
   may be used to endorse or promote products derived from this software without
   specific prior written permission.

THIS SOFTWARE IS PROVIDED BY COPYRIGHT HOLDER "AS IS" AND ANY EXPRESS OR IMPLIED
WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF
MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT
SHALL COPYRIGHT HOLDER BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL,
EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT
OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS
INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT,
STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY
OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

Unofficial translation:

```text
4-Clause BSD License

Copyright (c) <year> <owner>. All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this
   list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright notice,
   this list of conditions and the following disclaimer in the documentation
   and/or other materials provided with the distribution.

3. All advertising materials mentioning features or use of this software must
   display the following acknowledgement:
   This product includes software developed by the organization.

4. Neither the name of the copyright holder nor the names of its contributors
   may be used to endorse or promote products derived from this software
   without specific prior written permission.

This software is provided by the copyright holder "as is", without any express
or implied warranties, including, but not limited to, the implied warranties of
merchantability and fitness for a particular purpose. In no event shall the
copyright holder be liable for any direct, indirect, incidental, special,
exemplary, or consequential damages (including, but not limited to,
procurement of substitute goods or services; loss of use, data, or profits; or
business interruption) however caused and on any theory of liability, whether
in contract, strict liability, or tort (including negligence or otherwise)
arising in any way out of the use of this software, even if advised of the
possibility of such damage.
```

## References

- Open Source Initiative. OSI Approved Licenses[EB/OL]. [2026-04-17]. <https://opensource.org/licenses>. The OSI is the official certifying body for open-source-software licenses, providing the most authoritative license approval and classification information. For more BSD licenses, see <https://opensource.org/licenses?ls=BSD>.
- SPDX. SPDX License List[EB/OL]. [2026-03-25]. <https://spdx.org/licenses/>. SPDX provides a standardized list of license identifiers.
- FSF. The BSD License[EB/OL]. [2026-03-25]. <https://www.gnu.org/licenses/bsd.zh-cn.html>. For further discussion comparing the BSD licenses with the copyleft paradigm, see here.
