<?php

declare(strict_types=1);

namespace RiceMath\DescriptiveStats;

/** The caller-owned state of a running calculation. Pass it to the calls that use it. */
final class State
{
    /** @var array<string, \FFI\CData> Buffers that the state keeps by pointer. */
    private array $buffers = [];

    /**
     * @param \FFI\CData $data The state struct.
     * @param array<string, \FFI\CData> $buffers The buffers that the state keeps.
     * @param array<string, string> $types The C element type of each buffer.
     */
    public function __construct(
        public readonly \FFI\CData $data,
        array $buffers = [],
        private readonly array $types = [],
    ) {
        $this->buffers = $buffers;
    }

    /** Read a buffer that the state keeps, for example the counts of a histogram. */
    public function buffer(string $name): array
    {
        if (!isset($this->buffers[$name])) {
            throw StatsException::argument($name, 'the state has no such buffer');
        }
        $out = [];
        $count = \FFI::sizeof($this->buffers[$name]) / \FFI::sizeof(\FFI::type($this->types[$name]));
        for ($i = 0; $i < $count; $i++) {
            $out[] = $this->buffers[$name][$i];
        }
        return $out;
    }
}
