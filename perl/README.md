# Math::RiceMath::HtConv

Calculate convection Nusselt numbers, friction factors, and geometry ratios.
The module calls the RiceMath C library through FFI::Platypus.
Each result has a value and a range flag.
Perl 5.20 or later is required.

Get a native C archive for your platform from:
https://github.com/ricemath/ricemath-ht-conv/releases

Install the Perl module after the owner publishes it to CPAN:

```sh
cpanm Math::RiceMath::HtConv
```

Set `RICEMATH_HTCONV_LIB` to the full path of the native library.
Use `.so` on Linux, `.dylib` on macOS, or `.dll` on Windows.
The loader also checks optional Alien::RiceMath, installed share directories,
optional FFI::CheckLib, system library paths, and a checkout release directory.
FFI::Platypus is the only required runtime dependency.

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(hausen_nusselt);

my $result = hausen_nusselt(1000, 1, 0.008);
printf "Nu = %.6f, range = %d\n", $result->{value}, $result->{out_of_range};
```

Read the full API guide at:
https://github.com/ricemath/ricemath-ht-conv/blob/HEAD/docs/perl.md

The license is MIT OR Apache-2.0. See LICENSE.
