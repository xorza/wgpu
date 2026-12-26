+++
category = "bug-fixes"
area = "gles"
+++

A failed swap on OpenGL is now reported by the next `get_current_texture` as a lost surface. Before, EGL dropped the error and WGL raised a validation error.
