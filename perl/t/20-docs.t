package main;
use 5.020;
use strict;
use warnings;
use Carp qw(croak);
use File::Spec;
use FindBin                qw($Bin);
use Math::RiceMath::HtConv ();
require Test2::V0;
Test2::V0->import();

sub read_text {
    my ($path) = @_;
    open my $fh, '<', $path or croak "Cannot open $path: $!";
    my $text = do { local $/ = undef; <$fh> };
    close $fh or croak "Cannot close $path: $!";
    return $text;
}

# Given the document, when the example runs, then every output line and source byte agree.
my $root   = File::Spec->catdir( $Bin, '..', '..' );
my $doc    = read_text( File::Spec->catfile( $root, 'docs', 'perl.md' ) );
my $script = File::Spec->catfile( $root, 'perl', 'examples', 'example.pl' );
my ($code) = $doc =~ / ^ ```perl \n (.*?) ^ ``` $ /xmsg;
is( $code, read_text($script), 'document Perl block equals example.pl' );
my $marker = '<!-- expected output of perl/examples/example.pl -->';
my ( undef, $output_section ) = split /\Q$marker\E/xms, $doc, 2;
my ($expected) = ( $output_section // q{} ) =~ / ^ ```text \n (.*?) ^ ``` $ /xmsg;
ok( defined $expected, 'marked expected output block exists' );
open my $run, '-|', $^X, '-I' . File::Spec->catdir( $root, 'perl', 'lib' ), $script
    or croak 'Cannot run example.pl';
my @actual = <$run>;
ok( close($run), 'example.pl exits successfully' );
my @expected = split /(?<=\n)/xms, $expected // q{};
is( scalar @actual, scalar @expected, 'example output line count' );

for my $line ( 0 .. $#expected ) {
    is( $actual[$line], $expected[$line], 'example output line ' . ( $line + 1 ) );
}

# Given the exports, when the API table is read, then every function is named.
for my $name (@Math::RiceMath::HtConv::EXPORT_OK) {
    like( $doc, qr/ ^ [|] [^|\n]* `\Q$name\E` [^|\n]* [|] /xms, "API table names $name" );
}
done_testing();
1;
