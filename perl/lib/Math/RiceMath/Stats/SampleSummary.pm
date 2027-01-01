package Math::RiceMath::Stats::SampleSummary;
use 5.020;
use strict;
use warnings;
use FFI::Platypus::Record;
record_layout_1(
    qw(uint64 count double mean double variance double std_dev double std_error double mean_low double mean_high double smallest double q1 double median double q3 double largest double iqr double skewness sint32 has_skewness double kurtosis sint32 has_kurtosis)
);
1;
__END__
=head1 NAME

Math::RiceMath::Stats::SampleSummary - Internal C result record

=cut
