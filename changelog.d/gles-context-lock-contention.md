+++
category = "bug-fixes"
area = "gles"
+++

Fixed a panic with "Could not lock adapter context. This is most-likely a deadlock." when another thread kept the GL context busy for more than 6 seconds, or for 1 second on Windows. wgpu now waits for the context, and panics only when a thread locks it twice.
