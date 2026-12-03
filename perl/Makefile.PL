use 5.020;
use strict;
use warnings;

use ExtUtils::MakeMaker;

WriteMakefile(
    NAME             => q{Math::RiceMath::Stats},
    VERSION_FROM     => q{lib/Math/RiceMath/Stats.pm},
    ABSTRACT_FROM    => q{lib/Math/RiceMath/Stats.pm},
    MIN_PERL_VERSION => q{5.020},
    PREREQ_PM        => { q{FFI::Platypus} => q{2.00} },
    TEST_REQUIRES    => { q{Test2::V0}     => 0 },
    LICENSE          => q{mit},
    META_MERGE       => { license => [qw(mit apache_2_0)] },
);
