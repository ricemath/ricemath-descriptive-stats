package main;

use 5.020;
use strict;
use warnings;

use Carp                  qw(croak);
use Math::RiceMath::Stats qw(mean quantile mad pearson fisher_exact);

my $data = [ 9, 1, 5, 3, 7 ];
printf "mean: %.2f\n",          mean($data);
printf "type 7 median: %.2f\n", quantile( $data, 0.5, 6 );
printf "raw MAD: %.2f\n",       mad( $data, [ (0) x @{$data} ] );
printf "Pearson r: %.2f\n",     pearson( [ 1, 2, 3 ], [ 2, 4, 6 ] );
my $test = fisher_exact( [ 1, 9, 11, 3 ], 0 );
printf "Fisher odds ratio: %.6f; p-value: %.6f\n", $test->{statistic}, $test->{p_value};

my $ok    = eval { mean( [] ); 1; };
my $error = $@;
if ( !$ok ) {
    croak $error if !ref($error) || !$error->isa('Math::RiceMath::Stats::Error::InvalidInput');
    printf "caught: %s (%s)\n", $error->kind_name, $error->field;
}
else { croak 'Expected empty data to fail'; }

1;
