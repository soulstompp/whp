<?php
final class Counter implements Random\Engine
{
    private int $n = 0;

    public function generate(): string
    {
        return chr(++$this->n);
    }
}
$r = new Random\Randomizer(new Counter());
echo get_class($r->engine), "\n";
echo $r->getInt(1, 100), "\n";
