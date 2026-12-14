package main;
use 5.020;
use strict;
use warnings;
use File::Find qw(find);
use File::Spec;
use FindBin      qw($Bin);
use Pod::Checker qw(podchecker);
require Test2::V0;
Test2::V0->import();

# Given distribution modules, when POD is parsed, then no syntax error is reported.
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !/[.]pm\z/xms;
            is( podchecker($File::Find::name), 0, "valid POD: $File::Find::name" );
        }
    },
    File::Spec->catdir( $Bin, '..', 'lib' )
);
done_testing();
1;
