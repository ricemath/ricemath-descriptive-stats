# Methods: batch kernel

## batch_kernel

Returns the name of the batch kernel that the library uses at run time, as a static text. It reads a switch
set by `force_scalar_kernel` and the features of the build. No equation; a definition of a helper.

## force_scalar_kernel

Sets (`on = true`) or clears the switch that makes the batch functions use the scalar kernel, so that tests
can compare the scalar kernel with a wide one. It changes no result value. No equation; a definition of a
helper.
