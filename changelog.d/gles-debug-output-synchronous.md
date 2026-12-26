+++
category = "bug-fixes"
area = "gles"
+++

Fixed a crash when a GL context with `InstanceFlags::VALIDATION` is dropped while a thread of the driver still reports a debug message.
