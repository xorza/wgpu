+++
category = "bug-fixes"
area = "gles"
+++

No longer report `DownlevelFlags::VERTEX_STORAGE` and `Features::VERTEX_WRITABLE_STORAGE` where the driver allows no storage buffers in vertex shaders, such as on the Raspberry Pi 5 and older AMD GPUs. Creating a pipeline that used one failed with "Too many vertex shader storage blocks".
