# Methods: batch

## batch_kernel

**Definition.** It returns the name of the kernel that the batch functions use: `"scalar"`, `"avx2"` or `"neon"`. It calculates nothing. The kernel is chosen at compile time or by the platform; the name is a plain text.

Range and errors: none; it never fails.
