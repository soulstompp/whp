<?php
// The random extension's classes that hold no engine, and RoundingMode with round().
var_dump(Random\IntervalBoundary::cases(), Random\IntervalBoundary::OpenClosed->name);
var_dump(RoundingMode::cases());
foreach ([RoundingMode::HalfAwayFromZero, RoundingMode::HalfTowardsZero, RoundingMode::HalfEven, RoundingMode::HalfOdd] as $mode) {
    echo $mode->name, ":";
    foreach ([2.5, -2.5, 3.5, 1.45, -0.5, 0.5] as $x) {
        echo " ", round($x, 0, $mode), "/", round($x, 1, $mode);
    }
    echo "\n";
}
var_dump(RoundingMode::HalfEven === RoundingMode::HalfEven, RoundingMode::HalfEven == RoundingMode::HalfOdd);
var_dump(RoundingMode::HalfEven instanceof UnitEnum, Random\IntervalBoundary::ClosedOpen instanceof RoundingMode);
var_dump(enum_exists('RoundingMode'), enum_exists('Random\IntervalBoundary'), interface_exists('Random\Engine'), interface_exists('Random\CryptoSafeEngine'));
var_dump(class_exists('Random\RandomError'), class_exists('Random\BrokenRandomEngineError'), class_exists('Random\RandomException'));
var_dump(class_parents('Random\BrokenRandomEngineError'), class_parents('Random\RandomException'));
final class Dice implements Random\CryptoSafeEngine
{
    private int $n = 0;

    public function generate(): string
    {
        $this->n++;
        return chr(48 + $this->n);
    }
}
$d = new Dice();
var_dump($d instanceof Random\Engine, $d instanceof Random\CryptoSafeEngine, $d->generate(), $d->generate());
var_dump(class_implements($d));
try {
    throw new Random\BrokenRandomEngineError('broken');
} catch (Random\RandomError $e) {
    echo get_class($e), ": ", $e->getMessage(), " ", $e instanceof Error ? 'an Error' : '-', "\n";
}
try {
    throw new Random\RandomException('no source', 7);
} catch (Exception $e) {
    echo get_class($e), ": ", $e->getMessage(), " ", $e->getCode(), "\n";
}
$t = new Random\RandomError('as text');
echo get_class($t), " ", $t->getLine(), "\n";
var_dump(round(5, 0, RoundingMode::HalfEven), round(-1.5, 0, PHP_ROUND_HALF_EVEN));
