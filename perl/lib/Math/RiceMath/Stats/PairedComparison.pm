package Math::RiceMath::Stats::PairedComparison;
use 5.020;
use strict;
use warnings;
use FFI::Platypus::Record;
record_layout_1(
    qw(uint64 count double mean_difference double sd_difference double t double df double p_two_sided double difference_low double difference_high double effect_dz double dz_low double dz_high)
);
1;
__END__
=head1 NAME

Math::RiceMath::Stats::PairedComparison - Internal C result record

=cut
