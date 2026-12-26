+++
category = "bug-fixes"
area = "gles"
+++

A GPU reset on OpenGL and a lost WebGL context are now reported as a lost device. Before, Mesa aborted the process, Windows kept failing without an error, and WebGL could panic.
