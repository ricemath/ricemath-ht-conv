package main;
use 5.020;
use strict;
use warnings;
use FindBin qw($Bin);
use lib "$Bin/lib";
use Replay ();
require Test2::V0;
Test2::V0->import();

# Given native results, replay every row through the public Perl subs.
my ( $rows, $end ) = Replay::read_results();
my ( %seen, %counts, @differences );
for my $row ( @{$rows} ) {
    $seen{ $row->{precision} }{ $row->{name} }++;
    $counts{ $row->{precision} }++;
    my $ok = eval { Replay::compare_call($row); 1 };
    push @differences, "$row->{precision} $row->{name} $row->{id}: $@" if !$ok;
}
note($_) for @differences[ 0 .. ( @differences < 10 ? $#differences : 9 ) ];
note("Replayed $counts{f64} f64 and $counts{f32} f32 rows; differences: " . scalar @differences);
is( scalar @differences, 0, every
