<?php

declare(strict_types=1);

namespace RiceMath\DescriptiveStats;

/** A failed call. It holds the fields of the error detail of the C library. */
final class StatsException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly string $field,
        public readonly string $reason,
        public readonly int $detailCode = 0,
        public readonly int $set = 0,
        public readonly int $expected = 0,
        public readonly int $found = 0,
        public readonly int $index = 0,
        public readonly float $expectedValue = 0.0,
        public readonly float $foundValue = 0.0,
    ) {
        parent::__construct($kind->label() . ': ' . $field . ': ' . $reason, $detailCode);
    }

    /** Build the exception of a failed call from the detail of the C library. */
    public static function fromDetail(int $code, \FFI\CData $detail): self
    {
        $kind = ErrorKind::tryFrom($code & 0xFF) ?? ErrorKind::UnknownError;
        return new self(
            $kind,
            self::text($detail->field),
            self::text($detail->reason),
            $code,
            (int) $detail->set,
            (int) $detail->expected,
            (int) $detail->found,
            (int) $detail->index,
            (float) $detail->expected_value,
            (float) $detail->found_value,
        );
    }

    /** Build the exception of an argument that the wrapper itself rejects. */
    public static function argument(string $field, string $reason): self
    {
        return new self(ErrorKind::InvalidInput, $field, $reason);
    }

    /** Build the exception of a library that did not load; it names what was tried. */
    public static function notLoaded(string $tried): self
    {
        return new self(ErrorKind::LibraryNotLoaded, 'library', 'not loaded; tried: ' . $tried);
    }

    private static function text(mixed $value): string
    {
        $text = is_string($value) ? $value : \FFI::string($value);
        return explode("\0", $text)[0];
    }
}
