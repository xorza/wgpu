+++
category = "bug-fixes"
area = "gles"
+++

Fixed a crash in AMD's OpenGL driver when a process on Windows exits right after it drops an `Instance`, and a WGL thread that outlived its `Instance`.
