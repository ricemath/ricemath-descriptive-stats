package Math::RiceMath::Stats::FFI;
use 5.020;
use strict;
use warnings;
use Carp           qw(croak);
use File::Basename qw(dirname);
use File::Spec;
use FFI::Platypus 2.00;
use Math::RiceMath::Stats::Error;

package Math::RiceMath::Stats::FFI::Detail {    ## no critic (Modules::ProhibitMultiplePackages) -- ABI records belong to the internal loader.
    use FFI::Platypus::Record;
    record_layout_1(
        qw(sint32 code uint32 set uint64 expected uint64 found uint64 index double expected_value double found_value),
        'string(32)'  => 'field',
        'string(128)' => 'reason'
    );
}

package Math::RiceMath::Stats::FFI::Test {    ## no critic (Modules::ProhibitMultiplePackages) -- ABI records belong to the internal loader.
    use FFI::Platypus::Record;
    record_layout_1(qw(double statistic double p_value));
}

package Math::RiceMath::Stats::FFI::TestF32 {    ## no critic (Modules::ProhibitMultiplePackages) -- ABI records belong to the internal loader.
    use FFI::Platypus::Record;
    record_layout_1(qw(float statistic float p_value));
}

package Math::RiceMath::Stats::FFI::Interval {    ## no critic (Modules::ProhibitMultiplePackages) -- ABI records belong to the internal loader.
    use FFI::Platypus::Record;
    record_layout_1(qw(double lower double upper));
}

package Math::RiceMath::Stats::FFI::IntervalF32 {    ## no critic (Modules::ProhibitMultiplePackages) -- ABI records belong to the internal loader.
    use FFI::Platypus::Record;
    record_layout_1(qw(float lower float upper));
}
my $ffi;

sub library {
    return $ffi if $ffi;
    my $root = dirname( File::Spec->rel2abs(__FILE__) );
    $root = dirname($root) for 1 .. 5;
    my $fallback = File::Spec->catfile( $root, 'target', 'release',
        'libricemath_descriptive_stats_capi.' . ( $^O eq 'darwin' ? 'dylib' : 'so' ) );
    my $path = $ENV{RICEMATH_STATS_LIB} // $fallback;
    if ( !-f $path ) {
        (   bless {
                message => "LibraryNotFound: RICEMATH_STATS_LIB=$path; repository library=$fallback"
            },
            'Math::RiceMath::Stats::Error::LibraryNotFound'
        )->throw;
    }
    $ffi = FFI::Platypus->new( api => 2 );
    $ffi->lib($path);
    return $ffi;
}

sub arguments {
    my ( $names, $values ) = @_;
    croak 'Wrong argument count' if @{$values} != @{$names};
    my @args;
    for my $i ( 0 .. $#{$names} ) {
        my $value = $values->[$i];
        if ( $names->[$i] eq 'table' ) {
            croak 'table requires four counts' if ref $value ne 'ARRAY' || @{$value} != 4;
            push @args, [ @{$value} ];
        }
        elsif ( $names->[$i] =~ /\A(?:x|y|data|sorted|weights|scratch|order|out)\z/xms ) {
            croak 'slice requires an array reference' if ref $value ne 'ARRAY';
            my $buffer = $names->[$i] =~ /\A(?:scratch|order|out)\z/xms ? $value : [ @{$value} ];
            my @slice  = ( @{$value} ? $buffer : [0], scalar @{$value} );
            push @args, $names->[$i] eq 'out' ? reverse @slice : @slice;
        }
        else { push @args, $value; }
    }
    return @args;
}

sub types {
    my ( $names, $type ) = @_;
    my @types;
    for my $name ( @{$names} ) {
        push @types,
              $name eq 'table'                                                   ? 'uint64[4]'
            : $name =~ /\A(?:alternative|method|continuity|bias|kind|zero)\z/xms ? 'sint32'
            : $name =~ /\A(?:confidence|p|proportion)\z/xms                      ? $type
            : $name eq 'order' ? ( 'size_t[]', 'size_t' )
            : $name eq 'out'   ? ( 'size_t',   "$type\[\]" )
            :                    ( "$type\[\]", 'size_t' );
    }
    return @types;
}

sub result_of {
    my ( $cname, $shape, $args, $given, $result ) = @_;
    return [ @{ $args->[0] }[ 0 .. $#{ $given->[0] } ] ] if $cname =~ /sort_values/xms;
    return $given->[-1]                                  if $cname =~ /_rank/xms;
    return $result                                       if !$shape;
    return { map { $_ => $result->$_() }
            $shape eq 'Test' ? qw(statistic p_value) : qw(lower upper) };
}

sub binding {
    my ( $cname, $names, $single ) = @_;
    my $type  = $single ? 'float' : 'double';
    my $local = $cname =~ /sort_values|_rank/xms;
    my $shape
        = $cname =~ /interval/xms                         ? 'Interval'
        : $cname =~ /test|exact|mann_whitney|wilcoxon/xms ? 'Test'
        :                                                   '';
    my $class = __PACKAGE__ . '::' . $shape . ( $single ? 'F32' : '' );
    my @types = types( $names, $type );
    push @types, $shape ? "record($class)*" : "$type*" if !$local;
    my $native
        = library()
        ->function(
        $cname => [ @types, 'record(Math::RiceMath::Stats::FFI::Detail)*' ] => 'sint32' );
    return sub {
        my @args   = arguments( $names, \@_ );
        my $detail = Math::RiceMath::Stats::FFI::Detail->new;
        my $result = $shape ? $class->new : 0;
        my @out    = $local ? ()          : ( $shape ? $result : \$result );
        my $status = $native->call( @args, @out, $detail );
        Math::RiceMath::Stats::Error->new( $status, $detail )->throw if $status;
        return result_of( $cname, $shape, \@args, \@_, $result );
    };
}
1;
__END__
=head1 NAME

Math::RiceMath::Stats::FFI - Internal library loader and ABI records

=cut
