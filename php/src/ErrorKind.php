<?php

declare(strict_types=1);

namespace RiceMath\DescriptiveStats;

/** The kind of a failure. The values 1 to 5 are the codes of the C library. */
enum ErrorKind: int
{
    case InvalidInput = 1;
    case NoValue = 2;
    case NullPointer = 3;
    case Panic = 4;
    case UnknownError = 5;
    case LibraryNotLoaded = 100;

    /** Return the name of the kind in capital letters, for example INVALID_INPUT. */
    public function label(): string
    {
        return strtoupper(preg_replace('/(?<!^)[A-Z]/', '_$0', $this->name));
    }
}
