package main;

use 5.020;
use strict;
use warnings;

use Carp       qw(croak);
use File::Find qw(find);
use File::Spec;
use version                ();
use FindBin                qw($Bin);
use Math::RiceMath::HtConv ();

require Test2::V0;
Test2::V0->import();

my $dist          = File::Spec->catdir( $Bin, '..' );
my $manifest_path = File::Spec->catfile( $dist, 'MANIFEST' );
open my $manifest_fh, '<', $manifest_path or croak "Cannot open $manifest_path: $!";
my @manifest = <$manifest_fh>;
chomp @manifest;
@manifest = map  { ( split /\s+/xms, $_ )[0] } @manifest;
@manifest = grep { !/\A(?:MY)?META[.](?:yml|json)\z/xms } @manifest;
close $manifest_fh or croak "Cannot close $manifest_path: $!";

my @files;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            my $relative = join q{/},
                File::Spec->splitdir( File::Spec->abs2rel( $File::Find::name, $dist ) );
            return if $relative =~ m{\Ablib/}xms;
            return if $relative =~ /\A(?:Makefile|pm_to_blib)\z/xms;
            return if $relative =~ /\A(?:MY)?META[.](?:yml|json)\z/xms;
            push @files, $relative;
        },
    },
    $dist
);
is( [ sort @manifest ], [ sort @files ], 'MANIFEST lists every distribution file exactly once' );
for my $file (@manifest) {
    ok( -f File::Spec->catfile( $dist, $file ), "MANIFEST entry exists: $file" );
}

my $cargo_path = File::Spec->catfile( $dist, '..', 'Cargo.toml' );
if ( -f $cargo_path ) {
    open my $cargo_fh, '<', $cargo_path or croak "Cannot open $cargo_path: $!";
    my $version;
    while ( my $line = <$cargo_fh> ) {
        if ( $line =~ /\A version \s* = \s* " ([^"]+) " /xms ) {
            $version = $1;
            last;
        }
    }
    close $cargo_fh or croak "Cannot close $cargo_path: $!";
    ok( defined $version, 'Cargo.toml declares a version' );
    my $perl_version = $Math::RiceMath::HtConv::VERSION;
    $perl_version =~ s/\Av//xms;
    is( $perl_version, $version, 'Perl version matches Cargo.toml' );
}
ok( version::is_strict($Math::RiceMath::HtConv::VERSION), 'strict CPAN version' );
ok( Math::RiceMath::HtConv->can('VERSION'),               'module loads' );
done_testing();

1;
