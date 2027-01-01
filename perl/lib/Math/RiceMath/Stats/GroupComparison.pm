package Math::RiceMath::Stats::GroupComparison;
use 5.020;
use strict;
use warnings;
use FFI::Platypus::Record;
record_layout_1(
    qw(uint64 count_x uint64 count_y double mean_x double mean_y double difference double t double df double p_two_sided double difference_low double difference_high double cohen_d double hedges_g double g_low double g_high)
);
1;
__END__
=head1 NAME

Math::RiceMath::Stats::GroupComparison - Internal C result record

=cut
